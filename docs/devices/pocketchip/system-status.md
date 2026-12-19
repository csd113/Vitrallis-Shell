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

## PocketCHIP battery observation

The optional [system service](../../../integrations/pocketchip/vitrallis-battery-observe.service)
runs `vitrallis --observe-battery` without starting SDL, a session or a shell.
It only logs decisions. It cannot issue a shutdown or display a warning. The
installer does not deploy it. The stock timers and the files used by
`pocket-home` remain in service. Running the observer temporarily adds a reader.

Every two seconds the observer checks battery presence, reads the AXP20x
kernel supplies and averages voltage with the previous result in integer mV.
It never uses the optional I²C backend. It discards invalid samples, reads
taking at least two seconds and history across gaps of four seconds or more.
It starts with a fresh reading and requires two consecutive samples before
making a decision. Its clock and warning latches restart with the observer.

| Stock check | Interval | Decision at smoothed voltage | Rearm |
| --- | --- | --- | --- |
| 15% warning | 60 s | Above 3450 and below 3500 mV, known not charging | Above 3550 mV |
| 5% warning | 30 s | Below 3375 mV, known not charging | Above 3400 mV |
| Shutdown | 30 s | Below 3300 mV regardless of charging or external power | Every check |

For a supervised comparison on Debian 13.7, first verify the four stock
timers, their service results, the mount backing `/usr/lib/pocketchip-batt`
and availability of `pocket-exit-15`, `pocket-exit-5` and `pocket-off`.
Both the staged image and the inspected Debian 13.7 unit lacked all three
commands. The device's stock voltage and charging files were on UBIFS.
Active timers alone do not establish working warnings or emergency shutdown.

Use only a verified ARM build and matching unit. With an executable `/run`,
stage the binary at `/run/vitrallis-battery-observe/vitrallis` and the unit at
`/run/systemd/system/vitrallis-battery-observe.service`. Use fresh root-owned
paths with no symlinks or group/other write access. Refuse existing files or
unit overrides. Verify the unit with `systemd-analyze verify`, reload systemd
and start only the observer. Compare `journalctl -u vitrallis-battery-observe`
with the stock readings during normal plug and unplug transitions and a shell
restart. Verify charging separately from external power. Never drain the
cell to test policy. Stop the observer, verify it is inactive, remove only
those staged files and the empty staging directory, then reload systemd.
Confirm stock timers and fresh stock readings throughout.

## Native battery protection and rollback

The optional [supervisor](../../../integrations/pocketchip/vitrallis-battery.service)
and [temporary handoff](../../../integrations/pocketchip/vitrallis-battery-handoff.service)
are **not installed or started by the installer**. Leave the stock timers
enabled. Do not attempt a handoff on the inspected image with missing helpers.

The supervisor runs the verified ARM launcher executable as a separate system
service at `/usr/libexec/vitrallis-battery --protect-battery`. Only use a
root-owned binary and unit from the same build in trusted system directories.
Unlike observation, this mode can request a real poweroff. It checks the
PocketCHIP board identity, executable location, service notification socket
and runtime directory. It uses the observation policy above, requires a
known charging state and sends readiness after two consecutive samples.
Invalid samples or a missed sampling window cause the service to exit.
Systemd watches the heartbeat and restarts the service with fresh history.
The supervisor sends the fixed poweroff request directly to systemd, without
depending on the compositor, launcher, login, or a display variable.

The supervisor atomically publishes status under `/run/vitrallis-battery`.
The native shell uses this single source while the service owns the directory.
The shell and Wayland compositor reject malformed, future or four-second-old
reports. The status file cannot request poweroff. On an awake display the
compositor draws a 12-second warning over the foreground surface without
changing input focus. To check both warning levels without changing the
battery state or taking over the panel, use the matched binaries in a private
runtime directory and run `vitrallis-wayland --headless --check-battery-overlay`.
It checks the GPU output over a fullscreen demo, the unaffected pixels and
the restored app frame. This checks rendering only.

Before any authorized transition, qualify emergency dispatch with a mock
power target, watchdog recovery, warnings on the physical panel and rollback
on a separate test system. Verify a working stock fallback, including all
three helper executables in `/usr/bin`, four enabled and active timers and a
fresh producer. Use a native-only session. Never stop the producer while
`pocket-home` or another consumer needs the stock indicator files.

The handoff requires an already running supervisor and greetd, plus a
root-created `handoff-approved` marker in the supervisor's runtime directory
after those checks. Starting the handoff stops the four timers for this boot
only. It does not disable or mask them. Stopping the handoff or losing the
supervisor requests a fresh stock reading and restarts the timers. Verify
that all four timers are active and enabled and both stock files are fresh
before stopping native protection or returning to the stock desktop.
Remove the approval marker on rollback. A reboot restores the enabled stock
timers. Do not treat static unit verification as a successful rollback test.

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
