use crate::{Result, SIZE, Session};
use smithay::{
    backend::{
        input::{AbsolutePositionEvent, Event, InputEvent, KeyState, KeyboardKeyEvent, TouchEvent},
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        session::{Event as SeatEvent, Session as _, libseat::LibSeatSession},
    },
    input::{
        keyboard::FilterResult,
        touch::{DownEvent, MotionEvent, UpEvent},
    },
    reexports::{calloop::LoopHandle, input::Libinput},
    utils::SERIAL_COUNTER,
};

pub fn open(events: &LoopHandle<'_, Session>) -> Result<LibSeatSession> {
    let (seat, notifier) = LibSeatSession::new()?;
    if !seat.is_active() {
        return Err("launch from the active local VT".into());
    }
    let mut input =
        Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(seat.clone().into());
    input
        .udev_assign_seat(&seat.seat())
        .map_err(|()| "libinput seat assignment failed")?;
    let backend = LibinputInputBackend::new(input.clone());
    events.insert_source(notifier, move |event, _, state| {
        // Relinquish the devices when leaving the local login session.
        if matches!(event, SeatEvent::PauseSession) {
            input.suspend();
            state.failure = Some("seat deactivated".into());
        }
    })?;
    events.insert_source(backend, |event, _, state| state.input(event))?;
    Ok(seat)
}

impl Session {
    fn input(&mut self, event: InputEvent<LibinputInputBackend>) {
        if matches!(
            event,
            InputEvent::Keyboard { .. }
                | InputEvent::TouchDown { .. }
                | InputEvent::TouchMotion { .. }
                | InputEvent::TouchUp { .. }
        ) {
            self.idle.activity = Instant::now();
            if self.idle.asleep {
                if let Err(error) = self.idle.power(false) {
                    self.failure = Some(format!("cannot wake display: {error}"));
                }
                self.touch.clone().cancel(self);
                return;
            }
        }
        let touch = self.touch.clone();
        let focus = self
            .active
            .clone()
            .map(|surface| (surface, (0., 0.).into()));
        match event {
            InputEvent::DeviceAdded { mut device } if device.name() == "1c25000.rtp" => {
                // Match the stock Debian PocketCHIP resistive-panel calibration.
                if let Err(error) =
                    device.config_calibration_set_matrix([-1., 0., 1., 0., -1.18, 1.09])
                {
                    self.failure = Some(format!("touch calibration: {error:?}"));
                }
            }
            InputEvent::Keyboard { event } => {
                // Smithay adds the XKB offset to evdev codes. Only KEY_POWER
                // is the PocketCHIP launcher button. Forward KEY_HOME to apps.
                const KEY_POWER: u32 = 116;
                if event.key_code().raw().checked_sub(8) == Some(KEY_POWER) {
                    if event.state() == KeyState::Pressed && self.home.is_some() {
                        self.focus(self.home.clone());
                    }
                    return;
                }
                self.keyboard.clone().input::<(), _>(
                    self,
                    event.key_code(),
                    event.state(),
                    SERIAL_COUNTER.next_serial(),
                    event.time_msec(),
                    |_, _, _| FilterResult::Forward,
                );
            }
            InputEvent::TouchDown { event } => touch.down(
                self,
                focus,
                &DownEvent {
                    slot: event.slot(),
                    time: event.time_msec(),
                    serial: SERIAL_COUNTER.next_serial(),
                    location: event.position_transformed(SIZE.into()),
                },
            ),
            InputEvent::TouchMotion { event } => touch.motion(
                self,
                focus,
                &MotionEvent {
                    slot: event.slot(),
                    time: event.time_msec(),
                    location: event.position_transformed(SIZE.into()),
                },
            ),
            InputEvent::TouchUp { event } => touch.up(
                self,
                &UpEvent {
                    slot: event.slot(),
                    time: event.time_msec(),
                    serial: SERIAL_COUNTER.next_serial(),
                },
            ),
            InputEvent::TouchCancel { .. } => touch.cancel(self),
            InputEvent::TouchFrame { .. } => touch.frame(self),
            _ => {}
        }
    }
}

use std::{
    fs,
    io::Read,
    path::PathBuf,
    time::{Duration, Instant},
};

const POWER: &str = "/sys/class/backlight/backlight/bl_power";

pub struct Idle {
    setting: Option<PathBuf>,
    activity: Instant,
    checked: Option<Instant>,
    asleep: bool,
}

impl Idle {
    pub fn awake(&self) -> bool {
        !self.asleep
    }

    pub fn new(native: bool) -> Result<Self> {
        let setting = if native {
            let home = PathBuf::from(std::env::var_os("HOME").ok_or("missing HOME")?);
            if !home.is_absolute() {
                return Err("HOME must be absolute".into());
            }
            Some(home.join(".config/vitrallis/screen-timeout"))
        } else {
            None
        };
        Ok(Self {
            setting,
            activity: Instant::now(),
            checked: None,
            asleep: false,
        })
    }

    fn seconds(&self) -> Option<u64> {
        let path = self.setting.as_ref()?;
        let meta = fs::symlink_metadata(path).ok()?;
        if !meta.is_file() || meta.len() > 15 {
            return None;
        }
        let mut value = String::new();
        fs::File::open(path)
            .ok()?
            .take(16)
            .read_to_string(&mut value)
            .ok()?;
        value
            .trim()
            .parse()
            .ok()
            .filter(|seconds| matches!(seconds, 30 | 60 | 120 | 300 | 600 | 1800))
    }

    pub fn tick(&mut self) -> Result<()> {
        if self.setting.is_none()
            || self
                .checked
                .is_some_and(|last| last.elapsed() < Duration::from_secs(1))
        {
            return Ok(());
        }
        self.checked = Some(Instant::now());
        let sleep = self
            .seconds()
            .is_some_and(|limit| self.activity.elapsed().as_secs() >= limit);
        if sleep != self.asleep {
            self.power(sleep)?;
        }
        Ok(())
    }

    fn power(&mut self, sleep: bool) -> Result<()> {
        fs::write(POWER, if sleep { "4" } else { "0" })?;
        self.asleep = sleep;
        Ok(())
    }
}

impl Drop for Idle {
    fn drop(&mut self) {
        if self.asleep {
            let _ = self.power(false);
        }
    }
}
