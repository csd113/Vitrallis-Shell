//! Device controls, guarded power actions and the paged time-zone selector.
use super::{Page, Request, Settings, footer::BACK};
use crate::{input::Action, navigation::Direction, platform::system::Control};
impl Settings {
    pub fn page(&mut self, page: Page) {
        if self.page == Page::Storage && page != Page::Storage {
            self.storage.close();
        }
        if page == Page::Storage {
            self.storage_parent = Page::Home;
            self.storage.enter();
            self.storage_view = super::StorageView::Overview;
            self.storage_start = 0;
        }
        let previous_page = self.page;
        self.page = page;
        self.selected = if page == Page::HomeTitle {
            self.title_draft = self.home_title.as_str().to_owned();
            self.title_keyboard = crate::text_entry::KeyboardPage::default();
            super::home_title::SAVE
        } else if page == Page::KeepRunning {
            self.policy_start = 0;
            if self.policy_apps.is_empty() { BACK } else { 0 }
        } else if previous_page == Page::KeepRunning && page == Page::Applications {
            1
        } else if previous_page == Page::HomeTitle && page == Page::Device {
            self.title_draft.clear();
            super::HOME_TITLE_ROW
        } else if page == Page::Home && previous_page == Page::Power {
            super::footer::POWER_SETTINGS
        } else if page == Page::Home {
            super::HOME
                .iter()
                .position(|&option| option == previous_page)
                .unwrap_or(0)
        } else if matches!(page, Page::About | Page::TorDetails) {
            BACK
        } else {
            0
        };
        self.confirmation = None;
        self.update_confirmation = None;
        self.clear_pointer();
        self.message.clear();
    }
    /// Start a guarded power action from the Settings overview.
    pub(super) fn begin_power(&mut self, power: crate::platform::system::Power) {
        if self.pending || !self.status.power_controls {
            self.message = "Power control unavailable on this device".into();
            return;
        }
        self.confirmation = Some((power, std::time::Instant::now()));
        self.selected = 0;
        self.message.clear();
        self.clear_pointer();
    }
    /// Cancel is the default, and Escape always cancels, regardless of focus.
    pub(super) fn power_input(&mut self, action: Action) -> Option<Request> {
        match action {
            Action::Back | Action::System | Action::Page(_) => self.back(),
            Action::Move(Direction::Right | Direction::Down) => self.selected = 1,
            Action::Move(Direction::Left | Direction::Up) => self.selected = 0,
            Action::SelectAndActivate(index) if index < 2 => {
                self.selected = index;
                return self.power_input(Action::Activate);
            }
            Action::Activate => {
                let (power, time) = self.confirmation.take()?;
                let confirm = self.selected == 1
                    && time.elapsed() < std::time::Duration::from_secs(15)
                    && !self.pending
                    && self.status.power_controls;
                self.selected = 0;
                self.message.clear();
                self.clear_pointer();
                return confirm.then_some(Request::Control(Control::Power(power)));
            }
            Action::SelectAndActivate(_) => {}
        }
        None
    }
    /// Device rows: screen timeout, touch calibration, startup splash and Home title.
    pub(super) fn device_input(&mut self, action: Action) -> Option<Request> {
        if matches!(action, Action::Back | Action::System | Action::Page(_)) {
            self.back();
            return None;
        }
        match action {
            Action::Move(Direction::Left | Direction::Right) if self.selected == 0 => {
                return self.timeout(action == Action::Move(Direction::Right));
            }
            Action::Move(Direction::Left | Direction::Right) if self.selected == 2 => {
                self.set_startup_splash(action == Action::Move(Direction::Right));
            }
            Action::Move(direction) => self.move_rows(direction),
            Action::SelectAndActivate(index) if index < super::DEVICE_ROWS => {
                self.selected = index;
                return self.device_input(Action::Activate);
            }
            Action::Activate => match self.selected {
                0 => return self.timeout(true),
                1 if !self.pending && self.status.calibration => return Some(Request::Calibration),
                2 => self.set_startup_splash(!self.startup_splash.0),
                super::HOME_TITLE_ROW => self.page(Page::HomeTitle),
                _ => self.message = "Control unavailable on this device".into(),
            },
            Action::SelectAndActivate(_) | Action::Page(_) | Action::Back | Action::System => {}
        }
        None
    }
    fn set_startup_splash(&mut self, enabled: bool) {
        let splash = crate::preferences::StartupSplash(enabled);
        match splash.save() {
            Ok(()) => {
                self.startup_splash = splash;
                self.message = "Saved. Applies next time Vitrallis starts.".into();
            }
            Err(error) => self.message = format!("Could not save startup splash: {error}"),
        }
    }
    pub(super) fn timeout(&self, up: bool) -> Option<Request> {
        if self.pending {
            return None;
        }
        let current = self.status.screen_timeout?;
        let choices = crate::platform::system::SCREEN_TIMEOUTS;
        let value = if up {
            choices
                .into_iter()
                .find(|&value| value > current)
                .unwrap_or(0)
        } else {
            choices
                .into_iter()
                .rev()
                .find(|&value| value < current)
                .unwrap_or(1800)
        };
        Some(Request::Control(Control::ScreenTimeout(value)))
    }
    /// Bounded, paged time-zone selector reached from Date & Time.
    pub(super) fn zone_input(&mut self, action: Action) -> Option<Request> {
        let count = self.status.timezones.len();
        if count == 0 {
            self.page(Page::DateTime);
            return None;
        }
        match action {
            Action::Back | Action::System => {
                self.page(Page::DateTime);
            }
            Action::SelectAndActivate(index)
                if index < 5 && self.zone_start.saturating_add(index) < count =>
            {
                self.selected = index;
                return self.zone_input(Action::Activate);
            }
            Action::SelectAndActivate(BACK) => self.page(Page::DateTime),
            Action::Activate if !self.pending => {
                let index = self.zone_start.saturating_add(self.selected);
                self.page(Page::DateTime);
                return (index < count).then_some(Request::Control(Control::Timezone(index)));
            }
            Action::Move(direction) => {
                if direction == Direction::Down
                    && self.selected.saturating_add(1) >= self.visible_zones()
                {
                    self.selected = BACK;
                    return None;
                }
                let current = self.zone_start.saturating_add(self.selected);
                let index = match direction {
                    Direction::Up => current.saturating_sub(1),
                    Direction::Down => (current.saturating_add(1)).min(count.saturating_sub(1)),
                    Direction::Left => current.saturating_sub(5),
                    Direction::Right => (current.saturating_add(5)).min(count.saturating_sub(1)),
                };
                self.zone_start = index.checked_div(5).unwrap_or(0).saturating_mul(5);
                self.selected = index % 5;
            }
            Action::Page(next) => {
                self.zone_start = if next {
                    (self.zone_start.saturating_add(5)).min(
                        count
                            .saturating_sub(1)
                            .checked_div(5)
                            .unwrap_or(0)
                            .saturating_mul(5),
                    )
                } else {
                    self.zone_start.saturating_sub(5)
                };
                self.selected = 0;
            }
            Action::Activate | Action::SelectAndActivate(_) => {}
        }
        None
    }
    pub(super) fn visible_zones(&self) -> usize {
        self.status
            .timezones
            .len()
            .saturating_sub(self.zone_start)
            .min(5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boot_splash_is_a_keyboard_reachable_device_row() {
        let mut settings = Settings::default();
        settings.show();
        settings.page(Page::Device);
        assert!(settings.startup_splash.0);
        for index in [1, 2, super::super::HOME_TITLE_ROW, BACK] {
            assert_eq!(settings.input(Action::Move(Direction::Down)), None);
            assert_eq!(settings.selected, index);
        }
        assert_eq!(settings.input(Action::Move(Direction::Up)), None);
        assert_eq!(settings.selected, super::super::HOME_TITLE_ROW);
    }

    #[test]
    fn timeout_and_timezone_work_with_keypad_and_return_to_their_parent() {
        let mut settings = Settings::default();
        settings.show();
        settings.page(Page::Device);
        settings.status.screen_timeout = Some(600);
        assert_eq!(
            settings.input(Action::Move(Direction::Left)),
            Some(Request::Control(Control::ScreenTimeout(300)))
        );
        assert_eq!(settings.input(Action::Back), None);
        assert_eq!(settings.page, Page::Home);
        settings.page(Page::DateTime);
        settings.status.timezones = vec!["America/Vancouver".into(), "UTC".into()];
        settings.status.timezone = Some("America/Vancouver".into());
        assert_eq!(settings.input(Action::SelectAndActivate(1)), None);
        assert_eq!(settings.page, Page::Timezones);
        assert_eq!(settings.input(Action::Move(Direction::Down)), None);
        assert_eq!(
            settings.input(Action::Activate),
            Some(Request::Control(Control::Timezone(1)))
        );
        assert_eq!(settings.page, Page::DateTime);
        assert_eq!(settings.input(Action::Back), None);
        assert_eq!(settings.page, Page::Home);
        assert!(settings.open);
    }
}
