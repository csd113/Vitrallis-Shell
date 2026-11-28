//! Shared on-screen keyboard for native text editors.
use crate::layout::{Layout, Rect};

#[derive(Debug, Clone, Copy, Default)]
pub enum KeyboardPage {
    #[default]
    Lower,
    Upper,
    Symbols,
}
impl KeyboardPage {
    pub(crate) const fn characters(self) -> &'static str {
        match self {
            Self::Lower => "abcdefghijklmnopqrstuvwxyz0123456789 /._-",
            Self::Upper => "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 /._-",
            Self::Symbols => "`~!@#$%^&*()-_=+[{]}\\|;:'\",<.>/? 0123456789",
        }
    }
    pub(crate) const fn next(self) -> Self {
        match self {
            Self::Lower => Self::Upper,
            Self::Upper => Self::Symbols,
            Self::Symbols => Self::Lower,
        }
    }
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Lower => "ABC",
            Self::Upper => "#+=",
            Self::Symbols => "abc",
        }
    }
}
impl KeyboardPage {
    pub(crate) fn targets(
        self,
        layout: &Layout,
        top: i32,
        row: i32,
        columns: i32,
    ) -> impl Iterator<Item = (char, String, Rect)> {
        let scale = layout.text_scale;
        let margin = 8_i32.saturating_mul(scale);
        let key_width = i32::from(layout.width)
            .saturating_sub(margin.saturating_mul(2))
            .checked_div(columns)
            .unwrap_or(0_i32);
        self.characters()
            .chars()
            .enumerate()
            .map(move |(index, key)| {
                let i = i32::try_from(index).unwrap_or(0_i32);
                let gap = 2_i32.saturating_mul(scale);
                let width = key_width.saturating_sub(gap);
                let label = if key == ' ' {
                    crate::renderer::space_legend(width, scale).to_owned()
                } else {
                    key.to_string()
                };
                (
                    key,
                    label,
                    Rect {
                        x: margin.saturating_add(
                            i.checked_rem(columns)
                                .unwrap_or(0_i32)
                                .saturating_mul(key_width),
                        ),
                        y: top.saturating_add(
                            i.checked_div(columns).unwrap_or(0_i32).saturating_mul(row),
                        ),
                        w: width,
                        h: row.saturating_sub(gap),
                    },
                )
            })
    }
}
