//! Linux sysfs/ALSA controls and session-specific application policy.
pub mod battery;
#[cfg(target_os = "linux")]
mod devices;
mod gpu;
#[cfg(target_os = "linux")]
mod mixer;
#[cfg(any(target_os = "linux", test))]
mod radio;
use super::Platform;
pub use gpu::setup_notice as gpu_setup_notice;
mod display;
pub mod recovery;
mod saver;

#[derive(Debug, Clone, Copy)]
pub struct LinuxHandheld;
impl Platform for LinuxHandheld {
    fn fullscreen(&self) -> bool {
        true
    }
    fn resolution(&self) -> (u16, u16) {
        crate::layout::DISPLAY_480X272
    }
    fn prepare_app(&self, app: &mut crate::app::AppEntry) {
        // LXTerminal normally relays new windows to an existing server. Keep
        // Terminal and the Wi-Fi manager in their own supervised process groups.
        if app.manifest.runtime.is_none()
            && app.manifest.entry == std::path::Path::new("/usr/bin/lxterminal")
            && !app.manifest.args.iter().any(|arg| arg == "--no-remote")
        {
            app.manifest.args.insert(0, "--no-remote".into());
        }
    }
}

use super::{
    command,
    system::{Control, Percent, Power, Status, System},
};
use std::{
    fs::{self, File},
    io::Read,
    path::Path,
};
// External OS utility name, retained verbatim; see the device source audit.
pub const CALIBRATION: &str = "/usr/local/bin/pocketchip-calibration";
const BRIGHTNESS: &str = "/sys/class/backlight/backlight/brightness";
const MAX_BRIGHTNESS: &str = "/sys/class/backlight/backlight/max_brightness";

trait Hardware {
    fn supervised_power(&self) -> Option<battery::state::Status> {
        None
    }
    fn kernel_battery(&self) -> bool {
        false
    }
    fn power_supplies(&self) -> Vec<String> {
        Vec::new()
    }
    fn read(&self, path: &str) -> Result<String, String>;
    fn write(&self, path: &str, value: &str) -> Result<(), String>;
    fn command(&self, name: &str, args: &[&str]) -> Result<String, String>;
}
struct Native;
impl Hardware for Native {
    fn supervised_power(&self) -> Option<battery::state::Status> {
        // A missing or expired supervisor report means unknown status. Do
        // not resume direct PMIC access while the supervisor owns sampling.
        battery::state::trusted_directory().then(|| battery::state::read().unwrap_or_default())
    }
    fn kernel_battery(&self) -> bool {
        Path::new("/sys/class/power_supply/axp20x-battery").exists()
    }
    fn power_supplies(&self) -> Vec<String> {
        fs::read_dir("/sys/class/power_supply")
            .into_iter()
            .flatten()
            .take(24)
            .filter_map(Result::ok)
            .filter_map(|item| item.file_name().into_string().ok())
            .filter(|name| {
                name.len() <= 64
                    && name
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte))
            })
            .collect()
    }
    fn read(&self, path: &str) -> Result<String, String> {
        let mut value = String::new();
        let _bytes_read = File::open(path)
            .map_err(|e| e.to_string())?
            .take(129)
            .read_to_string(&mut value)
            .map_err(|e| e.to_string())?;
        if value.len() > 128 {
            return Err("oversized hardware value".into());
        }
        Ok(value)
    }
    fn write(&self, path: &str, value: &str) -> Result<(), String> {
        // Never create a missing sysfs node.
        use std::io::Write;
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .and_then(|mut file| file.write_all(value.as_bytes()))
            .map_err(|e| e.to_string())
    }
    fn command(&self, name: &str, args: &[&str]) -> Result<String, String> {
        // Do not resolve privileged operations through the inherited PATH.
        let path = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"]
            .into_iter()
            .map(|dir| format!("{dir}/{name}"))
            .find(|path| Path::new(path).is_file())
            .ok_or_else(|| format!("{name} unavailable"))?;
        command::run(&path, args)
    }
}
impl System for LinuxHandheld {
    #[cfg(target_os = "linux")]
    fn monitor(&self) -> Option<Box<dyn super::system::Monitor>> {
        Some(Box::<devices::Devices>::default())
    }
    fn hardware(&self) -> super::hardware::HardwareInfo {
        super::hardware::HardwareInfo::probe()
    }
    fn initialize(&mut self) {
        if cfg!(target_os = "linux")
            && let Err(reason) = saver::recover()
        {
            eprintln!("level=warn event=battery_saver_recovery message={reason:?}");
        }
    }
    fn refresh(&mut self) -> Status {
        let mut status = snapshot(&Native);
        if cfg!(target_os = "linux") {
            status.saver = saver::status();
        }
        status
    }
    fn control(&mut self, control: Control, status: &mut Status) -> Result<(), String> {
        if control == Control::ReadTimezone {
            let actual =
                Native.command("timedatectl", &["show", "--property=Timezone", "--value"])?;
            if !display::valid_zone(actual.trim()) {
                return Err("Invalid time zone readback".into());
            }
            status.timezone = Some(actual.trim().into());
            status.clock = command::clock();
            return Ok(());
        }
        if let Control::Timezone(index) = control {
            let zone = status
                .timezones
                .get(index)
                .filter(|zone| display::valid_zone(zone))
                .ok_or("Time zone unavailable")?;
            let _timezone_set_output = Native
                .command("timedatectl", &["--no-ask-password", "set-timezone", zone])
                .map_err(|error| format!("Time zone change denied or unavailable: {error}"))?;
            let actual =
                Native.command("timedatectl", &["show", "--property=Timezone", "--value"])?;
            if actual.trim() != zone {
                return Err("Time zone readback did not match".into());
            }
            status.timezone = Some(actual.trim().into());
            status.clock = command::clock();
            return Ok(());
        }
        if let Control::ScreenTimeout(seconds) = control {
            let result = display::apply(seconds);
            // Read back even on save failure: the timer may be restored or a
            // committed preference may have an uncertain durability result.
            status.screen_timeout = display::timeout();
            return result;
        }
        if let Control::BatterySaver(enabled) = control {
            let result = saver::set(enabled);
            status.saver = saver::status();
            status.brightness = brightness_percent(&Native);
            return result;
        }
        let command = if status.saver.enabled
            && let Control::Brightness(level) = control
        {
            Control::Brightness(Percent::new(level.value().min(50))?)
        } else {
            control
        };
        apply(&Native, command)?;
        match control {
            Control::Brightness(_) => {
                status.brightness = brightness_percent(&Native);
                let _verified_brightness =
                    status.brightness.ok_or("brightness readback unavailable")?;
            }
            Control::Volume(_)
            | Control::BatterySaver(_)
            | Control::Power(_)
            | Control::Timezone(_)
            | Control::ReadTimezone
            | Control::Radio(_, _) => {}
            Control::ScreenTimeout(_) => status.screen_timeout = display::timeout(),
        }
        Ok(())
    }
}
fn byte(register_text: &str) -> Result<u8, String> {
    let value = register_text
        .trim()
        .strip_prefix("0x")
        .ok_or("expected hexadecimal register")?;
    if value.len() != 2 {
        return Err("expected one register byte".into());
    }
    u8::from_str_radix(value, 16).map_err(|e| e.to_string())
}
fn register(io: &impl Hardware, address: &str) -> Option<u8> {
    // Same forced bus/address access as the reference; i2c-tools is optional.
    byte(
        &io.command("i2cget", &["-y", "-f", "0", "0x34", address, "b"])
            .ok()?,
    )
    .ok()
}
fn brightness(io: &impl Hardware) -> Result<(u8, u8), String> {
    let max = io
        .read(MAX_BRIGHTNESS)?
        .trim()
        .parse::<u8>()
        .map_err(|e| e.to_string())?;
    let current = io
        .read(BRIGHTNESS)?
        .trim()
        .parse::<u8>()
        .map_err(|e| e.to_string())?;
    // This backlight driver uses native levels 1..10. Fail closed on another driver.
    if max != 10 || !(1..=max).contains(&current) {
        return Err("unsupported backlight range".into());
    }
    Ok((current, max))
}
fn brightness_percent(io: &impl Hardware) -> Option<Percent> {
    let (level, _) = brightness(io).ok()?;
    Percent::new(level.checked_mul(10)?).ok()
}

fn brightness_level(percent: Percent) -> u8 {
    (percent.snapped().value() / 10).max(1)
}
fn snapshot(io: &impl Hardware) -> Status {
    let (battery, charging, external_power) = battery_status(io);
    Status {
        hardware: super::hardware::HardwareInfo::default(),
        saver: super::system::Saver::default(),
        ip: ip(io),
        screen_timeout: display::timeout(),
        timezone: io
            .command("timedatectl", &["show", "--property=Timezone", "--value"])
            .ok()
            .map(|text| text.trim().to_owned())
            .filter(|zone| display::valid_zone(zone)),
        timezones: display::zones(),
        calibration: !super::wayland_session() && Path::new(CALIBRATION).is_file(),
        battery,
        charging,
        external_power,
        wifi: None,
        wifi_enabled: None,
        bluetooth: None,
        brightness: brightness_percent(io),
        brightness_minimum: Percent::new(10).ok(),
        volume: None,
        muted: None,
        clock: command::clock(),
        power_controls: cfg!(target_os = "linux"),
    }
}
fn ip(io: &impl Hardware) -> Option<std::net::Ipv4Addr> {
    ["wlan0", "usb0"].into_iter().find_map(|device| {
        io.command(
            "ip",
            &["-o", "-4", "addr", "show", "dev", device, "scope", "global"],
        )
        .ok()
        .and_then(|text| display::ip(&text))
    })
}
fn battery_status(io: &impl Hardware) -> (Option<Percent>, Option<bool>, Option<bool>) {
    if let Some(status) = io.supervised_power() {
        return (
            status.capacity.and_then(|v| Percent::new(v).ok()),
            status.charging,
            status.external,
        );
    }
    let supplies = io.power_supplies();
    if io.kernel_battery() || !supplies.is_empty() {
        return kernel_power(io, &supplies);
    }
    let input = register(io, "0x00");
    let operation = register(io, "0x01");
    let present = operation.is_some_and(|value| value & 0x20 != 0);
    let battery = present
        .then(|| register(io, "0xb9"))
        .flatten()
        .and_then(|value| Percent::new(value).ok());
    // The AXP209 input-status register's bit 2 is battery-current direction
    // (into the battery), the same register and bit Linux uses for Charging.
    let charging = present
        .then(|| input.map(|value| value & 0x04 != 0))
        .flatten();
    (battery, charging, input.map(|value| value & 0x50 != 0))
}

const SUPPLY_ROOT: &str = "/sys/class/power_supply";

fn supply_read(io: &impl Hardware, name: &str, property: &str) -> Option<String> {
    io.read(&format!("{SUPPLY_ROOT}/{name}/{property}")).ok()
}

fn external_power(io: &impl Hardware, supplies: &[impl AsRef<str>]) -> Option<bool> {
    let mut seen = false;
    let mut unknown = false;
    for supply in supplies {
        let name = supply.as_ref();
        let supported = matches!(name, "axp20x-ac" | "axp20x-usb")
            || supply_read(io, name, "type").is_some_and(|text| {
                matches!(
                    text.trim(),
                    "Mains" | "USB" | "USB_C" | "USB_PD" | "USB_DCP" | "USB_CDP"
                )
            });
        if !supported {
            continue;
        }
        seen = true;
        match supply_read(io, name, "online").as_deref().map(str::trim) {
            Some("1") => return Some(true),
            Some("0") => (),
            _ => unknown = true,
        }
    }
    (seen && !unknown).then_some(false)
}

fn kernel_power(
    io: &impl Hardware,
    supplies: &[String],
) -> (Option<Percent>, Option<bool>, Option<bool>) {
    let power = if supplies.is_empty() {
        external_power(io, &["axp20x-ac", "axp20x-usb"])
    } else {
        external_power(io, supplies)
    };
    let mut batteries = supplies
        .iter()
        .filter(|name| supply_read(io, name, "type").is_some_and(|kind| kind.trim() == "Battery"));
    let name = if io.kernel_battery() {
        "axp20x-battery"
    } else {
        let Some(candidate) = batteries.next() else {
            return (None, None, power);
        };
        if batteries.next().is_some() {
            return (None, None, power);
        }
        candidate
    };
    let (battery, charging) = kernel_cell(io, name).unwrap_or_default();
    (battery, charging, power)
}

fn kernel_cell(io: &impl Hardware, name: &str) -> Option<(Option<Percent>, Option<bool>)> {
    let read = |property| supply_read(io, name, property);
    if read("present").as_deref().map(str::trim) != Some("1") {
        return None;
    }
    let battery = read("capacity")
        .and_then(|value| value.trim().parse().ok())
        .and_then(|value| Percent::new(value).ok());
    let status = read("status");
    let charging = match status.as_deref().map(str::trim) {
        Some("Charging") => Some(true),
        Some("Discharging" | "Not charging" | "Full") => Some(false),
        // This exact upstream driver's CURRENT_NOW is signed: positive into
        // the cell, negative for discharge. Unknown/zero stays unknown.
        _ if name == "axp20x-battery" => read("current_now")
            .and_then(|value| value.trim().parse::<i64>().ok())
            .and_then(|current| (current != 0).then_some(current > 0)),
        _ => None,
    };
    Some((battery, charging))
}

fn apply(io: &impl Hardware, control: Control) -> Result<(), String> {
    match control {
        Control::Radio(radio, _) => Err(format!("{} unavailable", radio.label())),
        Control::Volume(_) => Err("Volume unavailable".into()),
        Control::BatterySaver(_) => Err("Battery Saver requires a recovery journal".into()),
        Control::ScreenTimeout(seconds) => display::apply(seconds),
        Control::Timezone(_) | Control::ReadTimezone => {
            Err("Time zone requires an available selection".into())
        }
        Control::Brightness(value) => {
            let _supported_brightness = brightness(io)?;
            io.write(BRIGHTNESS, &format!("{}\n", brightness_level(value)))
        }
        Control::Power(power) => io
            .command(
                "systemctl",
                &[
                    "--no-ask-password",
                    match power {
                        Power::Reboot => "reboot",
                        Power::Shutdown => "poweroff",
                    },
                ],
            )
            .map(|_| ()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    #[test]
    fn axp209_charging_falls_back_to_signed_driver_current_only_when_status_is_unknown()
    -> Result<(), String> {
        struct Supply {
            status: &'static str,
            current: &'static str,
            online: &'static str,
        }
        impl Hardware for Supply {
            fn kernel_battery(&self) -> bool {
                true
            }
            fn read(&self, path: &str) -> Result<String, String> {
                match path {
                    "/sys/class/power_supply/axp20x-battery/present" => Ok("1".into()),
                    "/sys/class/power_supply/axp20x-battery/capacity" => Ok("73".into()),
                    "/sys/class/power_supply/axp20x-battery/status" => Ok(self.status.into()),
                    "/sys/class/power_supply/axp20x-battery/current_now" => Ok(self.current.into()),
                    "/sys/class/power_supply/axp20x-battery/voltage_now" => Ok("3480000".into()),
                    "/sys/class/power_supply/axp20x-ac/online" => Ok("0".into()),
                    "/sys/class/power_supply/axp20x-usb/online" => Ok(self.online.into()),
                    _ => Err("Missing sample".into()),
                }
            }
            fn write(&self, _: &str, _: &str) -> Result<(), String> {
                Err("Read-only fixture".into())
            }
            fn command(&self, _: &str, _: &[&str]) -> Result<String, String> {
                Err("Must not use I2C while a kernel battery is present".into())
            }
        }
        let capacity = Some(Percent::new(73)?);
        for (status, current, online, charging, power) in [
            ("Charging", "0", "1", Some(true), Some(true)),
            ("Unknown", "380000", "1", Some(true), Some(true)),
            ("Unknown", "0", "1", None, Some(true)),
            ("Unknown", "-100000", "0", Some(false), Some(false)),
            ("Full", "2000", "1", Some(false), Some(true)),
            ("Not charging", "0", "1", Some(false), Some(true)),
            ("Discharging", "-160000", "0", Some(false), Some(false)),
        ] {
            let supply = Supply {
                status,
                current,
                online,
            };
            assert_eq!(battery_status(&supply), (capacity, charging, power));
            let sample = battery::sample(&supply).ok_or("missing AXP20x sample")?;
            let mut policy = battery::Policy::default();
            let at = std::time::Duration::from_mins(1);
            let _first = policy.update(std::time::Duration::from_secs(58), Some(sample));
            let _next = policy.update(at, Some(sample));
            let snapshot = battery::state::parse(&policy.encode(sample, at), at)
                .ok_or("invalid supervisor snapshot")?;
            assert_eq!((snapshot.charging, snapshot.external), (charging, power));
            assert_eq!(snapshot.warning.is_some(), charging == Some(false));
        }
        Ok(())
    }

    #[test]
    fn kernel_battery_uses_sysfs_and_never_falls_back_to_i2c() -> Result<(), String> {
        use battery::sample;

        struct Kernel {
            capacity: &'static str,
            voltage: &'static str,
            present: &'static str,
            status: &'static str,
            unexpected: RefCell<Vec<String>>,
        }
        impl Hardware for Kernel {
            fn kernel_battery(&self) -> bool {
                true
            }
            fn read(&self, path: &str) -> Result<String, String> {
                let value = match path {
                    "/sys/class/power_supply/axp20x-battery/capacity" => self.capacity,
                    "/sys/class/power_supply/axp20x-battery/voltage_now" => self.voltage,
                    "/sys/class/power_supply/axp20x-battery/present" => self.present,
                    "/sys/class/power_supply/axp20x-battery/status" => self.status,
                    "/sys/class/power_supply/axp20x-usb/online" => "1",
                    "/sys/class/power_supply/axp20x-ac/online" => "0",
                    _ => return Err("missing".into()),
                };
                Ok(value.into())
            }
            fn write(&self, path: &str, value: &str) -> Result<(), String> {
                self.unexpected
                    .borrow_mut()
                    .push(format!("write {path}={value}"));
                Err("the kernel battery is read-only".into())
            }
            fn command(&self, name: &str, args: &[&str]) -> Result<String, String> {
                self.unexpected
                    .borrow_mut()
                    .push(format!("command {name} {args:?}"));
                Err("the kernel battery must never use forced I2C".into())
            }
        }
        let mut io = Kernel {
            capacity: "95\n",
            voltage: "3299999\n",
            present: "1",
            status: "Charging\n",
            unexpected: RefCell::default(),
        };
        assert_eq!(
            battery_status(&io),
            (Some(Percent::new(95)?), Some(true), Some(true))
        );
        io.capacity = "101";
        assert_eq!(battery_status(&io).0, None);
        io.capacity = "95";
        io.present = "0";
        assert!(sample(&io).is_none());
        assert_eq!(battery_status(&io).0, None);
        io.status = "broken";
        assert_eq!(battery_status(&io).1, None);
        io.status = "Full";
        assert_eq!(battery_status(&io).1, None); // No cell.
        io.present = "1";
        assert_eq!(battery_status(&io).1, Some(false));
        check_policy(sample(&io).ok_or("missing AXP209 reading")?);
        for voltage in ["", "bad", "0", "3299", "4504501"] {
            io.voltage = voltage;
            assert!(sample(&io).is_none());
        }
        assert!(
            io.unexpected.borrow().is_empty(),
            "battery status must not write or shell out: {:?}",
            io.unexpected.borrow()
        );
        Ok(())
    }

    fn check_policy(initial: battery::Sample) {
        use battery::{Decision, Policy};
        use std::time::Duration;
        assert_eq!(initial.mv, 3299);
        let mut policy = Policy::default();
        let check = |state: &mut Policy, second, mv, charging| {
            let mut reading = initial;
            reading.mv = mv;
            reading.charging = charging;
            state.update(Duration::from_secs(second), Some(reading))
        };
        let mut pair = |second: u64, mv, charging| {
            assert_eq!(
                check(&mut policy, second.saturating_sub(2), mv, charging),
                Decision::None
            );
            check(&mut policy, second, mv, charging)
        };
        for (second, mv, expected) in [
            (30, 3475, Decision::None),
            (60, 3450, Decision::None),
            (120, 3500, Decision::None),
            (180, 3451, Decision::Warn15),
            (240, 3550, Decision::None),
            (300, 3499, Decision::None),
            (360, 3551, Decision::None),
            (420, 3499, Decision::Warn15),
            (450, 3375, Decision::None),
            (480, 3374, Decision::Warn05),
            (510, 3400, Decision::None),
            (540, 3300, Decision::None),
            (570, 3401, Decision::None),
        ] {
            assert_eq!(pair(second, mv, Some(false)), expected, "at {second}s");
        }
        assert_eq!(pair(600, 3350, Some(true)), Decision::None);
        assert_eq!(pair(630, 3350, None), Decision::None);
        assert_eq!(pair(660, 3300, Some(false)), Decision::Warn05);
        assert_eq!(pair(690, 3299, Some(true)), Decision::Poweroff);
        assert_eq!(check(&mut policy, 718, 3299, Some(false)), Decision::None);
        assert_eq!(check(&mut policy, 720, 3299, None), Decision::None);
        assert_eq!(check(&mut policy, 720, 3299, Some(false)), Decision::None);
        assert_eq!(check(&mut policy, 748, 3400, Some(false)), Decision::None);
        assert_eq!(check(&mut policy, 750, 3200, Some(false)), Decision::None);
        assert_eq!(
            policy.update(Duration::from_secs(778), None),
            Decision::None
        );
        assert_eq!(check(&mut policy, 780, 3299, Some(false)), Decision::None);
        assert_eq!(check(&mut policy, 808, 3600, Some(true)), Decision::None);
        assert_eq!(check(&mut policy, 810, 3600, Some(true)), Decision::None);
        assert_eq!(check(&mut policy, 838, 3299, Some(false)), Decision::None);
        let decision = check(&mut policy, 840, 3299, Some(false));
        assert_eq!(decision, Decision::Warn05AndPoweroff);
        let time = Duration::from_mins(14);
        let sink = Fake {
            current: "1",
            max: "10",
            writes: RefCell::default(),
            registers: None,
        };
        assert!(battery::dispatch(&sink, decision, time, time).is_err());
        assert_eq!(
            sink.writes.borrow().as_slice(),
            ["systemctl [\"--no-ask-password\", \"poweroff\"]"]
        );
        let encoded = policy.encode(initial, time);
        let status = battery::state::parse(&encoded, time);
        assert_eq!(
            status.and_then(|s| s.warning),
            Some(battery::state::Warning::Critical)
        );
        assert_eq!(status.and_then(|s| s.external), Some(true));
        assert_eq!(status.and_then(|s| s.charging), Some(false));
        assert!(battery::state::parse(&encoded, Duration::from_secs(844)).is_none());
        assert!(battery::state::parse(&encoded, Duration::from_secs(839)).is_none());
        for bad in [
            "840000 101 0 1 -",
            "840000 - 1 1 low",
            "840000 20 0 1 invalid",
            "840000 12 0 1 - extra",
        ] {
            assert!(battery::state::parse(bad, time).is_none(), "{bad}");
        }
    }

    struct Fake {
        current: &'static str,
        max: &'static str,
        writes: RefCell<Vec<String>>,
        registers: Option<[u8; 3]>,
    }
    impl Hardware for Fake {
        fn read(&self, path: &str) -> Result<String, String> {
            Ok(if path == BRIGHTNESS {
                self.current
            } else {
                self.max
            }
            .into())
        }
        fn write(&self, path: &str, value: &str) -> Result<(), String> {
            self.writes.borrow_mut().push(format!("{path}={value}"));
            Ok(())
        }
        fn command(&self, name: &str, args: &[&str]) -> Result<String, String> {
            self.writes.borrow_mut().push(format!("{name} {args:?}"));
            if name == "i2cget"
                && let Some(registers) = self.registers
            {
                let index = match args.get(4) {
                    Some(&"0x00") => 0,
                    Some(&"0x01") => 1,
                    Some(&"0xb9") => 2,
                    _ => return Err("unexpected register".into()),
                };
                return Ok(format!(
                    "0x{:02x}",
                    registers.get(index).ok_or("missing register fixture")?
                ));
            }
            Err("unavailable".into())
        }
    }
    #[test]
    fn parsers_reject_malformed_data() -> Result<(), String> {
        use super::radio::wifi;
        use crate::platform::system::Wifi;
        assert_eq!(byte("0x64\n")?, 100);
        for value in ["64", "0x100", "0xgg", "", "0x01 extra"] {
            assert!(byte(value).is_err());
        }
        assert_eq!(wifi(false, 100), Some(Wifi::Off));
        assert_eq!(wifi(true, 100), Some(Wifi::Connected));
        assert_eq!(wifi(true, 20), None);
        Ok(())
    }
    #[test]
    fn backlight_is_bounded_and_missing_data_is_nonfatal() -> Result<(), String> {
        let mut io = Fake {
            current: "5",
            max: "10",
            writes: RefCell::default(),
            registers: None,
        };
        assert_eq!(brightness_percent(&io), Some(Percent::new(50)?));
        for value in (10..=100).step_by(10) {
            assert_eq!(brightness_level(Percent::new(value)?), value / 10);
        }
        for value in 0..=100 {
            let next_value = Percent::new(value)?;
            assert!((1..=10).contains(&brightness_level(next_value)));
            apply(&io, Control::Brightness(next_value))?;
        }
        assert!(
            io.writes
                .borrow()
                .last()
                .is_some_and(|s| s.ends_with("=10\n"))
        );
        io.max = "255";
        let count = io.writes.borrow().len();
        assert!(apply(&io, Control::Brightness(Percent::new(100)?)).is_err());
        assert_eq!(io.writes.borrow().len(), count);
        io.current = "broken";
        let status = snapshot(&io);
        assert_eq!(status.battery, None);
        assert_eq!(status.brightness, None);
        assert_eq!(status.wifi, None);
        assert_eq!(status.volume, None);
        assert_eq!(status.bluetooth, None);
        Ok(())
    }
    #[test]
    fn battery_flags_distinguish_external_power_charging_and_invalid_gauge() -> Result<(), String> {
        let mut io = Fake {
            current: "5",
            max: "10",
            writes: RefCell::default(),
            registers: Some([0x14, 0x20, 73]),
        };
        let status = snapshot(&io);
        assert_eq!(status.battery, Some(Percent::new(73)?));
        assert_eq!(status.charging, Some(true));
        assert_eq!(status.external_power, Some(true));
        io.registers = Some([0x10, 0x20, 100]);
        assert_eq!(snapshot(&io).charging, Some(false)); // Full on external power.
        io.registers = Some([0x01, 0x20, 0x7f]);
        let refreshed_status = snapshot(&io);
        assert_eq!(refreshed_status.battery, None); // Gauge not initialized.
        assert_eq!(refreshed_status.external_power, Some(false)); // Boot source is not live power.
        io.registers = Some([0, 0, 73]);
        assert_eq!(snapshot(&io).battery, None); // No battery.
        io.registers = Some([0, 0x20, 0x80 | 0x49]);
        assert_eq!(snapshot(&io).battery, None); // Suspended gauge.
        Ok(())
    }
    #[test]
    fn power_uses_only_fixed_arguments_and_propagates_denial() {
        use battery::{Decision, dispatch};
        use std::time::Duration;
        let io = Fake {
            current: "1",
            max: "10",
            writes: RefCell::default(),
            registers: None,
        };
        let at = Duration::from_secs(30);
        assert!(dispatch(&io, Decision::Warn05, at, at).is_ok());
        assert!(dispatch(&io, Decision::Poweroff, at, Duration::from_secs(32)).is_err());
        assert!(dispatch(&io, Decision::Poweroff, at, Duration::ZERO).is_err());
        assert!(
            io.writes.borrow().is_empty(),
            "stale or warning-only decisions cannot dispatch"
        );
        assert!(dispatch(&io, Decision::Poweroff, at, at).is_err());
        assert_eq!(
            io.writes.borrow().first().map(String::as_str),
            Some("systemctl [\"--no-ask-password\", \"poweroff\"]")
        );
    }
}

#[cfg(test)]
mod terminal_tests {
    use super::*;
    #[test]
    fn terminal_windows_keep_separate_owners_and_preserve_the_network_command() {
        let mut app = crate::platform::generic::demo_apps(Path::new("/vitrallis")).remove(0);
        app.manifest.entry = "/usr/bin/lxterminal".into();
        app.manifest.args = vec!["-e".into(), "nmtui".into()];
        let original = app.clone();
        crate::platform::generic::Generic.prepare_app(&mut app);
        assert_eq!(app, original);
        LinuxHandheld.prepare_app(&mut app);
        LinuxHandheld.prepare_app(&mut app);
        assert_eq!(app.manifest.args, ["--no-remote", "-e", "nmtui"]);
        assert_eq!(app.id, original.id);
        app.manifest.entry = "/usr/bin/another-terminal".into();
        app.manifest.args = original.manifest.args;
        LinuxHandheld.prepare_app(&mut app);
        assert_eq!(app.manifest.args, ["-e", "nmtui"]);
    }
}

/// A supervised terminal owns authentication; no password enters the launcher.
pub fn timezone_app(zone: &str) -> Result<crate::app::AppEntry, String> {
    if !display::valid_zone(zone) {
        return Err("Invalid time zone".into());
    }
    let binary = std::env::current_exe().map_err(|e| e.to_string())?;
    let binary_text = binary.to_str().ok_or("Non-UTF-8 executable path")?;
    // LXTerminal parses --command with GLib shell quoting. Quote both arguments.
    let quote = |text: &str| format!("'{}'", text.replace('\'', "'\\''"));
    Ok(crate::app::AppEntry {
        source: crate::app::AppSource::System,
        id: "vitrallis-timezone-authentication".into(),
        name: "Time zone authentication".into(),
        icon: None,
        unavailable: None,
        manifest: crate::app::AppManifest {
            entry: "/usr/bin/lxterminal".into(),
            args: vec![
                "--no-remote".into(),
                "--title=Time zone".into(),
                format!(
                    "--command={} --set-timezone {}",
                    quote(binary_text),
                    quote(zone)
                )
                .into(),
            ],
            ..crate::app::AppManifest::default()
        },
    })
}
pub fn authenticate_timezone(zone: &str) -> Result<(), String> {
    if !display::valid_zone(zone) || !display::zones().iter().any(|candidate| candidate == zone) {
        return Err("Time zone is not in the installed zone database".into());
    }
    println!(
        "Set device time zone to {zone}\nEnter your device password if prompted.\nCtrl+C cancels.\n"
    );
    let status = std::process::Command::new("/usr/bin/sudo")
        .args([
            "--",
            "/usr/bin/timedatectl",
            "--no-ask-password",
            "set-timezone",
            zone,
        ])
        .status()
        .map_err(|e| e.to_string())?;
    let actual = Native.command("timedatectl", &["show", "--property=Timezone", "--value"])?;
    let accepted = status.success() && actual.trim() == zone;
    println!(
        "{}\nCurrent time zone: {}\n\nPress Enter to return to System Settings.",
        if accepted {
            "Time zone saved."
        } else {
            "Time zone was not changed."
        },
        actual.trim()
    );
    // Read only the acknowledgement, never an authentication secret.
    let mut input = String::new();
    let _acknowledgement_bytes = std::io::BufRead::read_line(
        &mut std::io::BufReader::new(std::io::stdin().take(1024)),
        &mut input,
    )
    .map_err(|e| e.to_string())?;
    if accepted {
        Ok(())
    } else {
        Err("Time zone change cancelled or denied".into())
    }
}
