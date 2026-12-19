//! Only a fresh read of the same adapter can confirm a radio change.
use crate::platform::system::{Radio, Status, Wifi};

pub(super) const fn wifi(enabled: bool, state: u32) -> Option<Wifi> {
    if !enabled {
        return Some(Wifi::Off);
    }
    match state {
        30 | 110 | 120 => Some(Wifi::Disconnected),
        40 | 50 | 60 | 70 | 80 | 90 => Some(Wifi::Connecting),
        100 => Some(Wifi::Connected),
        _ => None,
    }
}

pub(super) struct Reading {
    pub path: String,
    pub enabled: bool,
    pub connection: Option<Wifi>,
}
pub(super) trait Radios {
    fn read(&self, radio: Radio) -> Result<Reading, String>;
    fn set(&self, radio: Radio, path: &str, enabled: bool) -> Result<(), String>;
}

pub(super) fn update(status: &mut Status, radio: Radio, reading: Option<&Reading>) {
    let enabled = reading.map(|value| value.enabled);
    match radio {
        Radio::Wifi => {
            status.wifi_enabled = enabled;
            status.wifi = reading.and_then(|value| value.connection);
        }
        Radio::Bluetooth => status.bluetooth = enabled,
    }
}

pub(super) fn apply(
    io: &impl Radios,
    radio: Radio,
    enabled: bool,
    status: &mut Status,
) -> Result<(), String> {
    update(status, radio, None);
    let before = io.read(radio)?;
    let result = io.set(radio, &before.path, enabled);
    // A timeout may follow a successful write. Always re-query, including on denial.
    let after = io.read(radio).ok();
    update(status, radio, after.as_ref());
    if let Err(error) = &result {
        eprintln!(
            "level=warn event=radio_command radio={radio:?} requested={enabled} error={error:?}"
        );
    }
    if after.is_some_and(|value| value.path == before.path && value.enabled == enabled) {
        Ok(())
    } else {
        result
            .map_err(|error| format!("{} change denied or unavailable: {error}", radio.label()))?;
        Err(format!(
            "{} change not confirmed; check adapter / radio block",
            radio.label()
        ))
    }
}

#[cfg(target_os = "linux")]
mod bus;
#[cfg(target_os = "linux")]
pub(super) use bus::Bus;

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum CommandOutcome {
        Apply,
        Ignore,
        Deny,
        FailAfterApply,
    }
    struct Fake {
        enabled: Cell<bool>,
        missing: Cell<bool>,
        outcome: CommandOutcome,
        disappear_after_apply: bool,
        calls: RefCell<Vec<Radio>>,
    }
    impl Radios for Fake {
        fn read(&self, radio: Radio) -> Result<Reading, String> {
            self.calls.borrow_mut().push(radio);
            if self.missing.get() {
                return Err("no adapter".into());
            }
            Ok(Reading {
                path: "/adapter".into(),
                enabled: self.enabled.get(),
                connection: wifi(self.enabled.get(), 30),
            })
        }
        fn set(&self, radio: Radio, path: &str, enabled: bool) -> Result<(), String> {
            self.calls.borrow_mut().push(radio);
            assert_eq!(path, "/adapter");
            if self.outcome == CommandOutcome::Deny {
                return Err("permission denied".into());
            }
            if self.outcome != CommandOutcome::Ignore {
                self.enabled.set(enabled);
            }
            self.missing.set(self.disappear_after_apply);
            if self.outcome == CommandOutcome::FailAfterApply {
                return Err("command timed out after applying the change".into());
            }
            Ok(())
        }
    }
    fn fake() -> Fake {
        Fake {
            enabled: Cell::new(false),
            missing: Cell::new(false),
            outcome: CommandOutcome::Apply,
            disappear_after_apply: false,
            calls: RefCell::default(),
        }
    }
    #[test]
    fn confirmed_radio_state_succeeds_after_command_failure() -> Result<(), String> {
        for radio in [Radio::Wifi, Radio::Bluetooth] {
            let mut io = fake();
            io.outcome = CommandOutcome::FailAfterApply;
            let mut status = Status::default();
            for enabled in [true, false] {
                apply(&io, radio, enabled, &mut status)?;
                assert_eq!(
                    if radio == Radio::Wifi {
                        status.wifi_enabled
                    } else {
                        status.bluetooth
                    },
                    Some(enabled)
                );
            }
        }
        Ok(())
    }
    #[test]
    fn disappeared_radio_never_claims_success_after_command() {
        for radio in [Radio::Wifi, Radio::Bluetooth] {
            for outcome in [CommandOutcome::Apply, CommandOutcome::FailAfterApply] {
                let mut io = fake();
                io.disappear_after_apply = true;
                io.outcome = outcome;
                let mut status = Status::default();
                assert!(apply(&io, radio, true, &mut status).is_err());
                assert_eq!(
                    if radio == Radio::Wifi {
                        status.wifi_enabled
                    } else {
                        status.bluetooth
                    },
                    None
                );
            }
        }
    }
    #[test]
    fn radios_toggle_both_directions_using_fixed_commands_and_readback() -> Result<(), String> {
        for radio in [Radio::Wifi, Radio::Bluetooth] {
            let io = fake();
            let mut status = Status::default();
            for enabled in [true, false] {
                apply(&io, radio, enabled, &mut status)?;
                assert_eq!(
                    if radio == Radio::Wifi {
                        status.wifi_enabled
                    } else {
                        status.bluetooth
                    },
                    Some(enabled)
                );
            }
            assert_eq!(*io.calls.borrow(), [radio; 6]);
        }
        Ok(())
    }
    #[test]
    fn missing_denied_and_unconfirmed_radios_do_not_claim_success() {
        for radio in [Radio::Wifi, Radio::Bluetooth] {
            let mut io = fake();
            let mut status = Status::default();
            io.missing.set(true);
            assert!(apply(&io, radio, true, &mut status).is_err());
            assert_eq!(io.calls.borrow().len(), 1);
            io.missing.set(false);
            io.outcome = CommandOutcome::Deny;
            assert!(apply(&io, radio, true, &mut status).is_err());
            io.outcome = CommandOutcome::Ignore;
            assert!(apply(&io, radio, true, &mut status).is_err());
            assert_eq!(
                if radio == Radio::Wifi {
                    status.wifi_enabled
                } else {
                    status.bluetooth
                },
                Some(false)
            );
        }
    }
}
