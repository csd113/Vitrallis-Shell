# PocketCHIP installation and recovery

The PocketCHIP build starts the native Wayland compositor directly from the
stock greetd login on VT7. The shell and apps use the built-in 480×272 panel.
There is no Xorg, Awesome, Picom or XWayland in the session. Fresh installs
leave desktop files and the original PocketHome configuration untouched.

## Upgrading from 1.0.6

Follow the [Software Updates steps](../../README.md#install-pocketchip-wayland-110).
Relaunch opens the X11 assistant. You can close it until you're ready.
Setup verifies the Wayland download before requesting administrator approval.
Ctrl+C cancels at the password prompt. Close Terminal to retry in Settings.
Keep power connected during installation. Debian libraries already added
and platform provisioning can remain after a later failure.

Setup verifies the managed installation, restores the original PocketHome
command inside Awesome and removes the matching Vitrallis desktop shortcut.
It keeps other configuration, files, app saves and App Center data.

- **If setup fails during activation**, a completed rollback restores the
  active X11 build, helpers and Awesome startup. If a file was edited, review the
  named file and any copies in `~/.local/share/vitrallis-backups/`. After an
  interruption, rerun the pinned installer before rebooting. Keep recovery
  markers intact.
- **After success**, repair Wayland with the same installer or use the
  [offline uninstaller](../../README.md#uninstall) to return to PocketHome.
  **Restore** only switches between compatible six-executable Wayland builds.
  It cannot restore the X11 login or 1.0.6 helpers.
- **For later compatible updates**, use **Software Updates**. Start a new
  login to use the updated compositor. If the update screen asks for an
  installer, open the indicated release and follow its PocketCHIP instructions.

## Prerequisites and release selection

Use the normal auto-login account on Debian 12 or 13 ARMv7 hard-float with
the stock enabled greetd service, systemd-logind, CHIP flash-kernel layout,
PocketCHIP XKB symbols and sudo access. Keep 128 MiB free on each of the
system, home and temporary filesystems plus room for missing Debian packages.

**Development branch:** the public commands below track main and published
releases. They will install this session only after both the bootstrap and a
complete matching Wayland release are available.

Paste the **single command** below into Terminal on the PocketCHIP, or an SSH terminal
logged in as that same user. It checks the device and existing session, installs
missing prerequisites, downloads and verifies one complete release, and installs
it as your normal user, enabling automatic startup at subsequent logins. It may
request your sudo password. Exit any running
Vitrallis session first; your open applications are never forcibly closed.

The entry command needs `curl` and working HTTPS certificates. It downloads to
a private temporary directory, executes only after a successful HTTPS download,
and cleans up on exit. Unsupported devices stop before APT or platform setup.

<!-- pocketchip-install-command -->
```sh
(set -eu; PATH=/usr/sbin:/usr/bin:/sbin:/bin; export PATH; umask 077; vitrallis_setup=$(mktemp -d /tmp/vitrallis-entry.XXXXXXXX); trap 'rm -rf "$vitrallis_setup"' 0; trap 'exit 130' 1 2 15; curl -q -fSL --proto '=https' --proto-redir '=https' --max-redirs 5 --connect-timeout 10 --max-time 30 --max-filesize 262144 https://raw.githubusercontent.com/csd113/Vitrallis-Shell/main/integrations/pocketchip/bootstrap.sh -o "$vitrallis_setup/bootstrap.sh"; sh "$vitrallis_setup/bootstrap.sh")
```

For inspection or use after preparing transport tools, the downloaded script is
shown verbatim below. This block performs the same installation:

<!-- pocketchip-bootstrap -->
```sh
(
set -eu
PATH=/usr/sbin:/usr/bin:/sbin:/bin
export PATH
LC_ALL=C
export LC_ALL
umask 077
fail() { printf '%s\n' "Vitrallis setup: $*" >&2; exit 1; }
[ "$(id -u)" -ne 0 ] || fail 'Run as your normal desktop user, without sudo.'
[ "$(id -u)" -ge 1000 ] || fail 'Run as your normal desktop user, not a system account.'
[ "$(uname -s)" = Linux ] || fail 'Requires a PocketCHIP running Debian 12 or 13.'
for vitrallis_tool in dpkg dpkg-query getconf getent cut stat sed tr grep awk systemctl df sudo mktemp; do
    command -v "$vitrallis_tool" >/dev/null || fail "Missing system prerequisite: $vitrallis_tool."
done
case "$(uname -m)" in armv7l|armv8l) ;; *) fail 'Requires 32-bit ARMv7 Linux.' ;; esac
[ "$(dpkg --print-architecture)" = armhf ] || fail 'Requires Debian armhf.'
vitrallis_libc=$(getconf GNU_LIBC_VERSION)
case "$vitrallis_libc" in 'glibc '*) ;; *) fail 'Requires glibc.' ;; esac
dpkg --compare-versions "${vitrallis_libc#glibc }" ge 2.36 || fail 'Requires glibc 2.36 or newer.'
# Parse data; never source an OS/configuration file as shell code.
[ "$(sed -n 's/^ID=\([^" ]*\)$/\1/p;s/^ID="\([^" ]*\)"$/\1/p' /etc/os-release)" = debian ] || fail 'Requires Debian.'
vitrallis_debian=$(sed -n 's/^VERSION_ID=\([0-9]*\)$/\1/p;s/^VERSION_ID="\([0-9]*\)"$/\1/p' /etc/os-release)
case "$vitrallis_debian" in ''|*[!0-9]*) fail 'Cannot identify the Debian release.' ;; esac
case "$vitrallis_debian" in 12|13) ;; *) fail 'Requires Debian 12 or 13; original Jessie and unvalidated releases are unsupported.' ;; esac
tr '\000' '\n' < /sys/firmware/devicetree/base/compatible | grep -qx 'nextthing,pocketchip' || fail 'Requires a PocketCHIP.'
command -v sudo >/dev/null || fail 'sudo must be configured for your desktop account first.'
systemctl is-enabled --quiet greetd.service || fail 'Requires the stock enabled greetd login service.'
[ -r /etc/greetd/config.toml ] && [ -x /usr/sbin/agreety ] || fail 'Missing stock PocketCHIP greetd configuration or text greeter.'
[ -r /boot/boot.scr ] || fail 'Requires the supported CHIP flash-kernel boot layout.'
vitrallis_uid=$(id -u)
vitrallis_home=$(getent passwd "$vitrallis_uid" | cut -d: -f6)
[ -n "$vitrallis_home" ] && [ "$HOME" = "$vitrallis_home" ] || fail 'HOME must be your normal desktop account home directory.'
for vitrallis_path in "$HOME"; do
    [ ! -L "$vitrallis_path" ] && [ "$(stat -c '%u' "$vitrallis_path")" = "$vitrallis_uid" ] || fail "Unsafe desktop configuration: $vitrallis_path."
    vitrallis_mode=$(stat -c '%a' "$vitrallis_path")
    case "$vitrallis_mode" in [0-7][0-7][0-7]) ;; *) fail "Unsafe desktop permissions: $vitrallis_path." ;; esac
    case "$vitrallis_mode" in ?[2367]?|??[2367]) fail "Writable by other users: $vitrallis_path." ;; esac
done
for vitrallis_path in / "$HOME" /tmp; do
    df -Pk "$vitrallis_path" | awk 'END {exit !($4 >= 131072)}' || fail "Keep at least 128 MiB free on $vitrallis_path."
done
vitrallis_tmp=$(mktemp -d /tmp/vitrallis-setup.XXXXXXXX)
trap 'rm -rf "$vitrallis_tmp"' 0
trap 'exit 130' 1 2 15
vitrallis_packages='curl ca-certificates python3 libsdl2-2.0-0 libdbus-1-3 bluez libseat1 libinput10 libudev1 libegl1 libegl-mesa0 libgbm1 libdrm2 libgles2 libgl1-mesa-dri libwayland-client0 libwayland-egl1 libwayland-cursor0 libxkbcommon0 xkb-data device-tree-compiler python3-venv python3-packaging bubblewrap'
vitrallis_missing=''
for vitrallis_package in $vitrallis_packages; do
    if [ "$(dpkg-query -W -f='${Status}' "$vitrallis_package" 2>/dev/null || :)" != 'install ok installed' ]; then
        vitrallis_missing="$vitrallis_missing $vitrallis_package"
    fi
done
if [ -n "$vitrallis_missing" ]; then
    printf 'Missing prerequisites:%s\n' "$vitrallis_missing"
    printf '%s\n' 'Installing these Debian packages and their required dependencies. Your sudo password may be requested.'
    sudo -v || fail 'Administrator access is required to install missing prerequisites.'
    # The privileged commands use a clean environment and fixed executable paths.
    sudo -- /usr/bin/env -i PATH="$PATH" LC_ALL=C /usr/bin/apt-get -o DPkg::Lock::Timeout=30 -o APT::Update::Error-Mode=any update || fail 'Could not refresh Debian packages. Check your network/repositories, then rerun this block.'
    # Intentional word splitting: every requested name comes from the fixed list above.
    sudo -- /usr/bin/env -i PATH="$PATH" LC_ALL=C /usr/bin/apt-get --simulate --no-install-recommends --no-remove --no-upgrade install $vitrallis_missing > "$vitrallis_tmp/plan" || fail 'Package planning failed. Resolve the APT error and rerun this block.'
    cat "$vitrallis_tmp/plan"
    # Refuse upgrades, removals, reinstalls and unrelated pending configuration.
    awk '
        /^Inst / {
            if ($3 !~ /^\(/ || $2 !~ /^[a-z0-9][a-z0-9+.:_-]*$/) exit 1
            version = substr($3, 2)
            if (version !~ /^[a-zA-Z0-9.+:~_-]+$/) exit 1
            planned[$2] = 1
            print $2 "=" version
        }
        /^Remv / {exit 1}
        /^Conf / {if (!planned[$2]) exit 1}
    ' "$vitrallis_tmp/plan" > "$vitrallis_tmp/packages" || fail 'APT proposed upgrades, removals or unrelated repairs. Review your package state before retrying.'
    [ -s "$vitrallis_tmp/packages" ] || fail 'APT did not produce a usable installation plan.'
    vitrallis_plan=$(tr '\n' ' ' < "$vitrallis_tmp/packages")
    # Recheck actual archives under APT's lock, closing the simulation/install gap.
    # Only validated package/version tokens are embedded; no user-writable hook file.
    vitrallis_guard='audit=$(/usr/bin/dpkg --audit) || exit 1
    [ -z "$audit" ] || { echo "Vitrallis refused pending package repairs" >&2; exit 1; }
    while IFS= read -r archive; do
        package=$(/usr/bin/dpkg-deb -f "$archive" Package) || exit 1
        version=$(/usr/bin/dpkg-deb -f "$archive" Version) || exit 1
        architecture=$(/usr/bin/dpkg-deb -f "$archive" Architecture) || exit 1
        case "$architecture" in armhf|all) ;; *) exit 1 ;; esac
        case " '"$vitrallis_plan"' " in
            *" $package=$version "*|*" $package:$architecture=$version "*) ;;
            *) echo "Vitrallis refused an unplanned package: $package" >&2; exit 1 ;;
        esac
        status=$(/usr/bin/dpkg-query -W -f="\${Status}" "$package" 2>/dev/null) || {
            code=$?
            [ "$code" -eq 1 ] && [ -z "$status" ] || exit 1
        }
        case "$status" in ""|"unknown ok not-installed"|"deinstall ok config-files") ;;
            *) echo "Vitrallis refused to replace or repair $package" >&2; exit 1 ;;
        esac
    done'
    sudo -- /usr/bin/env -i PATH="$PATH" LC_ALL=C DEBIAN_FRONTEND=noninteractive /usr/bin/apt-get -o DPkg::Lock::Timeout=30 -o "DPkg::Pre-Install-Pkgs::=$vitrallis_guard" --no-install-recommends --no-remove --no-upgrade -y install $vitrallis_plan || fail 'Package installation failed. Some packages may already be installed; inspect the APT error before rerunning. Vitrallis has not been installed by this run.'
fi
for vitrallis_package in $vitrallis_packages; do
    [ "$(dpkg-query -W -f='${Status}' "$vitrallis_package" 2>/dev/null || :)" = 'install ok installed' ] || fail "Prerequisite verification failed: $vitrallis_package."
done
python3 -I -c '
import ctypes, sys, venv, ensurepip, packaging
if sys.version_info < (3, 11):
    sys.exit("Requires Python 3.11+")
version = (ctypes.c_ubyte * 3)()
sdl = ctypes.CDLL("libSDL2-2.0.so.0")
sdl.SDL_GetVersion.argtypes = [ctypes.POINTER(ctypes.c_ubyte)]
sdl.SDL_GetVersion.restype = None
sdl.SDL_GetVersion(version)
if tuple(version) < (2, 26, 5):
    sys.exit("Requires SDL2 2.26.5+")
' || fail 'SDL2/Python/venv/packaging verification failed.'
for vitrallis_tool in curl python3 dtc fdtoverlay bwrap; do
    command -v "$vitrallis_tool" >/dev/null || fail "Missing runtime tool after preparation: $vitrallis_tool."
done
printf '%s\n' 'Prerequisites ready. Downloading the Vitrallis installer...'
curl -q -fSL --proto '=https' --proto-redir '=https' --max-redirs 5 --connect-timeout 10 --max-time 30 --max-filesize 262144 https://raw.githubusercontent.com/csd113/Vitrallis-Shell/main/integrations/pocketchip/bootstrap.py -o "$vitrallis_tmp/bootstrap.py"
python3 -I "$vitrallis_tmp/bootstrap.py"
)
```

[`bootstrap.sh`](../../integrations/pocketchip/bootstrap.sh) installs missing
dependencies from its fixed list. It rejects upgrades, removals and unrelated
repairs, pins planned versions and checks package archives before dpkg runs.
App Center provisions app-specific Python dependencies separately.

If APT fails, the block stops before installing Vitrallis. Packages already
installed and refreshed APT indexes remain; package operations and the later
Vitrallis transaction are not one atomic operation. Read the error, resolve a
network/repository or package-manager problem, and rerun the same block. The
script does not delete APT locks or automatically repair/upgrade the OS.
Normal Vitrallis uninstall retains these system packages and platform settings.

After installation save your work and reboot when ready. Setup leaves the live
session alone. The next boot uses the new login command. For a local install,
use the ARM bundle and matching packaged helpers from the same release.
The source template lacks the release-specific battery checksums.

```sh
python3 /path/to/release/install-session.py /path/to/release/vitrallis-armv7-unknown-linux-gnueabihf-glibc2.36-wayland-v2.vtrbundle
```

## Bluetooth at boot

Fresh installs and the Settings upgrade from 1.0.6 include BlueZ and enable
`/etc/systemd/system/pocketchip-bluetooth-init.service` for the next boot.
The service waits for the PocketCHIP RTL8723BS UART driver and gives the
controller five seconds to register. If it is still missing, the service
pulses the dedicated Bluetooth reset line (PB4) once for 200 ms and releases
it. It leaves Wi-Fi and shared power rails alone. It skips the reset when
the controller is present or the device tree assigns reset or enable control
to the driver.

To check the result, run `journalctl -b -u pocketchip-bluetooth-init.service`
and `bluetoothctl show`. Normal uninstall retains this system service.
To disable recovery on future boots, run
`sudo systemctl disable pocketchip-bluetooth-init.service`.

## Battery protection

Setup enables a [system battery supervisor](pocketchip/system-status.md#native-battery-protection-and-rollback)
on the audited Debian 13.7 image. It reads the kernel battery, shows warnings
over fullscreen Wayland apps and can request emergency poweroff even when the
desktop is down. Customized stock jobs or existing warning or shutdown
executables require separate review. Do not remove working helpers to bypass
the check. Offline removal restores PocketHome indicators and retains the
system supervisor because this image lacks working stock shutdown commands.

## GPU platform provisioning

The installer automatically runs the [PocketCHIP GPU setup](pocketchip/gpu-utilization.md)
after validating the native bundle. It patches only missing GPU OPP data in the
selected boot DTB and kernel source DTB, preserves existing OPP configurations,
and enables a boot service that refreshes GPU status. Utilization tracing is
off on fresh installs. Reinstalling preserves existing trace enablement.
Reboot notices appear in the installer and System Settings → Software Updates
until the running tree has the OPP. Already configured systems do not need a
reboot.
Normal user uninstall retains system GPU support along with system packages.
The GPU setup guide lists the installed paths and commands to turn tracing
on or off.

The separate `media-setup.py` step installs Carousel's fixed FFmpeg installation
action at `/usr/local/libexec/vitrallis-carousel-install-media` and a validated,
account-specific rule under `/etc/sudoers.d/vitrallis-carousel-media-<user>`.
The root-owned action accepts no arguments and installs only the fixed `ffmpeg`
package request when invoked from Carousel. Setup itself does not install FFmpeg.
Normal user uninstall retains these system-owned files.

## Graphics runtime and diagnostics

The [Smithay compositor](../../integrations/pocketchip/wayland/Cargo.toml)
uses libseat with logind, libinput, DRM/KMS, GBM and EGL/GLES2 on Lima.
The supplied SDL2 must support Wayland. A missing device, unusable renderer
or failure to complete the first KMS page flip within 20 seconds of dispatch
ends the session with an error. Inspect `~/.local/share/vitrallis/session.log`
and its rotated copy. Look for `event=first_page_flip` to confirm presentation.
A client frame callback or headless run cannot prove physical presentation.

### Measuring a software reboot

Start a monotonic timer when requesting a normal software reboot. Reconnect
over USB and follow only the new session's log entries. Wait for launcher
focus, `event=first_page_flip` and `event=ready`. The first flip can show the
boot splash. With Terminal selected on the stock layout, press Enter once and
stop timing at `event=launch_request app=io.vitrallis.terminal`. Confirm the
Terminal surface gains focus. This gives an upper bound on time to accepted
input, including observation and input latency.

`event=compositor_startup` reports monotonic millisecond offsets from entry
to the compositor's main function. Subtract `render_node_ms` from `gbm_ms`
for Mesa device creation and `xkb_start_ms` from `xkb_ready_ms` for keyboard
setup. These overlap. `gbm_join_ms` marks when both are available. The EGL,
GLES, seat and output offsets precede `shell_spawned_ms`. Use process start
times from `/proc` and `systemd-analyze critical-chain greetd.service` to
distinguish earlier login work from compositor startup. The log rotates and
its lines do not independently record wall-clock times.

#### PocketCHIP measurements for [#13](https://github.com/csd113/Vitrallis-Shell/issues/13)

On the same Debian 13 PocketCHIP, two temporary ARMv7 builds used the same
installed shell, supervisor, nine-item layout, three-second splash, Mali-400
renderer and disabled GPU tracing. Only the compositor differed. The USB
observer polled the log every 100 ms during startup and every 50 ms after
one software Enter. Times below are seconds from the reboot request. Each
pair of rows used the same method. Two intervening reboots measured startup
without sending input.

| Run | Focus and first flip | Launcher ready | Accepted Enter | Terminal focused |
| --- | ---: | ---: | ---: | ---: |
| Serial 1 | 145.672 | 150.067 | 150.500 | 153.309 |
| Overlap 1 | 144.146 | 148.421 | 148.878 | 151.729 |
| Serial 2 | 145.522 | 149.966 | 150.371 | 153.154 |
| Overlap 2 | 144.909 | 149.189 | 149.610 | 152.450 |

The compositor's own clock measured 21.950, 21.857 and 21.911 seconds
from entry to shell spawn with serial initialization. Starting GBM alongside
Wayland and XKB reduced those times to 21.695, 21.653 and 21.720 seconds,
**217 ms sooner on average**. GBM itself took 16.75–16.94 seconds serially
and 17.59–17.61 seconds with concurrent work. Starting it earlier saved
time even though the call took longer. EGL, GLES, seat and panel setup
stayed on the event thread. The larger difference in end-to-end times
includes variation before the compositor started.

For example, the first serial run spent about 27.5 seconds between the
reboot request and the new kernel clock origin. That estimate includes
shutdown and firmware. The kernel took 9.96 seconds to start userspace.
The login chain went through D-Bus, NetworkManager and user sessions.
`greetd` started at 74.02 seconds of kernel uptime, the Python supervisor
at 90.28, the compositor at 90.90 and the shell at 113.22. The GPU status
unit ran in parallel from 46.86 to 72.52 seconds. Its duration cannot be
subtracted from boot time. The earlier tracing-on and tracing-off observations
(151.234 and 149.380 seconds to accepted input) also spanned a backlight
installer change and do not isolate a tracing benefit.

## Installed files and repeat runs

Save and close Vitrallis apps and stop the previous session before reinstalling.
The installer checks the OS/ABI and runtime libraries, validates every bundled
ARM EABI5 hard-float executable, verifies per-file hashes, and probes all six
executables with bounded output and time. The bootstrap also binds that
version to the selected release tag.

```text
~/.local/share/vitrallis/
  generations/<bundle-sha256>/
    vitrallis
    vitrallis-terminal
    vitrallis-notepad
    vitrallis-files
    arti
    vitrallis-wayland
  current -> generations/<active-bundle-sha256>
  previous -> generations/<previous-bundle-sha256>   (after an update or repeat install)
  launch
  install-session.py
  uninstall.py
  vitrallis-session.py
  platform-setup.py
  media-setup.py
  installed.json
  .vitrallis-update/lock
```

The installed launch script and helpers are bound to receipt hashes and
local edits block replacement. Symlinks, hardlinks, special files, unsafe ownership
and writable ancestors are rejected before protected writes. Newly created
directories have explicit safe permissions even with a permissive umask.

An `Unsafe directory ownership or permissions` error refers to an existing path
that needs review. The installer preserves existing directory modes and refuses
group/world-writable ancestors. Verify the named directory belongs to the desktop
account and is not intentionally shared before removing its group/world write
permissions. Do not disable the ownership checks or run the installer as root.

Installer, shell updater and uninstaller share `.vitrallis-update/lock`. Files
are staged, synced and renamed; `current` is published only after the complete
helper transaction succeeds. Repeat installation of the same bundle is safe.
The previous generation and `~/.local/share/vitrallis-backups/` are retained.
An interrupted installation leaves `.installation-pending`; rerun the matching
installer to repair it, or use the offline uninstaller. Do not remove markers to
bypass validation. Edited files require review, not a forced overwrite.

With a retained `previous` generation, Software Updates offers **Restore**
(confirmation **Confirm Restore**): it validates the retained build, requires
running apps and App Center operations to be stopped, asks for confirmation, and
swaps `current` and `previous` with atomic per-pointer renames under the same
`.vitrallis-update/lock`. Apps and user data are unchanged, and the restored
build takes effect after **Relaunch Shell**. An interruption between the two
renames leaves `previous == current` with the intended build active; restore is
then unavailable until a later update, and **Check for Updates** offers the newer
release again.

The running compositor continues until logout. After installing or restoring
a generation, start a new local session to use its compositor as well.

## Launch and return home

The login runs `~/.local/share/vitrallis/launch` as the normal user on the
active VT. The compositor starts the sibling shell and routes keyboard and
touch to the foreground app. A short press of the PocketCHIP Power button
returns to the launcher. Open the same tile to resume. Ordinary Home remains
an editing key. X11-only applications need a native Wayland port.

Display sleep uses the saved timeout under `~/.config/vitrallis/screen-timeout`.
Zero or no preference leaves the panel awake. The first touch or key wakes
the backlight. The compositor applies the stock resistive-panel calibration.

The installer replaces the stock `/etc/udev/rules.d/99-pocketchip-backlight.rules`
and applies the same permissions immediately. Only root and the desktop
account's existing private primary group can write the built-in panel's
`brightness` and `bl_power` controls (mode `0664`). The installer refuses a
shared group or an unrecognized rule. It adds no groups or sudo commands
for display controls. Uninstall restores the stock rule and its original
world-writable permissions.

## Built-in Fn keyboard

Hold **Fn** with **1–0** for **F1–F10**, **minus** for **F11**, and
**equals** for **F12**. **Fn+2** opens Add shortcut on the home screen;
**Shift+Fn+0** selects Terminal's menu. Fn punctuation uses the installed XKB
keyboard layout.

Vitrallis translates SDL2's base-key/Right-Alt events on devices identifying as
`nextthing,pocketchip` under Wayland. Terminal consumes that Fn modifier instead of
prefixing symbols with an Alt/Meta Escape byte. Other hardware keeps its normal
keyboard behavior. No system keymap is rewritten.

Device validation on 2026-09-12 reproduced Fn+2 as SDL key `2` with modifier
`0x200` and Fn+Y as text `{` with the same modifier. The updated beta2.7 bundle
opened Add shortcut with Fn+2 and delivered exact PTY bytes for F1–F12, all 14
tested Fn punctuation symbols, and ordinary `2`/`y`. This used injected physical
X11 keycodes on the device, not manual switch presses. The device was left on
Home; the installer retained its previous generation and backup. Formatting,
strict workspace Clippy, workspace tests and the ARM release build passed.

## Default startup and recovery

The root-owned platform helper validates the stock account and both command
lines in `/etc/greetd/config.toml`. It changes the initial command to the
user launcher and the default greeter to a text login. Custom configurations
are refused. No display service is restarted during setup.

**Exit Vitrallis** ends the local session. If startup fails, sign in at the
text prompt or use SSH or serial to inspect the log. After correcting the
problem, run `~/.local/share/vitrallis/launch` from the active local console.
For a damaged generation rerun the matching installer. Offline uninstall uses
sudo to restore the stock login commands before removing the launcher.

## Offline removal and recovery

The [README's final command](../../README.md#uninstall) invokes the locally
installed uninstaller. `--dry-run` validates and lists actions without stopping
sessions or writing files. Save work before actual removal: stopping the session
closes its owned applications. An unrelated or unidentifiable session blocks
removal; it is never stopped by broad name matching.

Removal validates the receipt and pending-install receipt, fixed managed paths,
generation contents and relative pointers under the update lock. Whole-generation
hashes identify current and OTA-installed builds without following pointers into
arbitrary directories. Missing/edited generations and modified helper
files are preserved. Reconcile an edited session helper before removal; it is
not executed to stop the session. PocketHome configuration is never read or written.
Known incomplete download and
binary staging files are removed under the same
lock. Unknown contents are never recursively erased.

A private removal journal stages each file by rename, records its identity and
syncs changes. A write failure restores staged files conditionally; a later edit
blocks conflicting rollback and retains recovery evidence. After interruption,
rerun the installed uninstaller. Its normal entry stays in place until journal cleanup finishes, and it can run
even after the installer helper has been removed. A local recovery copy is also kept inside
the pending transaction:

```sh
python3 "$HOME/.local/share/vitrallis/.vitrallis-update/removal/uninstall.py"
```

The journal completes a committed removal or rolls back an unfinished one before
retrying. Preserve it if recovery reports a conflict. A successful removal deletes
the helpers themselves; the README command then reports a missing file if repeated,
with no further changes. The retained lock inode prevents overlapping operations
from accidentally locking different files. Reinstallation can reuse it.

By default, removal keeps all user data, App Center packages and saves,
`~/.local/share/vitrallis/app-center/` transaction backups,
`~/.local/share/vitrallis-backups/`, custom XDG locations, system packages,
PocketHome and unrelated files. `--purge` additionally removes **only** these
regular, safely owned files, after you type `PURGE`:

- `~/.local/share/vitrallis/session.log`
- `~/.local/share/vitrallis/session.log.1`
- `~/.config/vitrallis/screen-timeout`
- `~/.config/vitrallis/app-center.json`

It does not walk arbitrary data/config directories. Inspect the dry run before
purging. App-specific removal remains in [App Center](../app-center.md).

## Build and validation boundaries

Development hosts can build against a reviewed ARM sysroot using
`scripts/build-armhf.sh`; release CI builds against Debian 12's ABI baseline.
See [release packaging](../shell-updates.md#publishing-compatible-releases).
Never substitute host SDL libraries or relabel a newer ABI as glibc 2.36.

[Historical device evidence](pocketchip/history/device-validation.md) covers earlier shell
integration. [Native validation](pocketchip/history/native-validation.md) and the current
[host test suite](../validation.md) have separate scopes. The current bootstrap
entry point and this checkout's installer/uninstaller have host and fixture
evidence only ([bootstrap validation](pocketchip/bootstrap-validation.md)); the
2026-09-12 USB record covers the earlier beta2.6 bundle/helpers on Debian 13.6,
kernel 6.12.94, 480×272.

Before release, start with stock PocketCHIP OS, run the standard install and
boot once. Verify the normal account reaches the launcher directly, check
the completed KMS flip in the log, and confirm Xorg, Awesome, Picom and
XWayland are absent. A temporary VT handoff does not establish this result.

## Tor networking

The complete bundle includes a separate shared Arti executable. Bootstrap also
installs Bubblewrap for required-app network isolation. Tor defaults to On demand.
See [Tor service](../tor.md) for Settings, app manifests and troubleshooting.
