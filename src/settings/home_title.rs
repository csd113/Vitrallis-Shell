//! Single-line Home title editor with the shared native touch keyboard.
use super::{Page, Settings};
use crate::{
    input::Action,
    layout::{Layout, Rect},
    navigation::Direction,
    preferences::HomeTitle,
};
use sdl2::{
    event::Event,
    keyboard::{Keycode, Mod},
};

const COLUMNS: usize = 11;
const ROWS: i32 = 4;
const CANCEL: usize = 44;
const CLEAR: usize = 45;
const DELETE: usize = 46;
const SHIFT: usize = 47;
pub(super) const SAVE: usize = 48;

impl Settings {
    pub fn editing(&self) -> bool {
        self.open && self.page == Page::HomeTitle
    }

    pub const fn title_preview(layout: &Layout) -> [Rect; 2] {
        let scale = layout.text_scale;
        let first = Rect {
            y: layout.title.h.saturating_add(4_i32.saturating_mul(scale)),
            h: 16_i32.saturating_mul(scale),
            ..layout.title
        };
        [
            first,
            Rect {
                y: first.y.saturating_add(first.h),
                ..first
            },
        ]
    }

    pub fn title_targets(&self, layout: &Layout) -> impl Iterator<Item = (usize, String, Rect)> {
        let scale = layout.text_scale;
        let [_, hint] = Self::title_preview(layout);
        let top = hint.y.saturating_add(hint.h);
        let row = layout.footer.y.saturating_sub(top) / ROWS;
        let keys =
            self.title_keyboard
                .targets(layout, top, row, i32::try_from(COLUMNS).unwrap_or(11_i32));
        let cell = layout.footer.w / 5_i32;
        keys.enumerate()
            .map(|(index, (_, label, bounds))| (index, label, bounds))
            .chain(
                [
                    (CANCEL, "Cancel"),
                    (CLEAR, "Clear"),
                    (DELETE, "Erase"),
                    (SHIFT, self.title_keyboard.label()),
                    (SAVE, "Save"),
                ]
                .into_iter()
                .enumerate()
                .map(move |(column, (index, label))| {
                    (
                        index,
                        label.to_owned(),
                        Rect {
                            x: layout.footer.x.saturating_add(
                                i32::try_from(column).unwrap_or(0_i32).saturating_mul(cell),
                            ),
                            w: cell.saturating_sub(2_i32.saturating_mul(scale)),
                            y: layout.footer.y,
                            h: layout.footer.h.saturating_sub(2_i32.saturating_mul(scale)),
                        },
                    )
                }),
            )
    }

    pub(super) fn title_text_event(&mut self, event: &Event) -> bool {
        if let Event::TextInput {
            text,
            timestamp: _,
            window_id: _,
        } = event
        {
            HomeTitle::append(&mut self.title_draft, text);
            return true;
        }
        let Event::KeyDown {
            keycode: Some(key),
            keymod,
            repeat,
            timestamp: _,
            window_id: _,
            scancode: _,
        } = event
        else {
            return false;
        };
        match *key {
            Keycode::Backspace => {
                let _removed = self.title_draft.pop();
            }
            Keycode::A
                if keymod
                    .intersects(Mod::LCTRLMOD | Mod::RCTRLMOD | Mod::LGUIMOD | Mod::RGUIMOD) =>
            {
                self.title_draft.clear();
            }
            Keycode::Tab if !repeat => {
                self.title_step(!keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD));
            }
            _ => return false,
        }
        self.clear_pointer();
        true
    }

    const fn title_step(&mut self, forward: bool) {
        let count = self.title_keyboard.characters().len();
        self.selected = if forward {
            match self.selected {
                SAVE => 0,
                index if index.saturating_add(1) == count => CANCEL,
                index => index.saturating_add(1),
            }
        } else {
            match self.selected {
                0 => SAVE,
                CANCEL => count.saturating_sub(1),
                index => index.saturating_sub(1),
            }
        };
    }

    fn title_vertical(&mut self, down: bool) {
        let count = self.title_keyboard.characters().len();
        let column = self.selected % COLUMNS;
        if self.selected >= CANCEL {
            if !down {
                let last_row = count.saturating_sub(1) / COLUMNS;
                self.selected = last_row
                    .saturating_mul(COLUMNS)
                    .saturating_add(
                        self.selected.saturating_sub(CANCEL).saturating_mul(COLUMNS) / 5,
                    )
                    .min(count.saturating_sub(1));
            }
        } else if down {
            let next_row = (self.selected / COLUMNS).saturating_add(1);
            let start = next_row.saturating_mul(COLUMNS);
            self.selected = if start >= count {
                CANCEL.saturating_add(column.saturating_mul(5) / COLUMNS)
            } else {
                start.saturating_add(column).min(count.saturating_sub(1))
            };
        } else if self.selected >= COLUMNS {
            self.selected = self.selected.saturating_sub(COLUMNS);
        }
    }

    pub(super) fn title_input(&mut self, action: Action) {
        match action {
            Action::Back | Action::System => self.page(Page::Device),
            Action::Move(Direction::Left | Direction::Right) => {
                self.title_step(action == Action::Move(Direction::Right));
            }
            Action::Move(Direction::Up | Direction::Down) => {
                self.title_vertical(action == Action::Move(Direction::Down));
            }
            Action::Activate => self.activate_title(self.selected),
            Action::SelectAndActivate(index) => {
                if (CANCEL..=SAVE).contains(&index)
                    || index < self.title_keyboard.characters().len()
                {
                    self.selected = index;
                    self.activate_title(index);
                }
            }
            Action::Page(_) => (),
        }
    }

    fn activate_title(&mut self, index: usize) {
        match index {
            CANCEL => self.page(Page::Device),
            CLEAR => self.title_draft.clear(),
            DELETE => {
                let _removed = self.title_draft.pop();
            }
            SHIFT => self.title_keyboard = self.title_keyboard.next(),
            SAVE => self.save_home_title(HomeTitle::save),
            _ => {
                if let Some(key) = self
                    .title_keyboard
                    .characters()
                    .get(index..)
                    .and_then(|keys| keys.chars().next())
                {
                    HomeTitle::append(&mut self.title_draft, key.encode_utf8(&mut [0; 4]));
                }
            }
        }
    }

    fn save_home_title(&mut self, save: impl FnOnce(&HomeTitle) -> Result<(), String>) {
        let title = HomeTitle::new(&self.title_draft);
        match save(&title) {
            Ok(()) => {
                self.home_title = title;
                self.page(Page::Device);
                self.message = "Home title saved".into();
            }
            Err(error) => self.message = format!("Could not save Home title: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_is_reachable_and_all_targets_fit_and_can_receive_keyboard_focus() -> Result<(), String>
    {
        let mut settings = Settings::default();
        settings.show();
        settings.page(Page::Device);
        assert_eq!(
            settings.input(Action::SelectAndActivate(super::super::HOME_TITLE_ROW)),
            None
        );
        assert!(settings.editing());
        for (w, h) in [(320, 200), (480, 272), (800, 480), (1280, 720)] {
            let layout = Layout::home(w, h)?;
            for _ in 0_usize..3 {
                let targets: Vec<_> = settings.title_targets(&layout).collect();
                for (index, _, bounds) in &targets {
                    assert!(bounds.h >= 8_i32.saturating_mul(layout.text_scale));
                    assert!(bounds.x >= 0_i32 && bounds.x.saturating_add(bounds.w) <= i32::from(w));
                    assert!(
                        bounds.y >= layout.title.h
                            && bounds.y.saturating_add(bounds.h) <= i32::from(h)
                    );
                    assert_eq!(
                        targets
                            .iter()
                            .filter(|(other, _, _)| other == index)
                            .count(),
                        1
                    );
                }
                let mut reached = std::collections::BTreeSet::new();
                for _ in &targets {
                    assert!(
                        settings
                            .event(
                                &Event::KeyDown {
                                    keycode: Some(Keycode::Tab),
                                    keymod: Mod::NOMOD,
                                    repeat: false,
                                    timestamp: 0,
                                    window_id: 0,
                                    scancode: None,
                                },
                                &layout
                            )
                            .is_none()
                    );
                    let _first_visit = reached.insert(settings.selected);
                }
                assert_eq!(reached.len(), targets.len());
                settings.title_keyboard = settings.title_keyboard.next();
            }
        }
        settings.title_draft = "trial".into();
        settings.save_home_title(|_| Err("read-only test".into()));
        assert!(settings.message.contains("read-only test"));
        assert_eq!(settings.home_title.as_str(), "VITRALLIS");
        settings.save_home_title(|_| Ok(()));
        assert_eq!(settings.home_title.as_str(), "trial");
        assert_eq!(settings.page, Page::Device);
        assert_eq!(settings.selected, super::super::HOME_TITLE_ROW);
        Ok(())
    }
}
