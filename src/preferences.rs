//! Normalized display preferences and clock formatting.
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preferences {
    pub color: [u8; 3],
    pub wallpaper: Option<PathBuf>,
    pub show_clock: bool,
    pub ampm: bool,
    pub show_cursor: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            color: {
                let color = vitrallis_native::theme::BACKGROUND;
                [color.r, color.g, color.b]
            },
            wallpaper: None,
            show_clock: true,
            ampm: false,
            show_cursor: true,
        }
    }
}
impl Preferences {
    pub fn clock(&self, clock: Option<&str>) -> String {
        if !self.show_clock {
            return String::new();
        }
        let Some(time) = clock else {
            return "--:--".into();
        };
        if self.ampm
            && let Some((hours, minutes)) = time.split_once(':')
            && let Ok(hour) = hours.parse::<u8>()
            && hour < 24
            && minutes.parse::<u8>().is_ok_and(|m| m < 60)
        {
            let display_hour = match hour % 12 {
                0 => 12,
                remainder => remainder,
            };
            return format!(
                "{}:{minutes}{}",
                display_hour,
                if hour < 12 { "AM" } else { "PM" }
            );
        }
        time.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_respects_midnight_noon_and_hidden_preference() {
        let mut prefs = Preferences {
            ampm: true,
            ..Preferences::default()
        };
        assert_eq!(prefs.clock(Some("00:05")), "12:05AM");
        assert_eq!(prefs.clock(Some("12:30")), "12:30PM");
        assert_eq!(prefs.clock(Some("23:59")), "11:59PM");
        assert_eq!(prefs.clock(None), "--:--");
        prefs.show_clock = false;
        assert_eq!(prefs.clock(Some("23:59")), "");
    }
}

/// Per-user Shell startup presentation, enabled by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartupSplash(pub bool);
impl Default for StartupSplash {
    fn default() -> Self {
        Self(true)
    }
}
impl StartupSplash {
    fn path() -> Result<PathBuf, String> {
        Ok(crate::app_center::storage::Locations::current()?
            .sources
            .with_file_name("startup-splash"))
    }
    pub fn load() -> Result<Self, String> {
        Self::read(&Self::path()?)
    }
    pub fn save(self) -> Result<(), String> {
        self.write(&Self::path()?)
    }
    fn read(path: &std::path::Path) -> Result<Self, String> {
        use crate::app_center::storage;
        match storage::read(path, 8)?
            .as_ref()
            .map(|file| file.bytes.as_slice())
        {
            None | Some(b"on\n") => Ok(Self(true)),
            Some(b"off\n") => Ok(Self(false)),
            Some(_) => Err("Invalid startup splash preference".into()),
        }
    }
    fn write(self, path: &std::path::Path) -> Result<(), String> {
        // Refuse to overwrite malformed or unsafe existing preferences.
        let _valid_previous = Self::read(path)?;
        let bytes = if self.0 {
            b"on\n".to_vec()
        } else {
            b"off\n".to_vec()
        };
        save_preference(path, bytes)
    }
}

/// The editable label on the top-level launcher, not the window or boot title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeTitle(String);
impl Default for HomeTitle {
    fn default() -> Self {
        Self("VITRALLIS".into())
    }
}
impl HomeTitle {
    pub const MAX_CHARS: usize = 40;

    fn path() -> Result<PathBuf, String> {
        Ok(crate::app_center::storage::Locations::current()?
            .sources
            .with_file_name("home-title"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn load() -> Result<Self, String> {
        Self::read(&Self::path()?)
    }

    pub fn save(&self) -> Result<(), String> {
        self.write(&Self::path()?)
    }

    pub fn new(value: &str) -> Self {
        let mut single_line = String::new();
        Self::append(&mut single_line, value);
        Self(single_line.trim().to_owned())
    }

    pub fn append(target: &mut String, value: &str) {
        let remaining = Self::MAX_CHARS.saturating_sub(target.chars().count());
        target.extend(
            value
                .chars()
                .filter_map(|ch| match ch {
                    _ if ch.is_whitespace() => Some(' '),
                    '\u{200e}'
                    | '\u{200f}'
                    | '\u{061c}'
                    | '\u{202a}'..='\u{202e}'
                    | '\u{2066}'..='\u{2069}'
                    | '\u{feff}' => None,
                    _ if ch.is_control() => None,
                    _ => Some(ch),
                })
                .take(remaining),
        );
    }

    fn read(path: &std::path::Path) -> Result<Self, String> {
        use crate::app_center::storage;
        let Some(data) = storage::read(path, Self::MAX_CHARS.saturating_mul(4))? else {
            return Ok(Self::default());
        };
        let value = std::str::from_utf8(&data.bytes).map_err(|error| error.to_string())?;
        Ok(Self::new(value))
    }

    fn write(&self, path: &std::path::Path) -> Result<(), String> {
        let _previous = Self::read(path)?; // Do not replace an unsafe or unreadable preference.
        save_preference(path, self.0.as_bytes().to_vec())
    }
}

fn save_preference(path: &std::path::Path, bytes: Vec<u8>) -> Result<(), String> {
    use crate::app_center::storage::{self, FileData};
    let data = FileData { bytes, mode: 0o600 };
    if let Err(error) = storage::atomic(path, &data) {
        // A directory sync error can follow a successful rename. If we can
        // verify the exact new bytes, match the visible state to that commit.
        if !storage::read(path, data.bytes.len())
            .is_ok_and(|stored| stored.is_some_and(|file| file.bytes == data.bytes))
        {
            return Err(error);
        }
        eprintln!("level=warn event=preference_save_durability message={error:?}");
    }
    Ok(())
}

/// User choices independent of a refreshed app catalog. Zero disables auto-close.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Policy {
    pub ampm: bool,
    pub background_seconds: u32,
    pub essential: std::collections::BTreeSet<String>,
}
impl Policy {
    fn path() -> Result<PathBuf, String> {
        Ok(crate::app_center::storage::Locations::current()?
            .sources
            .with_file_name("preferences.json"))
    }
    pub fn load(ampm: bool) -> Result<Self, String> {
        let path = Self::path()?;
        if crate::app_center::storage::read(&path, 512 * 1024)?.is_none() {
            Ok(Self {
                ampm,
                ..Self::default()
            })
        } else {
            Self::read(&path)
        }
    }
    fn read(path: &std::path::Path) -> Result<Self, String> {
        let Some(file) = crate::app_center::storage::read(path, 512 * 1024)? else {
            return Ok(Self::default());
        };
        let value = crate::app_center::metadata::json(&file.bytes)?;
        crate::app_center::metadata::fields(&value, "ampm background_seconds essential")?;
        let policy = Self {
            ampm: crate::app_center::metadata::field(&value, "ampm")?
                .as_bool()
                .ok_or("Invalid clock preference")?,
            background_seconds: crate::app_center::metadata::field(&value, "background_seconds")?
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
                .filter(|v| *v <= 86400)
                .ok_or("Invalid background timeout")?,
            essential: crate::app_center::metadata::field(&value, "essential")?
                .as_array()
                .filter(|v| v.len() <= 2000)
                .ok_or("Invalid app policy")?
                .iter()
                .map(|v| {
                    let id = v.as_str().ok_or("Invalid app ID")?;
                    if !policy_id(id) {
                        return Err("Invalid app ID");
                    }
                    Ok(id.to_owned())
                })
                .collect::<Result<_, _>>()?,
        };
        Ok(policy)
    }
    pub fn save(&self) -> Result<(), String> {
        self.write(&Self::path()?)
    }
    fn write(&self, path: &std::path::Path) -> Result<(), String> {
        if self.essential.len() > 2000 || self.essential.iter().any(|id| !policy_id(id)) {
            return Err("Invalid app policy".into());
        }
        let bytes = serde_json::to_vec(&serde_json::json!({"ampm": self.ampm, "background_seconds": self.background_seconds, "essential": self.essential})).map_err(|e| e.to_string())?;
        if bytes.len() > 512 * 1024 {
            return Err("App policy is too large".into());
        }
        save_preference(path, bytes)
    }
    pub fn timeout(&self, id: &str) -> Option<std::time::Duration> {
        (self.background_seconds > 0 && !self.essential.contains(id))
            .then(|| std::time::Duration::from_secs(u64::from(self.background_seconds)))
    }
}
fn policy_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 256
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

#[cfg(test)]
mod policy_tests {
    use super::*;
    #[test]
    fn title_distinguishes_default_and_intentionally_blank_and_bounds_unicode() -> Result<(), String>
    {
        let scratch = crate::test_support::Scratch::new().map_err(|e| e.to_string())?;
        let path = scratch
            .0
            .canonicalize()
            .map_err(|e| e.to_string())?
            .join("home-title");
        assert_eq!(HomeTitle::read(&path)?.as_str(), "VITRALLIS");
        let edited = HomeTitle::new("   csd113's\nPocketCHIP\u{202e}\0 ");
        assert_eq!(edited.as_str(), "csd113's PocketCHIP");
        edited.write(&path)?;
        assert_eq!(HomeTitle::read(&path)?, edited);
        assert_eq!(
            HomeTitle::new(&"🧪".repeat(100)).as_str().chars().count(),
            HomeTitle::MAX_CHARS
        );
        HomeTitle::new("").write(&path)?;
        assert_eq!(HomeTitle::read(&path)?.as_str(), "");
        #[cfg(unix)]
        {
            let linked = path.with_file_name("symlink");
            std::os::unix::fs::symlink(&path, &linked).map_err(|error| error.to_string())?;
            assert!(edited.write(&linked).is_err());
            assert_eq!(HomeTitle::read(&path)?.as_str(), "");
        }
        Ok(())
    }

    #[test]
    fn startup_splash_defaults_on_and_round_trips_without_overwriting_invalid_data()
    -> Result<(), String> {
        let scratch = crate::test_support::Scratch::new().map_err(|error| error.to_string())?;
        let path = scratch
            .0
            .canonicalize()
            .map_err(|error| error.to_string())?
            .join("startup-splash");
        assert_eq!(StartupSplash::read(&path)?, StartupSplash(true));
        StartupSplash(false).write(&path)?;
        assert_eq!(StartupSplash::read(&path)?, StartupSplash(false));
        StartupSplash(true).write(&path)?;
        assert_eq!(StartupSplash::read(&path)?, StartupSplash(true));
        std::fs::write(&path, b"invalid").map_err(|error| error.to_string())?;
        assert!(StartupSplash(false).write(&path).is_err());
        assert_eq!(
            std::fs::read(&path).map_err(|error| error.to_string())?,
            b"invalid"
        );
        Ok(())
    }
    #[test]
    fn clock_and_background_choices_survive_restart() -> Result<(), String> {
        let scratch = crate::test_support::Scratch::new().map_err(|e| e.to_string())?;
        let path = scratch
            .0
            .canonicalize()
            .map_err(|e| e.to_string())?
            .join("preferences.json");
        let mut policy = Policy {
            ampm: true,
            background_seconds: 300,
            essential: ["io.vitrallis.notepad".into()].into(),
        };
        policy.write(&path)?;
        assert_eq!(Policy::read(&path)?, policy);
        assert_eq!(policy.timeout("io.vitrallis.notepad"), None);
        assert_eq!(
            policy.timeout("other"),
            Some(std::time::Duration::from_secs(300))
        );
        policy.ampm = false;
        policy.background_seconds = 0;
        policy.write(&path)?;
        assert_eq!(Policy::read(&path)?, policy);
        assert_eq!(policy.timeout("other"), None);
        Ok(())
    }
}
