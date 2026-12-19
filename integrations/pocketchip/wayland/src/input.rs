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
        // This single-session prototype relinquishes devices on VT switch.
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
