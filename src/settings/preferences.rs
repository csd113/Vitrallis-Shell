//! Background timeout and the paged Keep apps running checklist.
use super::{Page, Settings, footer::BACK};
use crate::{input::Action, navigation::Direction, preferences::Policy};

pub const APP_ROWS: usize = 2;
pub const CHECKLIST_ROWS: usize = 4;

impl Settings {
    pub(super) fn preferences_input(&mut self, action: Action) {
        match action {
            Action::Back | Action::System | Action::Page(_) => self.page(Page::Home),
            Action::SelectAndActivate(index) if index < APP_ROWS => {
                self.selected = index;
                self.preferences_input(Action::Activate);
            }
            Action::Activate if self.selected == 1 => self.page(Page::KeepRunning),
            Action::Activate | Action::Move(Direction::Left | Direction::Right)
                if self.selected == 0 =>
            {
                let mut policy = self.policy.clone();
                let choices = [0, 60, 300, 900, 1800, 3600, 86400];
                policy.background_seconds = if action == Action::Move(Direction::Left) {
                    choices
                        .into_iter()
                        .rev()
                        .find(|v| *v < policy.background_seconds)
                        .unwrap_or(86400)
                } else {
                    choices
                        .into_iter()
                        .find(|v| *v > policy.background_seconds)
                        .unwrap_or(0)
                };
                self.save_policy(policy, Policy::save);
            }
            Action::Move(direction) => self.move_rows(direction),
            Action::SelectAndActivate(_) | Action::Activate => {}
        }
    }

    pub fn preference_rows(&self) -> [(String, String); APP_ROWS] {
        let checked = self
            .policy_apps
            .iter()
            .filter(|(id, _)| self.policy.essential.contains(id))
            .count();
        [
            (
                "Close background apps".into(),
                if self.policy.background_seconds == 0 {
                    "< never >".into()
                } else {
                    format!("< after {} >", seconds(self.policy.background_seconds))
                },
            ),
            (
                "Keep apps running >".into(),
                format!("{checked} checked - exempt from auto-close"),
            ),
        ]
    }

    pub fn set_policy_apps(&mut self, mut apps: Vec<(String, String)>) {
        let selected = if self.page == Page::KeepRunning {
            self.policy_apps
                .get(self.policy_start.saturating_add(self.selected))
                .map(|(id, _)| id.as_str())
        } else {
            None
        };
        apps.sort_by(|(id_a, name_a), (id_b, name_b)| {
            name_a.cmp(name_b).then_with(|| id_a.cmp(id_b))
        });
        if self.page == Page::KeepRunning {
            if let Some(index) = apps
                .iter()
                .position(|(id, _)| Some(id.as_str()) == selected)
            {
                self.policy_start = (index / CHECKLIST_ROWS).saturating_mul(CHECKLIST_ROWS);
                self.selected = index % CHECKLIST_ROWS;
            } else {
                self.policy_start = self.policy_start.min(last_page(apps.len()));
                if self.selected < CHECKLIST_ROWS {
                    let n = apps
                        .len()
                        .saturating_sub(self.policy_start)
                        .min(CHECKLIST_ROWS);
                    self.selected = n
                        .checked_sub(1)
                        .map_or(BACK, |last| self.selected.min(last));
                } else {
                    self.selected = BACK;
                }
            }
            self.clear_pointer();
        }
        self.policy_apps = apps;
    }

    pub const fn visible_policy_rows(&self) -> usize {
        let remaining = self.policy_apps.len().saturating_sub(self.policy_start);
        if remaining < CHECKLIST_ROWS {
            remaining
        } else {
            CHECKLIST_ROWS
        }
    }

    pub fn checklist_rows(&self) -> impl Iterator<Item = (&str, Option<&str>, bool)> {
        self.policy_apps
            .iter()
            .skip(self.policy_start)
            .take(CHECKLIST_ROWS)
            .map(|(id, name)| {
                let duplicate = self
                    .policy_apps
                    .iter()
                    .any(|(other_id, other_name)| other_id != id && other_name == name);
                (
                    name.as_str(),
                    duplicate.then_some(id.as_str()),
                    self.policy.essential.contains(id),
                )
            })
    }

    pub(super) fn checklist_input(&mut self, action: Action) {
        match action {
            Action::Back | Action::System => self.page(Page::Applications),
            Action::Page(next) => self.checklist_page(next),
            Action::Move(direction) => self.move_rows(direction),
            Action::SelectAndActivate(index) if index < self.visible_policy_rows() => {
                self.selected = index;
                self.checklist_input(Action::Activate);
            }
            Action::Activate if self.selected < self.visible_policy_rows() => {
                self.toggle_policy(Policy::save);
            }
            Action::Activate | Action::SelectAndActivate(_) => (),
        }
    }

    pub(super) fn checklist_page(&mut self, next: bool) {
        let start = if next {
            self.policy_start
                .saturating_add(CHECKLIST_ROWS)
                .min(last_page(self.policy_apps.len()))
        } else {
            self.policy_start.saturating_sub(CHECKLIST_ROWS)
        };
        if start != self.policy_start {
            self.policy_start = start;
            self.selected = 0;
            self.clear_pointer();
        }
    }

    fn toggle_policy(&mut self, save: impl FnOnce(&Policy) -> Result<(), String>) {
        let Some((id, _)) = self
            .policy_apps
            .get(self.policy_start.saturating_add(self.selected))
        else {
            return;
        };
        let mut policy = self.policy.clone();
        if !policy.essential.remove(id) {
            let _checked = policy.essential.insert(id.clone());
        }
        self.save_policy(policy, save);
    }

    fn save_policy(&mut self, policy: Policy, save: impl FnOnce(&Policy) -> Result<(), String>) {
        match save(&policy) {
            Ok(()) => {
                self.policy = policy;
                self.message.clear();
            }
            Err(error) => self.message = format!("Could not save: {error}"),
        }
    }
}

const fn last_page(count: usize) -> usize {
    (count.saturating_sub(1) / CHECKLIST_ROWS).saturating_mul(CHECKLIST_ROWS)
}

fn seconds(value: u32) -> String {
    match value {
        0 => "never".into(),
        _ if value.is_multiple_of(3600) => format!("{} hour", value / 3600),
        _ if value.is_multiple_of(60) => format!("{} min", value / 60),
        _ => format!("{value} sec"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checklist_pages_preserve_multiple_stable_ids_and_failed_writes() {
        let mut settings = Settings::default();
        settings.show();
        settings.page(Page::Applications);
        settings.set_policy_apps(
            (0_i32..5_i32)
                .map(|i| (format!("app-{i}"), "Same name".into()))
                .collect(),
        );
        assert_eq!(settings.input(Action::Move(Direction::Down)), None);
        assert_eq!(settings.input(Action::Activate), None);
        assert_eq!(settings.page, Page::KeepRunning);
        settings.toggle_policy(|_| Ok(()));
        assert_eq!(settings.input(Action::Move(Direction::Down)), None);
        settings.toggle_policy(|_| Ok(()));
        assert_eq!(settings.policy.background_seconds, 0);
        assert_eq!(settings.input(Action::Page(true)), None);
        assert_eq!(settings.policy_start, CHECKLIST_ROWS);
        assert_eq!(settings.visible_policy_rows(), 1);
        settings.toggle_policy(|_| Err("read-only".into()));
        assert!(settings.message.contains("read-only"));
        assert_eq!(
            settings
                .policy
                .essential
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["app-0", "app-1"]
        );
        settings.toggle_policy(|_| Ok(()));
        assert_eq!(settings.input(Action::Page(false)), None);
        assert_eq!(
            settings
                .checklist_rows()
                .map(|(_, _, checked)| checked)
                .collect::<Vec<_>>(),
            [true, true, false, false]
        );
        assert_eq!(settings.input(Action::Back), None);
        assert_eq!(settings.page, Page::Applications);
        assert_eq!(settings.selected, 1);
        assert_eq!(settings.policy.essential.len(), 3);
    }

    #[test]
    fn background_lifetime_labels_are_human_readable() {
        assert_eq!(seconds(0), "never");
        assert_eq!(seconds(60), "1 min");
        assert_eq!(seconds(900), "15 min");
        assert_eq!(seconds(3600), "1 hour");
        assert_eq!(seconds(45), "45 sec");
    }
}
