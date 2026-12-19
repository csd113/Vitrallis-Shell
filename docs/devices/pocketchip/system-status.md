# PocketCHIP system integration

The device backend supplies status and controls through `platform::System`;
window/session policy remains in `Platform`. Generic desktop mode supplies local
time and unavailable hardware values. Read [settings](settings.md) for controls
and [historical qualification](history/device-validation.md) for observations
on the inspected Debian 13 image.

## Mechanisms

| Capability | Current adapter and limits |
| --- | --- |
| Battery and external power | Prefer the kernel `axp20x-battery`, `axp20x-usb` and `axp20x-ac` power-supply sysfs interfaces. The worker can use an unambiguous kernel battery and typed AC or USB supplies if names differ. A kernel power supply prevents forced I²C fallback. The AXP209 driver's signed `current_now` can establish direction if the driver's status is missing or unknown. Plugged in and charging are separate. |
| Optional battery backend | Without that kernel driver, an already installed `i2cget` can read the AXP209 gauge/status registers. This is a supported OS integration option, not an older Vitrallis implementation. It installs no package or permissions. |
| Brightness | Bounded backlight sysfs I/O. Requires the inspected native range of ten lit levels; unsupported ranges disable the control. No missing node is created. |
| Audio | ALSA simple mixer on the default card, Power Amplifier index 0. Volume writes preserve the playback switch and reload the mixer for readback. Missing, malformed or inconsistent channels are unavailable. |
| Wi-Fi and IP | NetworkManager `WirelessEnabled` and `wlan0` device state over the system bus. State includes off, disconnected, connecting, connected and unavailable. Header address prefers Wi-Fi IPv4 with USB IPv4 as fallback. Wireless settings control the software radio on/off with verified readback. Connection management opens the configured OS utility. |
| Clock and time zone | Existing local clock and device zone database; selected zone changes use normal OS authorization. The status clock respects the PocketHome time format. |
| Reboot and power-off | Fixed `systemctl` actions, explicit Cancel-default confirmation and normal OS permissions. No privilege rules are installed. |
| Bluetooth | BlueZ `Adapter1.Powered` on the first numbered controller, with verified readback. Missing services/controllers are unavailable. Pairing and connection management are not supplied. |

The optional register interpretation follows the
[AXP209 datasheet](https://aw-som.com/docs/public/products/AXP209_Datasheet_v1.0en.pdf):
the gauge's suspended/uninitialized states are unavailable, and external power
and battery charging are interpreted separately. Vitrallis does not mutate PMIC
configuration. Forced I²C access requires appropriate bus ownership and permissions
on the image; use the kernel interface when it is bound.

## Responsiveness and unavailable data

A worker uses bounded queues, one outstanding control and cached snapshots.
The control worker handles radio and mixer events in the same order as writes.
It drains signals on one system bus connection and checks ALSA event descriptors
every 200 ms while idle. Property, adapter and service ownership changes trigger
fresh reads. Reads have a 500 ms reply deadline and writes have two seconds. Missing resources, a disconnected
bus and mixers without event descriptors are retried every five seconds.

The status worker refreshes the remaining fields ten seconds after its previous
refresh finishes. Device events cannot reset that snapshot's age or overwrite
unrelated controls. Missing values become unavailable. The UI clears stale
hardware after 30 seconds without a full update.

Noninteractive helpers use explicit argv, C locale, fixed executable directories,
bounded output and a two-second timeout. Timed-out children are reaped. Sysfs reads
are bounded, missing paths are never created, and permissions are not escalated.
An OS/filesystem stall can outlive a userspace timeout; stale data then becomes
unavailable. These design bounds are not frame-time or battery-life measurements.

Tests cover percent/range limits, malformed and missing output, failed commands,
timeouts, kernel ownership of battery access, invalid gauge/status fields,
readback, stale snapshots, queue behavior and safe power confirmation. Power tests
use mocks. Historical hardware observations do not establish full battery/radio
transitions, audible range, endurance, other images, or current-bundle certification.
