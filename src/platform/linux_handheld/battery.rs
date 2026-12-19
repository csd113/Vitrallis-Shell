//! Read-only `PocketCHIP` policy observer. Never dispatch power or UI actions here.
use super::{Hardware, Native, Percent, external_power, kernel_cell, supply_read};
use std::{thread, time::Duration};

const PERIOD: Duration = Duration::from_secs(2);
const CELL: &str = "axp20x-battery";

#[derive(Clone, Copy, Debug)]
pub(super) struct Sample {
    pub(super) mv: u32,
    capacity: Option<Percent>,
    pub(super) charging: Option<bool>,
    external: Option<bool>,
}

pub(super) fn sample(io: &impl Hardware) -> Option<Sample> {
    let (capacity, charging) = kernel_cell(io, CELL)?;
    let external = external_power(io, &["axp20x-ac".into(), "axp20x-usb".into()]);
    let uv = supply_read(io, CELL, "voltage_now")?
        .trim()
        .parse::<u32>()
        .ok()?;
    // Reject zero, wrong units and values above the AXP209's 12-bit ADC range.
    if !(1_000_000..=4_504_500).contains(&uv) || supply_read(io, CELL, "present")?.trim() != "1" {
        return None;
    }
    Some(Sample {
        mv: uv / 1000,
        capacity,
        charging,
        external,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Decision {
    None,
    Warn15,
    Warn05,
    Poweroff,
    Warn05AndPoweroff,
}

#[derive(Default)]
pub(super) struct Policy {
    previous: Option<(Duration, u32)>,
    warned15: bool,
    warned05: bool,
}

impl Policy {
    // Elapsed time since observer start, including suspend. Never replay missed
    // checks. After a gap, two consecutive good readings are needed again.
    pub(super) fn update(&mut self, now: Duration, reading: Option<Sample>) -> Decision {
        let previous = self.previous.take();
        let Some(current) = reading else {
            return Decision::None;
        };
        self.previous = Some((now, current.mv));
        let Some((last, old_mv)) = previous else {
            return Decision::None;
        };
        if now
            .checked_sub(last)
            .is_none_or(|gap| gap >= PERIOD.saturating_mul(2))
        {
            return Decision::None;
        }
        // Stock bc uses scale zero for division. Rounding down the fresh
        // fractional millivolts before averaging gives the same result.
        let mv = old_mv.midpoint(current.mv);
        self.previous = Some((now, mv));
        if now.as_secs() / 30 == last.as_secs() / 30 {
            return Decision::None;
        }
        if mv > 3400 {
            self.warned05 = false;
        }
        let minute = now.as_secs() / 60 != last.as_secs() / 60;
        if minute && mv > 3550 {
            self.warned15 = false;
        }
        // pocketchip-off00 checks voltage independently of CHARG_IND.
        let poweroff = mv < 3300;
        if current.charging == Some(false) && mv < 3375 && !self.warned05 {
            self.warned05 = true;
            return if poweroff {
                Decision::Warn05AndPoweroff
            } else {
                Decision::Warn05
            };
        }
        if poweroff {
            return Decision::Poweroff;
        }
        if current.charging == Some(false) && minute && (3451..3500).contains(&mv) && !self.warned15
        {
            self.warned15 = true;
            return Decision::Warn15;
        }
        Decision::None
    }
}

// /proc/uptime includes suspend and does not jump with wall-clock corrections.
fn uptime() -> Result<Duration, String> {
    Native
        .read("/proc/uptime")?
        .split_whitespace()
        .next()
        .and_then(|value| value.parse().ok())
        .and_then(|seconds| Duration::try_from_secs_f64(seconds).ok())
        .ok_or_else(|| "Invalid kernel uptime".to_owned())
}

pub fn observe() -> Result<(), String> {
    if !Native.kernel_battery() {
        return Err("PocketCHIP kernel battery unavailable".into());
    }
    let start = uptime()?;
    let mut policy = Policy::default();
    let mut reported = None;
    loop {
        let before = uptime()?;
        let mut reading = sample(&Native);
        let after = uptime()?;
        let elapsed = after.checked_sub(before).ok_or("Kernel uptime regressed")?;
        let now = after.checked_sub(start).ok_or("Kernel uptime regressed")?;
        if elapsed >= PERIOD {
            reading = None;
        }
        let decision = policy.update(now, reading);
        let state = (
            now.as_secs() / 30,
            reading.map(|s| (s.charging, s.external)),
        );
        if reported != Some(state) || decision != Decision::None {
            reported = Some(state);
            if let (Some(s), Some((_, average))) = (reading, policy.previous) {
                eprintln!(
                    "event=battery_observation mv={} average_mv={average} capacity={:?} charging={:?} external={:?} would={decision:?}",
                    s.mv,
                    s.capacity.map(Percent::value),
                    s.charging,
                    s.external
                );
            } else {
                eprintln!("event=battery_observation unavailable");
            }
        }
        thread::sleep(PERIOD.saturating_sub(elapsed));
    }
}
