//! Live fields belong to one worker. The periodic system snapshot never supplies them.
use super::{
    Native, ip,
    mixer::Audio,
    radio::{self, Bus, Radios},
};
use crate::platform::system::{Monitor, Percent, Radio, Status};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Devices {
    bus: Option<Bus>,
    audio: Audio,
    last_probe: Option<Instant>,
    status: Status,
}

impl Devices {
    fn radios(&mut self, retry: bool) {
        let (network, bluetooth) = if let Some(bus) = &self.bus {
            let Some(changes) = bus.changes() else {
                self.bus = None;
                self.status.wifi = None;
                self.status.wifi_enabled = None;
                self.status.bluetooth = None;
                return;
            };
            changes
        } else if retry {
            self.bus = Bus::connect().ok();
            (true, true)
        } else {
            return;
        };
        if let Some(bus) = &self.bus {
            for (radio, changed, missing) in [
                (Radio::Wifi, network, self.status.wifi_enabled.is_none()),
                (Radio::Bluetooth, bluetooth, self.status.bluetooth.is_none()),
            ] {
                if changed || (retry && missing) {
                    let actual = bus.read(radio).ok();
                    radio::update(&mut self.status, radio, actual.as_ref());
                }
            }
        }
    }
}

impl Monitor for Devices {
    fn poll(&mut self) -> Option<Status> {
        let retry = self
            .last_probe
            .is_none_or(|last| last.elapsed() >= Duration::from_secs(5));
        let previous = (self.status.wifi, self.status.wifi_enabled);
        let bluetooth = self.status.bluetooth;
        let audio = (self.status.volume, self.status.muted);
        self.audio.poll(retry, &mut self.status);
        self.radios(retry);
        if retry {
            self.last_probe = Some(Instant::now());
        }
        let network = (self.status.wifi, self.status.wifi_enabled);
        if previous == network
            && bluetooth == self.status.bluetooth
            && audio == (self.status.volume, self.status.muted)
        {
            return None;
        }
        let mut sample = Status::default();
        sample.copy_devices(&self.status);
        if previous != network {
            sample.ip = ip(&Native);
        }
        Some(sample)
    }

    fn radio(&mut self, radio: Radio, enabled: bool, status: &mut Status) -> Result<(), String> {
        let result = self
            .bus
            .as_ref()
            .ok_or_else(|| "System bus unavailable".to_owned())
            .and_then(|bus| radio::apply(bus, radio, enabled, &mut self.status));
        if radio == Radio::Wifi {
            status.ip = ip(&Native);
        }
        status.copy_devices(&self.status);
        result
    }

    fn volume(&mut self, value: Percent, status: &mut Status) -> Result<(), String> {
        let result = self.audio.set(value, &mut self.status);
        status.copy_devices(&self.status);
        result
    }
}
