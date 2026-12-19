//! ALSA simple mixer. Never alter the playback switch when changing gain.
use super::{Percent, Status};
use alsa::{
    mixer::{Mixer, Selem, SelemChannelId, SelemId},
    poll::{self, Descriptors},
};

#[derive(Default)]
pub(super) struct Audio {
    mixer: Option<Mixer>,
    descriptors: Vec<poll::pollfd>,
}

#[derive(PartialEq, Eq)]
struct Level {
    raw: i64,
    muted: Option<bool>,
    minimum: i64,
    span: u32,
}

// Round to nearest, ties to even, like the raw ALSA percentage control.
fn scale(value: u32, numerator: u32, denominator: u32) -> Option<u32> {
    let product = u64::from(value).checked_mul(u64::from(numerator))?;
    let divisor = u64::from(denominator);
    let whole = product.checked_div(divisor)?;
    let remainder = product.checked_rem(divisor)?.checked_mul(2)?;
    let increment = remainder > divisor || (remainder == divisor && whole % 2 == 1);
    u32::try_from(whole.checked_add(u64::from(increment))?).ok()
}

impl Level {
    fn read(element: &Selem<'_>) -> Option<Self> {
        if !element.has_playback_volume() {
            return None;
        }
        let (minimum, maximum) = element.get_playback_volume_range();
        let span = u32::try_from(maximum.checked_sub(minimum)?)
            .ok()
            .filter(|n| *n > 0)?;
        let mut level = None;
        for &channel in SelemChannelId::all() {
            if matches!(channel, SelemChannelId::Unknown | SelemChannelId::Last)
                || !element.has_playback_channel(channel)
            {
                continue;
            }
            let raw = element.get_playback_volume(channel).ok()?;
            let muted = if element.has_playback_switch() {
                match element.get_playback_switch(channel).ok()? {
                    0_i32 => Some(true),
                    1_i32 => Some(false),
                    _ => return None,
                }
            } else {
                None
            };
            let current = Self {
                raw,
                muted,
                minimum,
                span,
            };
            if !(minimum..=maximum).contains(&raw)
                || level.as_ref().is_some_and(|old| old != &current)
            {
                return None;
            }
            level = Some(current);
        }
        level
    }

    fn percent(&self) -> Option<Percent> {
        let offset = u32::try_from(self.raw.checked_sub(self.minimum)?).ok()?;
        Percent::new(u8::try_from(scale(offset, 100, self.span)?).ok()?).ok()
    }

    fn target(&self, percent: Percent) -> Option<i64> {
        let offset = scale(u32::from(percent.value()), self.span, 100)?;
        self.minimum
            .checked_add(i64::from(offset.max(u32::from(percent.value() > 0))))
    }
}

fn amplifier(mixer: &Mixer) -> Option<Selem<'_>> {
    mixer.find_selem(&SelemId::new("Power Amplifier", 0))
}

impl Audio {
    fn reopen(&mut self) {
        self.mixer = Mixer::new("default", true).ok();
        self.descriptors = self
            .mixer
            .as_ref()
            .and_then(|mixer| mixer.get().ok())
            .unwrap_or_default();
    }

    fn read(&self, status: &mut Status) -> Option<Level> {
        let level = self
            .mixer
            .as_ref()
            .and_then(amplifier)
            .and_then(|element| Level::read(&element));
        status.volume = level.as_ref().and_then(Level::percent);
        status.muted = level.as_ref().and_then(|value| value.muted);
        level
    }

    pub fn poll(&mut self, retry: bool, status: &mut Status) {
        if retry && (self.descriptors.is_empty() || status.volume.is_none()) {
            self.reopen();
        } else {
            if self.descriptors.is_empty() || matches!(poll::poll(&mut self.descriptors, 0), Ok(0))
            {
                return;
            }
            if self
                .descriptors
                .iter()
                .any(|fd| fd.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0)
                || self
                    .mixer
                    .as_ref()
                    .is_none_or(|mixer| mixer.handle_events().is_err())
            {
                *self = Self::default();
            }
        }
        let _actual = self.read(status);
    }

    pub fn set(&mut self, value: Percent, status: &mut Status) -> Result<(), String> {
        // Simple elements cache values. Reload before validating and after writing,
        // even on a partial failure, so cached requested values cannot confirm a write.
        self.reopen();
        let target = self
            .read(status)
            .and_then(|level| level.target(value))
            .ok_or("Power Amplifier unavailable")?;
        let result = self
            .mixer
            .as_ref()
            .and_then(amplifier)
            .ok_or("Power Amplifier unavailable")?
            .set_playback_volume_all(target);
        self.reopen();
        let actual = self.read(status);
        result.map_err(|error| format!("Volume change failed: {error}"))?;
        if actual.is_some_and(|level| level.raw == target) {
            Ok(())
        } else {
            Err("Volume change not confirmed".into())
        }
    }
}
