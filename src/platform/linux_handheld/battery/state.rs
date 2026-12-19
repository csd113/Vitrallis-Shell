//! Read-only status shared by the shell and compositor. Never used for power decisions.
use std::{
    fs::{self, File},
    io::Read,
    os::unix::fs::MetadataExt,
    time::Duration,
};

pub const DIRECTORY: &str = "/run/vitrallis-battery";
pub const STATUS: &str = "/run/vitrallis-battery/status";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Warning {
    Low,
    Critical,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Status {
    pub capacity: Option<u8>,
    pub charging: Option<bool>,
    pub external: Option<bool>,
    pub warning: Option<Warning>,
}

// Linux uptime includes suspend and does not jump with wall-clock corrections.
pub fn uptime() -> Option<Duration> {
    let mut value = String::new();
    let _bytes = File::open("/proc/uptime")
        .ok()?
        .take(128)
        .read_to_string(&mut value)
        .ok()?;
    Duration::try_from_secs_f64(value.split_whitespace().next()?.parse().ok()?).ok()
}

pub fn trusted_directory() -> bool {
    fs::symlink_metadata(DIRECTORY)
        .is_ok_and(|m| m.is_dir() && m.uid() == 0 && m.mode() & 0o022 == 0)
}

pub fn read() -> Option<Status> {
    if !trusted_directory() {
        return None;
    }
    let meta = fs::symlink_metadata(STATUS).ok()?;
    if !meta.is_file() || meta.uid() != 0 || meta.mode() & 0o022 != 0 || meta.len() > 64 {
        return None;
    }
    let mut value = String::new();
    let _bytes = File::open(STATUS)
        .ok()?
        .take(65)
        .read_to_string(&mut value)
        .ok()?;
    parse(&value, uptime()?)
}

pub fn parse(value: &str, now: Duration) -> Option<Status> {
    fn flag(value: &str) -> Result<Option<bool>, ()> {
        match value {
            "-" => Ok(None),
            "0" => Ok(Some(false)),
            "1" => Ok(Some(true)),
            _ => Err(()),
        }
    }
    let mut fields = value.split_ascii_whitespace();
    let at = Duration::from_millis(fields.next()?.parse().ok()?);
    if now.checked_sub(at)? >= Duration::from_secs(4) {
        return None;
    }
    let capacity = match fields.next()? {
        "-" => None,
        n => Some(n.parse::<u8>().ok().filter(|v| *v <= 100)?),
    };
    let charging = flag(fields.next()?).ok()?;
    let external = flag(fields.next()?).ok()?;
    let warning = match fields.next()? {
        "-" => None,
        "low" if charging == Some(false) => Some(Warning::Low),
        "critical" if charging == Some(false) => Some(Warning::Critical),
        _ => return None,
    };
    fields.next().is_none().then_some(Status {
        capacity,
        charging,
        external,
        warning,
    })
}
