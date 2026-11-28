//! Monotonic one-app countdown. A close request is advisory and sent once.
use crate::settings::pointer::{ContactId, Phase, contact};
use crate::{
    input::Action,
    layout::{Layout, Rect},
    navigation::Direction,
    process::Session,
};
use sdl2::{event::Event, keyboard::Keycode};
use std::time::{Duration, Instant};

const COUNTDOWN: Duration = Duration::from_secs(10);
const RESPONSE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Countdown(Instant),
    Closing(Instant),
    Attention,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Return,
    Close,
}

#[derive(Debug)]
pub struct Prompt {
    pub session: Session,
    pub name: String,
    stage: Stage,
    seconds: u64,
    pub selected: usize,
    pub reason: String,
    pointer: Option<(ContactId, usize)>,
}

impl Prompt {
    pub fn new(session: Session, name: String, now: Instant) -> Self {
        Self {
            session,
            name,
            stage: Stage::Countdown(now.checked_add(COUNTDOWN).unwrap_or(now)),
            seconds: COUNTDOWN.as_secs(),
            selected: 0,
            reason: String::new(),
            pointer: None,
        }
    }

    pub fn readout(&self) -> String {
        match self.stage {
            Stage::Countdown(_) if self.seconds == 1 => "will close in 1 second.".into(),
            Stage::Countdown(_) => format!("will close in {} seconds.", self.seconds),
            Stage::Closing(_) => "Waiting for the app to close...".into(),
            Stage::Attention => self.reason.clone(),
        }
    }

    pub const fn clear_pointer(&mut self) {
        self.pointer = None;
    }

    pub const fn can_close(&self) -> bool {
        !matches!(self.stage, Stage::Closing(_))
    }

    pub fn fail(&mut self, message: String) {
        self.reason = message;
        self.stage = Stage::Attention;
        self.selected = 0;
    }

    pub fn requested(&mut self, now: Instant) {
        self.stage = Stage::Closing(now.checked_add(RESPONSE).unwrap_or(now));
        self.selected = 0;
        self.pointer = None;
    }

    pub fn tick(&mut self, now: Instant) -> (bool, Option<Decision>) {
        match self.stage {
            Stage::Countdown(deadline) if now >= deadline => (true, Some(Decision::Close)),
            Stage::Countdown(deadline) => {
                let remaining = deadline.saturating_duration_since(now);
                let seconds = remaining
                    .as_secs()
                    .saturating_add(u64::from(remaining.subsec_nanos() != 0));
                (
                    std::mem::replace(&mut self.seconds, seconds) != seconds,
                    None,
                )
            }
            Stage::Closing(deadline) if now >= deadline => {
                self.fail("App needs attention. Return to finish its work.".into());
                (true, None)
            }
            Stage::Closing(_) | Stage::Attention => (false, None),
        }
    }

    pub const fn selection(&mut self, action: Action) -> Option<Decision> {
        match action {
            Action::Back | Action::SelectAndActivate(0) => Some(Decision::Return),
            Action::Move(Direction::Left | Direction::Up) => {
                self.selected = 0;
                None
            }
            Action::Move(Direction::Right | Direction::Down) if self.can_close() => {
                self.selected = 1;
                None
            }
            Action::Activate if self.selected == 0 => Some(Decision::Return),
            Action::SelectAndActivate(1) | Action::Activate if self.can_close() => {
                Some(Decision::Close)
            }
            Action::Activate
            | Action::SelectAndActivate(_)
            | Action::Move(_)
            | Action::System
            | Action::Page(_) => None,
        }
    }

    pub fn event(&mut self, event: &Event, layout: &Layout) -> (bool, Option<Decision>) {
        let before = self.selected;
        if let Some((id, phase, x, y)) = contact(event, layout) {
            let hit = buttons(layout).iter().position(|rect| rect.contains(x, y));
            if phase == Phase::Down {
                self.pointer = if self.pointer.is_some() {
                    None
                } else {
                    hit.map(|index| (id, index))
                };
            } else if phase == Phase::Up
                && let Some(index) = hit
                && self.pointer.take() == Some((id, index))
            {
                return (true, self.selection(Action::SelectAndActivate(index)));
            } else if phase == Phase::Up {
                self.pointer = None;
            }
            return (false, None);
        }
        let action = if matches!(
            event,
            Event::KeyDown {
                keycode: Some(Keycode::Space),
                repeat: false,
                timestamp: _,
                window_id: _,
                scancode: _,
                keymod: _
            }
        ) {
            Some(Action::Activate)
        } else {
            crate::input::action(event, layout, 0)
        };
        let decision = action.and_then(|value| self.selection(value));
        (before != self.selected || decision.is_some(), decision)
    }
}

pub fn panel(layout: &Layout) -> Rect {
    let width = i32::from(layout.width);
    let h = 142_i32.saturating_mul(layout.text_scale);
    Rect {
        x: layout.title.x,
        y: (i32::from(layout.height).saturating_sub(h)) / 2_i32,
        w: width.saturating_sub(layout.title.x.saturating_mul(2_i32)),
        h,
    }
}

pub fn buttons(layout: &Layout) -> [Rect; 2] {
    let frame = panel(layout);
    let gap = 8_i32.saturating_mul(layout.text_scale);
    let width = frame.w.saturating_sub(gap.saturating_mul(3_i32)) / 2_i32;
    let height = 36_i32.saturating_mul(layout.text_scale);
    [0_i32, 1_i32].map(|index| Rect {
        x: frame
            .x
            .saturating_add(gap)
            .saturating_add(index.saturating_mul(width.saturating_add(gap))),
        y: frame
            .y
            .saturating_add(frame.h)
            .saturating_sub(height.saturating_add(gap)),
        w: width,
        h: height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saver_countdown_rounds_up_and_close_waits_without_repeating() -> Result<(), String> {
        let now = Instant::now();
        let offset = |ms| {
            now.checked_add(Duration::from_millis(ms))
                .ok_or("Clock overflow")
        };
        let mut modal = Prompt::new(Session::fixture("Notepad"), "Notepad".into(), now);
        assert_eq!(modal.selection(Action::Activate), Some(Decision::Return));
        assert_eq!(modal.tick(offset(1)?), (false, None));
        assert_eq!(modal.tick(offset(9001)?), (true, None));
        assert_eq!(modal.readout(), "will close in 1 second.");
        assert_eq!(modal.tick(offset(10000)?), (true, Some(Decision::Close)));
        modal.requested(offset(10000)?);
        assert_eq!(modal.selection(Action::SelectAndActivate(1)), None);
        assert_eq!(modal.tick(offset(12000)?), (true, None));
        assert!(modal.readout().contains("needs attention"));
        assert_eq!(modal.tick(offset(39001)?), (false, None));
        assert_eq!(modal.selection(Action::Back), Some(Decision::Return));
        Ok(())
    }

    #[test]
    fn saver_touch_matches_same_contact_and_button_at_device_size() -> Result<(), String> {
        let layout = Layout::home(480, 272)?;
        let [return_button, close_button] = buttons(&layout);
        let mut modal = Prompt::new(Session::fixture("Files"), "Files".into(), Instant::now());
        let coordinates = |bounds: Rect| -> Result<(f32, f32), String> {
            let x = i16::try_from(bounds.x.saturating_add(bounds.w / 2_i32))
                .map_err(|error| error.to_string())?;
            let y = i16::try_from(bounds.y.saturating_add(bounds.h / 2_i32))
                .map_err(|error| error.to_string())?;
            Ok((f32::from(x) / 480.0, f32::from(y) / 272.0))
        };
        let down = |bounds| -> Result<Event, String> {
            let (x, y) = coordinates(bounds)?;
            Ok(Event::FingerDown {
                timestamp: 0,
                touch_id: 4,
                finger_id: 7,
                x,
                y,
                dx: 0.0,
                dy: 0.0,
                pressure: 1.0,
            })
        };
        let up = |bounds, finger_id| -> Result<Event, String> {
            let (x, y) = coordinates(bounds)?;
            Ok(Event::FingerUp {
                timestamp: 1,
                touch_id: 4,
                finger_id,
                x,
                y,
                dx: 0.0,
                dy: 0.0,
                pressure: 0.0,
            })
        };
        assert_eq!(modal.event(&down(close_button)?, &layout).1, None);
        assert_eq!(modal.event(&up(return_button, 7)?, &layout).1, None);
        assert_eq!(modal.event(&down(close_button)?, &layout).1, None);
        assert_eq!(modal.event(&up(close_button, 8)?, &layout).1, None);
        assert_eq!(modal.event(&down(close_button)?, &layout).1, None);
        assert_eq!(
            modal.event(&up(close_button, 7)?, &layout).1,
            Some(Decision::Close)
        );
        assert_eq!(modal.event(&down(return_button)?, &layout).1, None);
        assert_eq!(
            modal.event(&up(return_button, 7)?, &layout).1,
            Some(Decision::Return)
        );
        Ok(())
    }
}
