//! Subscribe before discovery. Signals only invalidate state, never authorize writes.
use super::{Radio, Radios, Reading, wifi};
use dbus::{
    Error, Message, MessageType, Path,
    blocking::{
        BlockingSender, Proxy,
        stdintf::org_freedesktop_dbus::{ObjectManager, Properties},
    },
    channel::Channel,
};
use std::time::Duration;

const NM: &str = "org.freedesktop.NetworkManager";
const MANAGER: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const BLUEZ: &str = "org.bluez";
const ADAPTER: &str = "org.bluez.Adapter1";
const DAEMON: &str = "org.freedesktop.DBus";
const TIMEOUT: Duration = Duration::from_millis(500);
// Power transitions can take longer than property reads on the PocketCHIP.
const WRITE_TIMEOUT: Duration = Duration::from_secs(2);

pub(in crate::platform::linux_handheld) struct Bus(Channel);

impl BlockingSender for Bus {
    fn send_with_reply_and_block(
        &self,
        mut msg: Message,
        timeout: Duration,
    ) -> Result<Message, Error> {
        // Observing a missing service must not start it.
        msg.set_auto_start(false);
        self.0.send_with_reply_and_block(msg, timeout)
    }
}

impl Bus {
    pub fn connect() -> Result<Self, Error> {
        // Use the device system socket and bound Hello as well as subsequent calls.
        let bus = Self(Channel::open_private(
            "unix:path=/run/dbus/system_bus_socket",
        )?);
        let daemon = Proxy::new(DAEMON, "/org/freedesktop/DBus", TIMEOUT, &bus);
        let (_,): (String,) = daemon.method_call(DAEMON, "Hello", ())?;
        for rule in [
            "sender='org.freedesktop.DBus',member='NameOwnerChanged',arg0='org.freedesktop.NetworkManager'",
            "sender='org.freedesktop.DBus',member='NameOwnerChanged',arg0='org.bluez'",
            "sender='org.freedesktop.NetworkManager',interface='org.freedesktop.NetworkManager'",
            "sender='org.freedesktop.NetworkManager',member='PropertiesChanged',arg0='org.freedesktop.NetworkManager'",
            "sender='org.freedesktop.NetworkManager',member='PropertiesChanged',arg0='org.freedesktop.NetworkManager.Device'",
            "sender='org.bluez',interface='org.freedesktop.DBus.ObjectManager'",
            "sender='org.bluez',member='PropertiesChanged',arg0='org.bluez.Adapter1'",
        ] {
            let (): () =
                daemon.method_call(DAEMON, "AddMatch", (format!("type='signal',{rule}"),))?;
        }
        Ok(bus)
    }

    /// Coalesce bursts and bound work even during continuous signal traffic.
    pub fn changes(&self) -> Option<(bool, bool)> {
        self.0.read_write(Some(Duration::ZERO)).ok()?;
        let mut network = false;
        let mut bluetooth = false;
        for message in std::iter::from_fn(|| self.0.pop_message()).take(64) {
            if message.msg_type() != MessageType::Signal {
                continue;
            }
            match message.member().as_deref().map(AsRef::as_ref) {
                Some("NameOwnerChanged" | "PropertiesChanged") => match message.get1::<&str>() {
                    Some(NM | DEVICE) => network = true,
                    Some(BLUEZ | ADAPTER) => bluetooth = true,
                    _ => (),
                },
                Some("DeviceAdded" | "DeviceRemoved" | "StateChanged") => network = true,
                Some("InterfacesAdded" | "InterfacesRemoved") => bluetooth = true,
                _ => (),
            }
        }
        self.0.is_connected().then_some((network, bluetooth))
    }

    fn network(&self) -> Result<Reading, Error> {
        let manager = Proxy::new(NM, MANAGER, TIMEOUT, self);
        let (device,): (Path<'static>,) =
            manager.method_call(NM, "GetDeviceByIpIface", ("wlan0",))?;
        let path = device.to_string();
        let interface = Proxy::new(NM, device, TIMEOUT, self);
        let state: u32 = interface.get(DEVICE, "State")?;
        let enabled: bool = manager.get(NM, "WirelessEnabled")?;
        Ok(Reading {
            path,
            enabled,
            connection: wifi(enabled, state),
        })
    }

    fn bluetooth(&self) -> Result<Reading, Error> {
        let objects = Proxy::new(BLUEZ, "/", TIMEOUT, self).get_managed_objects()?;
        let adapter = objects
            .into_iter()
            .filter(|(_, interfaces)| interfaces.contains_key(ADAPTER))
            .filter_map(|(path, _)| {
                let index = path.strip_prefix("/org/bluez/hci")?.parse::<u32>().ok()?;
                Some((index, path))
            })
            .min_by_key(|(index, _)| *index)
            .map(|(_, path)| path)
            .ok_or_else(|| Error::new_failed("Bluetooth controller unavailable"))?;
        let enabled = Proxy::new(BLUEZ, adapter.clone(), TIMEOUT, self).get(ADAPTER, "Powered")?;
        Ok(Reading {
            path: adapter.to_string(),
            enabled,
            connection: None,
        })
    }
}

impl Radios for Bus {
    fn read(&self, radio: Radio) -> Result<Reading, String> {
        match radio {
            Radio::Wifi => self.network(),
            Radio::Bluetooth => self.bluetooth(),
        }
        .map_err(|error| format!("{} adapter unavailable: {error}", radio.label()))
    }

    fn set(&self, radio: Radio, path: &str, enabled: bool) -> Result<(), String> {
        match radio {
            Radio::Wifi => {
                Proxy::new(NM, MANAGER, WRITE_TIMEOUT, self).set(NM, "WirelessEnabled", enabled)
            }
            Radio::Bluetooth => Proxy::new(BLUEZ, Path::new(path)?, WRITE_TIMEOUT, self)
                .set(ADAPTER, "Powered", enabled),
        }
        .map_err(|error| error.to_string())
    }
}
