//! The observer and system supervisor share the same sensor and policy loop.
pub(super) mod state;
use super::{Hardware, Native, Percent, external_power, kernel_cell, supply_read};
use std::{thread, time::Duration};

const PERIOD: Duration = Duration::from_secs(2);
const CELL: &str = "axp20x-battery";

#[derive(Clone, Copy, Debug)]
pub(super) struct Sample {
    pub(super) mv: u32,
    capacity: Option<Percent>,
    pub(super) charging: Option<bool>,
    external: Option<bool>,
}

pub(super) fn sample(io: &impl Hardware) -> Option<Sample> {
    let (capacity, charging) = kernel_cell(io, CELL)?;
    let external = external_power(io, &["axp20x-ac", "axp20x-usb"]);
    let uv = supply_read(io, CELL, "voltage_now")?
        .trim()
        .parse::<u32>()
        .ok()?;
    // Reject zero, wrong units and values above the AXP209's 12-bit ADC range.
    if !(1_000_000..=4_504_500).contains(&uv) || supply_read(io, CELL, "present")?.trim() != "1" {
        return None;
    }
    Some(Sample {
        mv: uv / 1000,
        capacity,
        charging,
        external,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Decision {
    None,
    Warn15,
    Warn05,
    Poweroff,
    Warn05AndPoweroff,
}

#[derive(Default)]
pub(super) struct Policy {
    previous: Option<(Duration, u32)>,
    warned15: bool,
    warned05: bool,
    warning: Option<state::Warning>,
}

impl Policy {
    // Elapsed time since observer start, including suspend. Never replay missed
    // checks. After a gap, two consecutive good readings are needed again.
    pub(super) fn update(&mut self, now: Duration, reading: Option<Sample>) -> Decision {
        let previous = self.previous.take();
        let Some(current) = reading.filter(|s| s.charging.is_some()) else {
            self.warning = None;
            return Decision::None;
        };
        if current.charging == Some(true) {
            self.warning = None;
        }
        self.previous = Some((now, current.mv));
        let Some((last, old_mv)) = previous else {
            return Decision::None;
        };
        if now
            .checked_sub(last)
            .is_none_or(|gap| gap >= PERIOD.saturating_mul(2))
        {
            self.warning = None;
            return Decision::None;
        }
        // Stock bc uses scale zero for division. Rounding down the fresh
        // fractional millivolts before averaging gives the same result.
        let mv = old_mv.midpoint(current.mv);
        self.previous = Some((now, mv));
        if now.as_secs() / 30 == last.as_secs() / 30 {
            return Decision::None;
        }
        if mv > 3400 {
            self.warned05 = false;
            if self.warning == Some(state::Warning::Critical) {
                self.warning = None;
            }
        }
        let minute = now.as_secs() / 60 != last.as_secs() / 60;
        if minute && mv > 3550 {
            self.warned15 = false;
            self.warning = None;
        }
        // pocketchip-off00 checks voltage independently of CHARG_IND.
        let poweroff = mv < 3300;
        if current.charging == Some(false) && mv < 3375 && !self.warned05 {
            self.warned05 = true;
            self.warning = Some(state::Warning::Critical);
            return if poweroff {
                Decision::Warn05AndPoweroff
            } else {
                Decision::Warn05
            };
        }
        if poweroff {
            return Decision::Poweroff;
        }
        if current.charging == Some(false) && minute && (3451..3500).contains(&mv) && !self.warned15
        {
            self.warned15 = true;
            self.warning = Some(state::Warning::Low);
            return Decision::Warn15;
        }
        Decision::None
    }
}

fn uptime() -> Result<Duration, String> {
    state::uptime().ok_or_else(|| "Invalid kernel uptime".to_owned())
}

fn monitor(
    mut report: impl FnMut(&Policy, Option<Sample>, Decision, Duration) -> Result<(), String>,
) -> Result<(), String> {
    if !Native.kernel_battery() {
        return Err("PocketCHIP kernel battery unavailable".into());
    }
    let start = uptime()?;
    let mut policy = Policy::default();
    loop {
        let before = uptime()?;
        let mut reading = sample(&Native);
        let after = uptime()?;
        let elapsed = after.checked_sub(before).ok_or("Kernel uptime regressed")?;
        let now = after.checked_sub(start).ok_or("Kernel uptime regressed")?;
        if elapsed >= PERIOD {
            reading = None;
        }
        let decision = policy.update(now, reading);
        report(&policy, reading, decision, before)?;
        thread::sleep(PERIOD.saturating_sub(elapsed));
    }
}

pub fn observe() -> Result<(), String> {
    let mut reported = None;
    monitor(|policy, reading, decision, _| {
        let state = (
            policy.previous.map(|(now, _)| now.as_secs() / 30),
            reading.map(|s| (s.charging, s.external)),
        );
        if reported != Some(state) || decision != Decision::None {
            reported = Some(state);
            if let (Some(s), Some((_, average))) = (reading, policy.previous) {
                eprintln!(
                    "event=battery_observation mv={} average_mv={average} capacity={:?} charging={:?} external={:?} would={decision:?}",
                    s.mv,
                    s.capacity.map(Percent::value),
                    s.charging,
                    s.external
                );
            } else {
                eprintln!("event=battery_observation unavailable");
            }
        }
        Ok(())
    })
}

#[cfg(any(target_os = "linux", test))]
impl Policy {
    pub(super) fn encode(&self, reading: Sample, at: Duration) -> String {
        const fn flag(value: Option<bool>) -> &'static str {
            match value {
                Some(true) => "1",
                Some(false) => "0",
                None => "-",
            }
        }
        let warning = match self.warning {
            Some(state::Warning::Low) => "low",
            Some(state::Warning::Critical) => "critical",
            None => "-",
        };
        format!(
            "{} {} {} {} {warning}\n",
            at.as_millis(),
            reading
                .capacity
                .map_or_else(|| "-".to_owned(), |p| p.value().to_string()),
            flag(reading.charging),
            flag(reading.external)
        )
    }
}

// A decision may only be consumed synchronously, before the next sample.
// The caller has no route from the on-disk UI snapshot back to this action.
#[cfg(any(target_os = "linux", test))]
pub(super) fn dispatch(
    io: &impl Hardware,
    decision: Decision,
    sampled: Duration,
    now: Duration,
) -> Result<(), String> {
    if now.checked_sub(sampled).is_none_or(|age| age >= PERIOD) {
        return Err("Expired battery decision".into());
    }
    if matches!(decision, Decision::Poweroff | Decision::Warn05AndPoweroff) {
        super::apply(io, super::Control::Power(super::Power::Shutdown))?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn protect() -> Result<(), String> {
    use std::{
        fs,
        io::Write,
        os::unix::{fs::MetadataExt, net::UnixDatagram},
        path::Path,
    };
    const BINARY: &str = "/usr/libexec/vitrallis-battery";
    const NEXT: &str = "/run/vitrallis-battery/status.new";
    let trusted = |path: &str| {
        fs::symlink_metadata(path)
            .is_ok_and(|m| m.uid() == 0 && m.mode() & 0o022 == 0 && !m.is_symlink())
    };
    if !state::trusted_directory()
        || !["/usr", "/usr/libexec", BINARY].into_iter().all(trusted)
        || std::env::current_exe().map_err(|e| e.to_string())? != Path::new(BINARY)
        || fs::metadata("/proc/self").map_err(|e| e.to_string())?.uid() != 0
        || !Native
            .read("/sys/firmware/devicetree/base/compatible")?
            .split('\0')
            .any(|s| s == "nextthing,pocketchip")
    {
        return Err("Battery protection requires the installed PocketCHIP system service".into());
    }
    let notify = UnixDatagram::unbound().map_err(|e| e.to_string())?;
    let socket = std::env::var("NOTIFY_SOCKET").map_err(|e| e.to_string())?;
    if !Path::new(&socket).starts_with("/run/systemd") || socket.contains("..") {
        return Err("Invalid system notification socket".into());
    }
    notify.connect(socket).map_err(|e| e.to_string())?;
    notify.set_nonblocking(true).map_err(|e| e.to_string())?;
    let mut last = None;
    let mut ready = false;
    monitor(|policy, measurement, decision, at| {
        let reading = measurement
            .filter(|s| s.charging.is_some())
            .ok_or("Missing or delayed AXP20x sample")?;
        let previous = last.replace(at);
        if previous.is_some_and(|then| {
            at.checked_sub(then)
                .is_none_or(|gap| gap >= PERIOD.saturating_mul(2))
        }) {
            return Err("Battery sampling interrupted".into());
        }
        dispatch(&Native, decision, at, uptime()?)?;
        let mut file = fs::File::create_new(NEXT).map_err(|e| e.to_string())?;
        file.write_all(policy.encode(reading, at).as_bytes())
            .map_err(|e| e.to_string())?;
        fs::rename(NEXT, state::STATUS).map_err(|e| e.to_string())?;
        if previous.is_some() {
            let message = if ready {
                "WATCHDOG=1"
            } else {
                "READY=1\nWATCHDOG=1"
            };
            let _sent = notify.send(message.as_bytes()).map_err(|e| e.to_string())?;
            ready = true;
        }
        if decision != Decision::None {
            eprintln!(
                "event=battery_action decision={decision:?} mv={}",
                reading.mv
            );
        }
        Ok(())
    })
}
