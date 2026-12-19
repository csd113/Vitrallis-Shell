//! The compositor observes this per-user preference while it owns the panel.
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

use crate::platform::system::SCREEN_TIMEOUTS;

fn read_timeout(path: &Path) -> Option<u16> {
    safe(path).ok()?;
    if !path.exists() {
        return Some(0);
    }
    let mut text = String::new();
    let _bytes = fs::File::open(path)
        .ok()?
        .take(16)
        .read_to_string(&mut text)
        .ok()?;
    let seconds = text.trim().parse().ok()?;
    (text.len() < 16 && SCREEN_TIMEOUTS.contains(&seconds)).then_some(seconds)
}

pub fn timeout() -> Option<u16> {
    read_timeout(&setting_path().ok()?)
}
fn setting_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or("Missing absolute home directory")?;
    Ok(home.join(".config/vitrallis/screen-timeout"))
}
fn safe(path: &Path) -> Result<(), String> {
    crate::app_center::storage::safe(path)?;
    if path.exists() && !path.is_file() {
        return Err("Screen timeout path must be a regular file".into());
    }
    Ok(())
}
enum Saved {
    Durable,
    SyncFailed(String),
}
fn save(path: &Path, seconds: u16) -> Result<Saved, String> {
    save_with_sync(path, seconds, crate::app_center::storage::sync)
}
fn save_with_sync(
    path: &Path,
    seconds: u16,
    sync: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<Saved, String> {
    safe(path)?;
    let parent = path.parent().ok_or("Missing settings directory")?;
    let mut directories = fs::DirBuilder::new();
    let _recursive_directories = directories.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        let _private_directories = directories.mode(0o700);
    }
    directories.create(parent).map_err(|e| e.to_string())?;
    safe(path)?;
    let temp = parent.join(format!(".screen-timeout-{}", std::process::id()));
    let mut options = fs::OpenOptions::new();
    let _exclusive_options = options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let _private_options = options.mode(0o600);
    }
    let mut file = options.open(&temp).map_err(|e| e.to_string())?;
    let result = (|| {
        writeln!(file, "{seconds}")
            .and_then(|()| file.sync_all())
            .map_err(|e| e.to_string())?;
        safe(path)?;
        fs::rename(&temp, path).map_err(|e| e.to_string())?;
        Ok(match sync(parent) {
            Ok(()) => Saved::Durable,
            Err(error) => Saved::SyncFailed(error),
        })
    })();
    if let Err(error) = fs::remove_file(&temp)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(match result {
            Ok(_) => format!("Cannot remove screen timeout staging file: {error}"),
            Err(primary) => {
                format!("{primary}; cannot remove screen timeout staging file: {error}")
            }
        });
    }
    result
}
fn set_with_save(
    seconds: u16,
    path: &Path,
    persist: impl FnOnce(&Path, u16) -> Result<Saved, String>,
) -> Result<(), String> {
    if !SCREEN_TIMEOUTS.contains(&seconds) {
        return Err("Unsupported screen timeout".into());
    }
    if let Saved::SyncFailed(error) = persist(path, seconds)? {
        eprintln!("level=warn event=screen_timeout_sync message={error:?}");
        return Err("Timer saved; storage sync failed. Reboot persistence is uncertain.".into());
    }
    Ok(())
}
pub fn apply(seconds: u16) -> Result<(), String> {
    set_with_save(seconds, &setting_path()?, save)
}

pub fn valid_zone(zone: &str) -> bool {
    zone.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && zone.len() <= 96
        && zone.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_+-".contains(&c))
        })
}
pub fn zones() -> Vec<String> {
    let mut text = String::new();
    let Ok(file) = fs::File::open("/usr/share/zoneinfo/zone.tab") else {
        return Vec::new();
    };
    if file.take(65537).read_to_string(&mut text).is_err() || text.len() > 65536 {
        return Vec::new();
    }
    let mut zones: Vec<_> = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split('\t').nth(2))
        .filter(|zone| valid_zone(zone))
        .map(str::to_owned)
        .collect();
    zones.push("UTC".into());
    zones.sort();
    zones.dedup();
    zones
}
pub fn ip(text: &str) -> Option<std::net::Ipv4Addr> {
    text.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        let address = words
            .find(|word| *word == "inet")
            .and_then(|_| words.next())?
            .split('/')
            .next()?
            .parse::<std::net::Ipv4Addr>()
            .ok()?;
        (!address.is_loopback() && !address.is_unspecified() && !address.is_multicast())
            .then_some(address)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer_zone_and_ip_validation() {
        for zone in ["America/Vancouver", "UTC", "Etc/GMT+8"] {
            assert!(valid_zone(zone));
        }
        for zone in ["../etc/passwd", "/UTC", "a//b", "UTC\n", "--help", ""] {
            assert!(!valid_zone(zone));
        }
        assert_eq!(
            ip("3: wlan0 inet 10.0.0.137/24 scope global"),
            Some(std::net::Ipv4Addr::new(10, 0, 0, 137))
        );
        assert_eq!(ip("1: lo inet 127.0.0.1/8"), None);
        assert_eq!(ip("malformed"), None);
    }
    #[test]
    fn timer_apply_readback_and_failed_save() -> Result<(), String> {
        let scratch = crate::test_support::Scratch::new().map_err(|e| e.to_string())?;
        let root = scratch.0.canonicalize().map_err(|e| e.to_string())?;
        let path = root.join("screen-timeout");
        assert!(set_with_save(13, &path, save).is_err());
        for seconds in SCREEN_TIMEOUTS {
            set_with_save(seconds, &path, save)?;
            assert_eq!(read_timeout(&path), Some(seconds));
        }
        assert!(set_with_save(30, &root, save).is_err());
        Ok(())
    }
    #[test]
    fn preference_write_is_atomic_and_preserves_symlink_target() -> Result<(), String> {
        let scratch = crate::test_support::Scratch::new().map_err(|e| e.to_string())?;
        let path = scratch
            .0
            .canonicalize()
            .map_err(|e| e.to_string())?
            .join("settings/screen-timeout");
        assert!(matches!(save(&path, 60)?, Saved::Durable));
        assert_eq!(
            fs::read_to_string(&path).map_err(|e| e.to_string())?,
            "60\n"
        );
        assert!(matches!(save(&path, 0)?, Saved::Durable));
        #[cfg(unix)]
        {
            let link = scratch.0.join("link");
            std::os::unix::fs::symlink(&path, &link).map_err(|e| e.to_string())?;
            assert!(save(&link, 600).is_err());
            assert_eq!(fs::read_to_string(&path).map_err(|e| e.to_string())?, "0\n");
        }
        Ok(())
    }
    #[test]
    fn committed_timeout_sync_failure_keeps_timer_and_reports_uncertainty() -> Result<(), String> {
        let scratch = crate::test_support::Scratch::new().map_err(|e| e.to_string())?;
        let path = scratch
            .0
            .canonicalize()
            .map_err(|e| e.to_string())?
            .join("screen-timeout");
        let result = set_with_save(30, &path, |save_path, seconds| {
            save_with_sync(save_path, seconds, |_| {
                Err("injected directory sync failure".into())
            })
        });
        assert!(result.is_err_and(|error| error.contains("persistence is uncertain")));
        assert_eq!(read_timeout(&path), Some(30));
        assert_eq!(fs::read_to_string(path).map_err(|e| e.to_string())?, "30\n");
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn timeout_storage_rejects_unsafe_paths_before_creating_directories() -> Result<(), String> {
        use std::os::unix::fs::PermissionsExt;
        let scratch = crate::test_support::Scratch::new().map_err(|e| e.to_string())?;
        let root = scratch.0.canonicalize().map_err(|e| e.to_string())?;
        for path in [
            root.join("new/../screen-timeout"),
            root.join("control\nscreen-timeout"),
        ] {
            assert!(save(&path, 30).is_err());
        }
        assert!(!root.join("new").exists());
        let unsafe_parent = root.join("unsafe");
        fs::create_dir(&unsafe_parent).map_err(|e| e.to_string())?;
        fs::set_permissions(&unsafe_parent, fs::Permissions::from_mode(0o775))
            .map_err(|e| e.to_string())?;
        assert!(save(&unsafe_parent.join("settings/screen-timeout"), 30).is_err());
        assert!(!unsafe_parent.join("settings").exists());
        let path = root.join("private/settings/screen-timeout");
        assert!(matches!(save(&path, 60)?, Saved::Durable));
        for directory in [root.join("private"), root.join("private/settings")] {
            assert_eq!(
                fs::metadata(directory)
                    .map_err(|e| e.to_string())?
                    .permissions()
                    .mode()
                    & 0o777,
                0o700
            );
        }
        Ok(())
    }
}
