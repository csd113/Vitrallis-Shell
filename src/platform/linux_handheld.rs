//! Linux sysfs/ALSA controls and session-specific application policy.
mod gpu;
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
    system::{Control, Percent, Power, Status, System, Wifi},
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
    fn hardware(&self) -> super::hardware::HardwareInfo {
        super::hardware::HardwareInfo::probe()
    }
    fn initialize(&mut self) {
        if cfg!(target_os = "linux")
            && let Err(reason) = saver::recover()
        {
            eprintln!("level=warn event=battery_saver_recovery message={reason:?}");
        }
        if let Err(error) = display::restore() {
            eprintln!("level=warn event=screen_timeout_restore message={error:?}");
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
        if let Control::Radio(radio, enabled) = control {
            return radio::apply(&Native, radio, enabled, status);
        }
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
            let result = display::apply(&Native, seconds);
            // Read back even on save failure: the timer may be restored or a
            // committed preference may have an uncertain durability result.
            status.screen_timeout = display::timeout(&Native);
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
            Control::Volume(_) => {
                status.volume = None;
                status.muted = None;
                let (volume, muted) =
                    audio(&Native.command("amixer", &["sget", "Power Amplifier"])?)?;
                status.volume = Some(volume);
                status.muted = muted;
            }
            Control::BatterySaver(_)
            | Control::Power(_)
            | Control::Timezone(_)
            | Control::ReadTimezone
            | Control::Radio(_, _) => {}
            Control::ScreenTimeout(_) => status.screen_timeout = display::timeout(&Native),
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
fn audio(value: &str) -> Result<(Percent, Option<bool>), String> {
    let mut level = None;
    let mut muted = None;
    for field in value
        .split('[')
        .skip(1)
        .filter_map(|s| s.split_once(']').map(|p| p.0))
    {
        if let Some(number) = field.strip_suffix('%') {
            let parsed = Percent::new(number.parse::<u8>().map_err(|e| e.to_string())?)?;
            if level.is_some_and(|previous| previous != parsed) {
                return Err("unequal audio channels".into());
            }
            level = Some(parsed);
        } else if matches!(field, "on" | "off") {
            let parsed = field == "off";
            if muted.is_some_and(|previous| previous != parsed) {
                return Err("unequal mute channels".into());
            }
            muted = Some(parsed);
        }
    }
    Ok((level.ok_or("missing audio percentage")?, muted))
}
fn wifi(radio: &str, state: &str) -> Option<Wifi> {
    match radio.trim() {
        "disabled" => Some(Wifi::Off),
        "enabled" => match state
            .trim()
            .strip_prefix("GENERAL.STATE:")?
            .split_whitespace()
            .next()?
        {
            "30" | "110" | "120" => Some(Wifi::Disconnected),
            "40" | "50" | "60" | "70" | "80" | "90" => Some(Wifi::Connecting),
            "100" => Some(Wifi::Connected),
            _ => None,
        },
        _ => None,
    }
}
fn snapshot(io: &impl Hardware) -> Status {
    let (battery, charging, external_power) = battery_status(io);
    let audio = io
        .command("amixer", &["sget", "Power Amplifier"])
        .ok()
        .and_then(|v| audio(&v).ok());
    let wifi_enabled = radio::read(io, super::system::Radio::Wifi).ok();
    let wifi = radio::connection(io, wifi_enabled);
    Status {
        hardware: super::hardware::HardwareInfo::default(),
        saver: super::system::Saver::default(),
        ip: ip(io),
        screen_timeout: display::timeout(io),
        timezone: io
            .command("timedatectl", &["show", "--property=Timezone", "--value"])
            .ok()
            .map(|text| text.trim().to_owned())
            .filter(|zone| display::valid_zone(zone)),
        timezones: display::zones(),
        calibration: Path::new(CALIBRATION).is_file(),
        battery,
        charging,
        external_power,
        wifi,
        wifi_enabled,
        bluetooth: radio::read(io, super::system::Radio::Bluetooth).ok(),
        brightness: brightness_percent(io),
        brightness_minimum: Percent::new(10).ok(),
        volume: audio.map(|v| v.0),
        muted: audio.and_then(|v| v.1),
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

fn external_power(io: &impl Hardware, supplies: &[String]) -> Option<bool> {
    let mut seen = false;
    let mut unknown = false;
    for name in supplies {
        let kind = supply_read(io, name, "type");
        let supported = matches!(name.as_str(), "axp20x-ac" | "axp20x-usb")
            || kind.as_deref().is_some_and(|text| {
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
    let sources = if supplies.is_empty() {
        vec!["axp20x-ac".into(), "axp20x-usb".into()]
    } else {
        supplies.to_vec()
    };
    let power = external_power(io, &sources);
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
    let read = |property| supply_read(io, name, property);
    if read("present").as_deref().map(str::trim) != Some("1") {
        return (None, None, power);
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
    (battery, charging, power)
}

fn apply(io: &impl Hardware, control: Control) -> Result<(), String> {
    match control {
        Control::Radio(_, _) => Err("Radio control requires readback".into()),
        Control::BatterySaver(_) => Err("Battery Saver requires a recovery journal".into()),
        Control::ScreenTimeout(seconds) => display::apply(io, seconds),
        Control::Timezone(_) | Control::ReadTimezone => {
            Err("Time zone requires an available selection".into())
        }
        Control::Brightness(value) => {
            let _supported_brightness = brightness(io)?;
            io.write(BRIGHTNESS, &format!("{}\n", brightness_level(value)))
        }
        Control::Volume(value) => {
            let _supported_audio = audio(&io.command("amixer", &["sget", "Power Amplifier"])?)?;
            io.command(
                "amixer",
                &["sset", "Power Amplifier", &format!("{}%", value.value())],
            )
            .map(|_| ())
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
            assert_eq!(
                battery_status(&Supply {
                    status,
                    current,
                    online
                }),
                (capacity, charging, power)
            );
        }
        Ok(())
    }

    #[test]
    fn kernel_battery_uses_sysfs_and_never_falls_back_to_i2c() -> Result<(), String> {
        struct Kernel {
            capacity: &'static str,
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
        assert_eq!(battery_status(&io).0, None);
        io.status = "broken";
        assert_eq!(battery_status(&io).1, None);
        io.status = "Full";
        assert_eq!(battery_status(&io).1, None); // No cell.
        io.present = "1";
        assert_eq!(battery_status(&io).1, Some(false));
        assert!(
            io.unexpected.borrow().is_empty(),
            "battery status must not write or shell out: {:?}",
            io.unexpected.borrow()
        );
        Ok(())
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
        assert_eq!(byte("0x64\n")?, 100);
        for value in ["64", "0x100", "0xgg", "", "0x01 extra"] {
            assert!(byte(value).is_err());
        }
        assert_eq!(
            audio("Mono: Playback 15 [50%] [-5dB] [off]")?,
            (Percent::new(50)?, Some(true))
        );
        for value in ["", "[101%]", "[-1%]", "[50%] [60%]", "[4%] [on] [off]"] {
            assert!(audio(value).is_err());
        }
        assert_eq!(
            wifi("enabled", "GENERAL.STATE:100 (connected)"),
            Some(Wifi::Connected)
        );
        assert_eq!(wifi("disabled", ""), Some(Wifi::Off));
        assert_eq!(wifi("enabled", "GENERAL.STATE:20 (unavailable)"), None);
        assert_eq!(wifi("bad", "GENERAL.STATE:100"), None);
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
        let io = Fake {
            current: "1",
            max: "10",
            writes: RefCell::default(),
            registers: None,
        };
        assert!(apply(&io, Control::Power(Power::Shutdown)).is_err());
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
