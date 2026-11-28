//! Battery Saver uses only already-accessible sysfs controls. Its small
//! per-boot journal is durable before hardware changes, not a persistent cap.
use super::{BRIGHTNESS, Hardware, Native, brightness};
use crate::{app_center::storage, platform::system::Saver};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

const BOOT: &str = "/proc/sys/kernel/random/boot_id";
const CPU_MAX: &str = "/sys/devices/system/cpu/cpufreq/policy0/scaling_max_freq";
const CPU_MIN: &str = "/sys/devices/system/cpu/cpufreq/policy0/scaling_min_freq";
const CPU_RATED: &str = "/sys/devices/system/cpu/cpufreq/policy0/cpuinfo_max_freq";
const CPU_POINTS: &str = "/sys/devices/system/cpu/cpufreq/policy0/scaling_available_frequencies";
static OWNER: OnceLock<Result<storage::Lock, String>> = OnceLock::new();

#[derive(Clone, Copy)]
struct Limit {
    original: u32,
    applied: u32,
}
struct Journal {
    boot: String,
    enabled: bool,
    // Intention, synchronized before writing. A crash between write and
    // readback is recoverable by comparing the current setting to both values.
    screen: Option<Limit>,
    cpu: Option<Limit>,
    screen_note: String,
    cpu_note: String,
}

fn journal_path() -> Result<PathBuf, String> {
    let loc = storage::Locations::configured()?;
    Ok(loc
        .sources
        .with_file_name("battery-saver")
        .join("recovery.json"))
}

fn owner(path: &Path) -> Result<(), String> {
    let parent = path.parent().ok_or("Missing Battery Saver directory")?;
    OWNER
        .get_or_init(|| storage::Lock::take(parent))
        .as_ref()
        .map(|_| ())
        .map_err(Clone::clone)
}

fn number(io: &impl Hardware, path: &str) -> Result<u32, String> {
    io.read(path)?
        .trim()
        .parse::<u32>()
        .map_err(|error| error.to_string())
}

fn boot(io: &impl Hardware) -> Result<String, String> {
    let raw = io.read(BOOT)?;
    let id = raw.trim();
    if id.len() != 36
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    {
        return Err("Invalid boot identity".into());
    }
    Ok(id.into())
}

fn save(path: &Path, journal: &Journal) -> Result<(), String> {
    let pair = |limit: Option<Limit>| {
        limit.map_or(serde_json::Value::Null, |value| {
            serde_json::json!([value.original, value.applied])
        })
    };
    let bytes = serde_json::to_vec(&serde_json::json!({
        "boot": journal.boot, "enabled": journal.enabled, "screen": pair(journal.screen),
        "cpu": pair(journal.cpu), "screen_note": journal.screen_note, "cpu_note": journal.cpu_note
    }))
    .map_err(|error| error.to_string())?;
    storage::atomic(path, &storage::FileData { bytes, mode: 0o600 })
}

fn journal_limit(value: &serde_json::Value, maximum: u32) -> Result<Option<Limit>, String> {
    if value.is_null() {
        return Ok(None);
    }
    let parts = value
        .as_array()
        .filter(|values| values.len() == 2)
        .ok_or("Invalid Battery Saver limit")?;
    let read = |index: usize| {
        parts
            .get(index)
            .and_then(serde_json::Value::as_u64)
            .and_then(|number| u32::try_from(number).ok())
            .ok_or_else(|| "Invalid Battery Saver value".to_owned())
    };
    let (original, applied) = (read(0)?, read(1)?);
    if applied == 0 || applied >= original || original > maximum {
        return Err("Unsafe Battery Saver recovery limit".into());
    }
    Ok(Some(Limit { original, applied }))
}

fn load(path: &Path) -> Result<Option<Journal>, String> {
    let Some(data) = storage::read(path, 4096)? else {
        return Ok(None);
    };
    let value: serde_json::Value = serde_json::from_slice(&data.bytes)
        .map_err(|error| format!("Battery Saver recovery file: {error}"))?;
    let text = |field: &str| {
        value
            .get(field)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| "Invalid Battery Saver recovery field".to_owned())
    };
    Ok(Some(Journal {
        boot: text("boot")?,
        enabled: value
            .get("enabled")
            .and_then(serde_json::Value::as_bool)
            .ok_or("Missing Battery Saver state")?,
        screen: journal_limit(value.get("screen").ok_or("Missing screen journal")?, 10)?,
        cpu: journal_limit(value.get("cpu").ok_or("Missing CPU journal")?, 20_000_000)?,
        screen_note: text("screen_note")?,
        cpu_note: text("cpu_note")?,
    }))
}

fn clear(path: &Path) -> Result<(), String> {
    storage::safe(path)?;
    match fs::remove_file(path) {
        Ok(()) => storage::sync(path.parent().ok_or("Missing Battery Saver directory")?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("Remove Battery Saver recovery file: {error}")),
    }
}

fn change(io: &impl Hardware, node: &str, from: u32, to: u32) -> Result<(), String> {
    if number(io, node)? != from {
        return Err("changed elsewhere".into());
    }
    io.write(node, &format!("{to}\n"))?;
    if number(io, node)? != to {
        return Err("readback did not match".into());
    }
    Ok(())
}

fn cpu_limit(io: &impl Hardware) -> Result<Limit, String> {
    let original = number(io, CPU_MAX)?;
    let min = number(io, CPU_MIN)?;
    let rated = number(io, CPU_RATED)?;
    if min == 0 || original < min || rated < original {
        return Err("unsupported CPUFreq range".into());
    }
    let candidates = io.read(CPU_POINTS)?;
    let ceiling = rated.saturating_mul(3) / 4;
    let mut points = Vec::new();
    for piece in candidates.split_whitespace() {
        points.push(piece.parse::<u32>().map_err(|error| error.to_string())?);
    }
    let applied = points
        .into_iter()
        .filter(|point| *point >= min && *point <= ceiling)
        .max()
        .ok_or("no supported lower setting")?
        .min(original);
    Ok(Limit { original, applied })
}

fn prepare_screen(io: &impl Hardware) -> Result<Limit, String> {
    let (current, _) = brightness(io)?;
    Ok(Limit {
        original: current.into(),
        applied: current.min(5).into(),
    })
}

fn restore(io: &impl Hardware, node: &str, limit: &mut Option<Limit>) -> Result<(), String> {
    if let Some(target) = *limit {
        if number(io, node)? == target.applied {
            change(io, node, target.applied, target.original)?;
        }
        // A verified different value belongs to someone else. Leave it alone.
        *limit = None;
    }
    Ok(())
}

fn view(journal: &Journal) -> Saver {
    Saver {
        enabled: journal.enabled,
        recovering: !journal.enabled && (journal.screen.is_some() || journal.cpu.is_some()),
        screen: journal.screen_note.clone(),
        cpu: journal.cpu_note.clone(),
    }
}

fn disable(io: &impl Hardware, path: &Path, mut journal: Journal) -> Result<Saver, String> {
    if journal.boot != boot(io)? {
        clear(path)?;
        return Ok(Saver::default());
    }
    journal.enabled = false;
    save(path, &journal)?;
    journal.screen_note = restore(io, BRIGHTNESS, &mut journal.screen)
        .err()
        .map_or_else(
            || "No cap".into(),
            |reason| format!("Restore pending: {reason}"),
        );
    journal.cpu_note = restore(io, CPU_MAX, &mut journal.cpu).err().map_or_else(
        || "No cap".into(),
        |reason| format!("Restore pending: {reason}"),
    );
    let status = view(&journal);
    if status.recovering {
        save(path, &journal)?;
    } else {
        clear(path)?;
    }
    Ok(status)
}

#[derive(Clone, Copy)]
enum Component {
    Screen,
    Cpu,
}

fn cap(
    io: &impl Hardware,
    path: &Path,
    journal: &mut Journal,
    component: Component,
) -> Result<(), String> {
    let (node, plan) = match component {
        Component::Screen => (BRIGHTNESS, prepare_screen(io)),
        Component::Cpu => (CPU_MAX, cpu_limit(io)),
    };
    let (slot, message) = match component {
        Component::Screen => (&mut journal.screen, &mut journal.screen_note),
        Component::Cpu => (&mut journal.cpu, &mut journal.cpu_note),
    };
    let limit = match plan {
        Ok(limit) if limit.original > limit.applied => {
            *slot = Some(limit);
            limit
        }
        Ok(_) => {
            *message = "Already below cap".into();
            return Ok(());
        }
        Err(reason) => {
            *message = format!("Unavailable: {reason}");
            return Ok(());
        }
    };
    save(path, journal)?;
    let result = change(io, node, limit.original, limit.applied);
    let (target, label) = match component {
        Component::Screen => (&mut journal.screen, &mut journal.screen_note),
        Component::Cpu => (&mut journal.cpu, &mut journal.cpu_note),
    };
    *label = match result {
        Ok(()) => match component {
            Component::Screen => "Capped at 50%".into(),
            Component::Cpu => format!("Capped at {} MHz", limit.applied / 1000),
        },
        Err(reason) => {
            if number(io, node).is_ok_and(|actual| actual != limit.applied) {
                *target = None;
            }
            format!("Unavailable: {reason}")
        }
    };
    Ok(())
}

fn enable(io: &impl Hardware, path: &Path) -> Result<Saver, String> {
    let mut journal = Journal {
        boot: boot(io)?,
        enabled: false,
        screen: None,
        cpu: None,
        screen_note: "Not set".into(),
        cpu_note: "Not set".into(),
    };
    save(path, &journal)?;
    cap(io, path, &mut journal, Component::Screen)?;
    cap(io, path, &mut journal, Component::Cpu)?;
    journal.enabled = true;
    save(path, &journal)?;
    Ok(view(&journal))
}

pub(super) fn recover() -> Result<(), String> {
    let path = journal_path()?;
    if storage::read(&path, 4096)?.is_none() {
        return Ok(());
    }
    owner(&path)?;
    if let Some(journal) = load(&path)? {
        let _result = disable(&Native, &path, journal)?;
    }
    Ok(())
}

pub(super) fn status() -> Saver {
    if let Some(Err(reason)) = OWNER.get() {
        return Saver {
            recovering: true,
            screen: reason.clone(),
            ..Saver::default()
        };
    }
    let result = journal_path().and_then(|path| load(&path));
    match result {
        Ok(Some(journal)) => view(&journal),
        Ok(None) => Saver::default(),
        Err(reason) => Saver {
            recovering: true,
            screen: reason,
            ..Saver::default()
        },
    }
}

pub(super) fn set(enabled: bool) -> Result<(), String> {
    let path = journal_path()?;
    owner(&path)?;
    let previous = load(&path)?;
    let status = match (enabled, previous) {
        (true, Some(journal)) if journal.enabled => view(&journal),
        (true, Some(_)) => return Err("Retry restoring previous settings before enabling".into()),
        (true, None) => enable(&Native, &path)?,
        (false, Some(journal)) => disable(&Native, &path, journal)?,
        (false, None) => Saver::default(),
    };
    if status.recovering {
        Err("Some settings could not be restored yet. Retry in Power.".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::RefCell,
        collections::{BTreeMap, BTreeSet},
    };

    struct Fixture {
        values: RefCell<BTreeMap<&'static str, String>>,
        denied: RefCell<BTreeSet<&'static str>>,
    }

    impl Fixture {
        fn ready(level: &str) -> Self {
            Self {
                values: RefCell::new(BTreeMap::from([
                    (BOOT, "b414256f-3114-4609-a5a9-54f1f97f4042".into()),
                    (super::super::MAX_BRIGHTNESS, "10".into()),
                    (BRIGHTNESS, level.into()),
                    (CPU_MAX, "1008000".into()),
                    (CPU_MIN, "204000".into()),
                    (CPU_RATED, "1008000".into()),
                    (CPU_POINTS, "204000 408000 600000 816000 1008000".into()),
                ])),
                denied: RefCell::default(),
            }
        }
    }

    impl Hardware for Fixture {
        fn read(&self, path: &str) -> Result<String, String> {
            self.values
                .borrow()
                .get(path)
                .cloned()
                .ok_or_else(|| format!("{path} missing"))
        }
        fn write(&self, path: &str, value: &str) -> Result<(), String> {
            if self.denied.borrow().contains(path) {
                return Err("Permission denied".into());
            }
            *self
                .values
                .borrow_mut()
                .get_mut(path)
                .ok_or("missing sysfs node")? = value.trim().into();
            Ok(())
        }
        fn command(&self, _: &str, _: &[&str]) -> Result<String, String> {
            Err("no commands allowed".into())
        }
    }

    #[test]
    fn saver_caps_and_only_restores_what_it_still_owns() -> Result<(), String> {
        let root = crate::test_support::Scratch::new().map_err(|error| error.to_string())?;
        let path = root
            .0
            .canonicalize()
            .map_err(|error| error.to_string())?
            .join("journal");
        let io = Fixture::ready("8");
        let on = enable(&io, &path)?;
        assert!(on.enabled);
        assert_eq!(on.cpu, "Capped at 600 MHz");
        assert_eq!(number(&io, BRIGHTNESS)?, 5);
        assert_eq!(number(&io, CPU_MAX)?, 600_000);
        io.write(BRIGHTNESS, "3")?;
        let journal = load(&path)?.ok_or("Missing recovery")?;
        let off = disable(&io, &path, journal)?;
        assert!(!off.enabled && !off.recovering);
        assert_eq!(number(&io, BRIGHTNESS)?, 3);
        assert_eq!(number(&io, CPU_MAX)?, 1_008_000);
        assert!(!path.exists());
        Ok(())
    }

    #[test]
    fn saver_dimmer_display_denied_cpu_and_crash_recovery() -> Result<(), String> {
        let root = crate::test_support::Scratch::new().map_err(|error| error.to_string())?;
        let path = root
            .0
            .canonicalize()
            .map_err(|error| error.to_string())?
            .join("journal");
        let io = Fixture::ready("3");
        let _previous = io.denied.borrow_mut().insert(CPU_MAX);
        let on = enable(&io, &path)?;
        assert!(on.enabled && on.cpu.contains("Permission denied"));
        assert_eq!(number(&io, BRIGHTNESS)?, 3);
        assert_eq!(number(&io, CPU_MAX)?, 1_008_000);
        let _disabled = disable(&io, &path, load(&path)?.ok_or("Missing partial journal")?)?;

        let _removed = io.denied.borrow_mut().remove(CPU_MAX);
        io.write(BRIGHTNESS, "9")?;
        let _enabled = enable(&io, &path)?;
        let _blocked = io.denied.borrow_mut().insert(BRIGHTNESS);
        let off = disable(&io, &path, load(&path)?.ok_or("Missing journal")?)?;
        assert!(!off.enabled && off.recovering);
        assert_eq!(number(&io, CPU_MAX)?, 1_008_000);
        let _unblocked = io.denied.borrow_mut().remove(BRIGHTNESS);
        let recovered = disable(&io, &path, load(&path)?.ok_or("Missing retry journal")?)?;
        assert!(!recovered.recovering);
        assert_eq!(number(&io, BRIGHTNESS)?, 9);
        assert!(!path.exists());
        Ok(())
    }

    #[test]
    fn saver_reports_unsupported_cpu_and_does_not_restore_across_boots() -> Result<(), String> {
        let root = crate::test_support::Scratch::new().map_err(|error| error.to_string())?;
        let path = root
            .0
            .canonicalize()
            .map_err(|error| error.to_string())?
            .join("journal");
        let io = Fixture::ready("7");
        let _removed = io.values.borrow_mut().remove(CPU_POINTS);
        let on = enable(&io, &path)?;
        assert!(on.enabled && on.cpu.contains("Unavailable"));
        io.write(BOOT, "37b026c0-80ac-4aa0-80ec-606b5996fd35")?;
        let _disabled = disable(&io, &path, load(&path)?.ok_or("Missing journal")?)?;
        assert_eq!(number(&io, BRIGHTNESS)?, 5);
        assert!(!path.exists());
        Ok(())
    }
}
