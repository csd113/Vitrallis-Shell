# Vitrallis Shell

A compact Rust desktop for PocketCHIP and its 480×272 touchscreen. Open a terminal,
take notes, browse files, and switch between running apps with the PocketCHIP
Power button. On PocketCHIP, Vitrallis 1.1.0 starts its own Wayland session from
the stock login. The launcher and bundled apps use SDL2.

[![Validate](https://github.com/csd113/Vitrallis-Shell/actions/workflows/validate.yml/badge.svg)](https://github.com/csd113/Vitrallis-Shell/actions/workflows/validate.yml) [![Releases](https://img.shields.io/github/v/release/csd113/Vitrallis-Shell?include_prereleases&label=release)](https://github.com/csd113/Vitrallis-Shell/releases)

![Vitrallis launcher with Terminal selected, alongside Notepad, Files, System Settings and App Center](docs/images/launcher-480x272.png)

*Launcher · Vitrallis 1.0.4 on a physical PocketCHIP, 480×272; live battery and Wi-Fi status.*

This README describes 1.1.0. For an installable build, check
[GitHub Releases](https://github.com/csd113/Vitrallis-Shell/releases).
**Running 1.0.6?** Use the [one-time PocketCHIP upgrade](#install-pocketchip-wayland-110)
when v1.1.0 is published. Keep your current installation in place.

## What's new in 1.1.0

- **Native PocketCHIP Wayland session:** greetd starts Vitrallis directly on the built-in 480×272 panel. The shell, Terminal, Notepad and Files run without Xorg, Awesome, Picom or XWayland. X11-only apps need a native Wayland port.
- **Clearer tools on a small screen:** the launcher shows page numbers and clearer keyboard focus. Settings touch targets match what you see; Terminal and Files have clearer footer controls; Notepad has more room for text and a Save As dialog that fits.
- **Less background polling:** supported Wi-Fi and audio controls use system services directly. Display sleep and wake use PocketCHIP backlight controls with write access limited to the desktop group.
- **Battery warnings and protection:** on the audited Debian 13.7 image, setup enables a system service that reads the kernel battery, shows warnings over fullscreen apps, and can request shutdown even when the desktop is down. See [battery protection and rollback](docs/devices/pocketchip/system-status.md#native-battery-protection-and-rollback).
- **Startup and updates:** graphics initialization overlaps Wayland and keyboard setup, and GPU utilization tracing is off on fresh installs. A matching Wayland update includes the compositor as well as the launcher and bundled apps.

## What you can do

- **Use three offline native apps:** Terminal runs a real PTY with ANSI colors and scrollback; Notepad opens, edits, finds and saves plain text; Files browses, copies, moves, renames and deletes with confirmations.
- **Keep your tools close:** return Home to background an app, then select its tile to resume it. Organize tiles in folders or add shortcuts for ordinary Linux programs and scripts.
- **Browse App Center:** search and filter GitHub catalogs, read package details and release notes, then install, update or remove apps. Source trust checks, checksums and transaction recovery protect managed installs and local edits.
- **Tune the session:** Settings includes display and sound, date and time, wireless and Tor, background-app policy, storage, device controls, software updates and About. Device controls depend on the supported platform and available utilities.
- **Update the complete build:** Software Updates checks for compatible releases and updates the shell, bundled apps, shared Arti executable, and PocketCHIP compositor together. Restore a verified previous build from the same screen; log out and start a new local session to switch compositors.

## A look inside

Each image is an unaltered **480×272** display capture from a physical PocketCHIP
running the published 1.0.4 build, with isolated sample files. This short screenshot
session is not a full release certification. [Capture details](docs/images/README.md)
record the build, method and limits.

**Terminal** — run shell commands, with ANSI colors and bounded scrollback.

![Terminal running a Bash PTY, listing sample folders and reading a to-do text file](docs/images/terminal-480x272.png)

*Terminal · live Bash session, physical PocketCHIP.*

**Notepad** — a small plain-text editor with save, find and unsaved-change protection.

![Notepad editing a sample weekend checklist, with New, Open, Save, Save as, Find and Close controls](docs/images/notepad-480x272.png)

*Notepad · sample notes, physical PocketCHIP.*

**Files** — browse folders and open text in Notepad; file actions live in the menu.

![Files showing sample Notes and Projects folders plus notes.txt and todo.txt](docs/images/files-480x272.png)

*Files · isolated sample Documents folder, physical PocketCHIP.*

**Settings** — large category buttons with visible keyboard selection.

![System Settings overview with Display and Sound, Date and Time, Wireless Network, Applications, Storage, Device, Software Updates and About](docs/images/settings-480x272.png)

*Settings · physical PocketCHIP; category overview.*

**App Center** — search, filter and manage packages from configured sources.

![App Center before its first refresh, with search, filter, sources and package controls](docs/images/app-center-480x272.png)

*App Center · before first refresh in an isolated profile, physical PocketCHIP; no third-party apps shown.*

## Installation

Start with the [latest published release](https://github.com/csd113/Vitrallis-Shell/releases/latest).
Check its version: older releases use a different PocketCHIP session. The 1.1.0
PocketCHIP bundle includes the Wayland compositor, shell, Terminal, Notepad,
Files and shared Arti executable. See the [release history](docs/releases.md)
for older versions.

**PocketCHIP setup requires Debian 12 or 13 ARMv7 hard-float (`armhf`), the stock
greetd login on VT7, systemd-logind and sudo access. Original
Jessie is unsupported.** Keep at least 128 MiB free on the system, home and
temporary filesystems; missing packages may need more. Save your work and exit
any running Vitrallis session before setup.

Run the command below as your **normal desktop user**, in Terminal or SSH,
with `curl`, working HTTPS certificates and access to GitHub and Debian repositories.
It prepares missing Debian packages and platform integration with sudo, then
verifies and installs the complete bundle as your user. Read the
[device installation and recovery guide](docs/devices/pocketchip.md) for the
prerequisites, system changes and recovery procedure.

<!-- pocketchip-install-command -->
```sh
(set -eu; PATH=/usr/sbin:/usr/bin:/sbin:/bin; export PATH; umask 077; vitrallis_setup=$(mktemp -d /tmp/vitrallis-entry.XXXXXXXX); trap 'rm -rf "$vitrallis_setup"' 0; trap 'exit 130' 1 2 15; curl -q -fSL --proto '=https' --proto-redir '=https' --max-redirs 5 --connect-timeout 10 --max-time 30 --max-filesize 262144 https://raw.githubusercontent.com/csd113/Vitrallis-Shell/main/integrations/pocketchip/bootstrap.sh -o "$vitrallis_setup/bootstrap.sh"; sh "$vitrallis_setup/bootstrap.sh")
```

The public command tracks `main` and the latest compatible published release.
It does not install an unpublished development branch.

### Install PocketCHIP Wayland 1.1.0

**Upgrade from 1.0.6 in Settings** once [v1.1.0 is published](https://github.com/csd113/Vitrallis-Shell/releases).
Keep the device powered, save work and close your apps. Your settings, files
and App Center data stay in place. X11-only apps need a Wayland port.

1. Open **Settings → Software Updates**. Check for updates, install the update
   and choose **Relaunch Shell**. This starts the 1.1.0 X11 upgrade assistant.
2. Choose **Set up Wayland → Start setup**. Cancel to keep using X11 and
   return to Software Updates later. Terminal shows progress and may ask
   for your device password. You don't need to type a command.
3. Choose **Restart** after setup succeeds. If setup stops, see
   [upgrade recovery](docs/devices/pocketchip.md#upgrading-from-106).

**Fresh installation or recovery** uses the pinned command below. For recovery,
exit Vitrallis first and connect over SSH as the desktop user. Keep the
existing installation in place.

```sh
(set -eu; PATH=/usr/sbin:/usr/bin:/sbin:/bin; export PATH; umask 077; setup=$(mktemp -d /tmp/vitrallis-entry.XXXXXXXX); trap 'rm -rf "$setup"' 0; trap 'exit 130' 1 2 15; curl -q -fSL --proto '=https' --proto-redir '=https' --max-redirs 5 --connect-timeout 10 --max-time 30 --max-filesize 262144 https://github.com/csd113/Vitrallis-Shell/releases/download/v1.1.0/bootstrap.sh -o "$setup/bootstrap.sh"; sh "$setup/bootstrap.sh")
```

Later compatible builds install through **Software Updates**. If it says an
installer is required, follow the named release's PocketCHIP instructions.

## First launch and controls

After setup, save your work and reboot when ready. Startup failure or exit
returns to a text login. From the active local console, run
`~/.local/share/vitrallis/launch` to start another session.

| Action | Control |
| --- | --- |
| Select an app | Arrow keys |
| Open or resume it | Enter, click, or tap |
| Change page | Page Up / Page Down or header arrows |
| Return from an app | Short press of PocketCHIP Power; the Home key remains an editing key |
| Wake the sleeping display | Touch the screen or press a key |
| Manage shortcuts and folders | **Manage [F10]**; F2 adds a shortcut |
| Navigate native dialogs | Tab or Left/Right, then Enter; Escape cancels |
| Return to text login | **Exit Vitrallis** in a supervised session |
| Update or restore the native build | System Settings → Software Updates |

Returning Home backgrounds an app. Apps stay open by default; **Settings →
Applications** can set an automatic background timeout or exempt individual apps.
Save and close them before stopping or removing the session. Destructive dialogs
start on Cancel. Native text entry uses a physical keyboard; these apps do not
supply an on-screen typing keyboard.

See [Terminal, Notepad and Files controls](docs/native-apps.md),
[App Center navigation](docs/app-center.md), and
[desktop shortcuts](docs/desktop-shortcuts.md) for app-specific keys, command
quoting, terminal mode, icons and editing rules.

## Platforms and current limits

- **Linux builds:** release bundles target x86-64 and ARMv7, with glibc 2.36+, SDL2 2.26.5+, libasound.so.2 and libdbus-1.so.3. The one-line installer above is specifically for the supported PocketCHIP desktop, not arbitrary Linux machines.
- **Development hosts:** macOS can build and preview the shell and native apps; Linux artifacts cannot install there. Desktop/simulator captures establish software behavior, not device support.
- **Rendering:** SDL hardware acceleration is used when available, with automatic software fallback and a GLES2 compatibility floor. A matching screen size or GPU API alone does not establish hardware support. See [renderer selection](docs/shell.md#sdl-renderer-selection) and [hardware acceleration evidence](docs/hardware-acceleration.md).
- **Physical validation for 1.1.0:** A clean Debian 13.7 install booted into native Wayland on a PocketCHIP with Mali-400 graphics. The bundled apps, keyboard and touch, and backlight sleep and wake were checked on the built-in panel. Battery warning overlays were checked on-device; install, reinstall and removal of the battery setup were checked in isolation. Critical shutdown was tested with a harmless substitute, not a live poweroff. See the [device guide](docs/devices/pocketchip.md) for scope and recovery.
- **Bluetooth:** fresh installs and Settings upgrades include [PocketCHIP Bluetooth recovery at boot](docs/devices/pocketchip.md#bluetooth-at-boot). Settings controls controller power. Pairing requires a separate tool.
- **App and editor limits:** catalog availability and runtime dependencies belong to each publisher; disabled packages show **Unavailable** with a compatibility note. Notepad handles UTF-8 text up to 1 MiB and has no undo/redo or syntax highlighting. Bitmap fonts do not provide full Unicode shaping. A public Python SDK and signed publisher packages remain future work.

**Vitrallis is not an app sandbox.** Apps run with your user's permissions;
checksums verify catalog content, not an independent publisher signature. Review
sources before installing. See the [trust model](docs/security.md),
[security reporting policy](SECURITY.md) and [design roadmap](docs/design.md).

## Documentation and development

Start with the [documentation index](docs/README.md),
[device guide](docs/devices/pocketchip.md), or
[app developer guide](docs/app-development.md).
Report bugs and suggestions through the [issue forms](https://github.com/csd113/Vitrallis-Shell/issues/new/choose);
use [SECURITY.md](SECURITY.md) for security concerns.

Host development requires the pinned Rust 1.101.0 toolchain, SDL2 development
libraries and pkg-config. Linux builds also require ALSA and D-Bus development libraries. CI also validates latest stable. See
[contributor setup](CONTRIBUTING.md) and [compiler policy](docs/dependencies.md).
Build the workspace so the three native apps are available beside the shell:

```sh
cargo build --workspace --locked
cargo run --locked -- --size 480x272
sh scripts/validate.sh
cargo build --workspace --release --locked
```

The validation script runs formatting, strict Clippy, Rust/Python tests, release
builds and SDL smoke checks. [Validation guidance](docs/validation.md) covers
visual checks and Linux simulators; system controls in a desktop preview may be
unavailable.

**License:** project-owned code and documentation use [MIT](LICENSE).
[Third-party notices](THIRD_PARTY_NOTICES.md) record dependency terms and artwork
provenance; MIT does not relicense those items.

## Uninstall

**Save your work first.** Removal stops only a verified Vitrallis-owned session, closes its apps, and restores temporary Home bindings. Run as the same normal user; no network connection is needed:

```sh
python3 "$HOME/.local/share/vitrallis/uninstall.py"
```

On the audited Debian 13.7 image, removing the desktop restores the PocketHome
battery indicators and retains the system battery supervisor because the stock
shutdown helpers are missing. See [battery rollback](docs/devices/pocketchip/system-status.md#native-battery-protection-and-rollback).

Add `--dry-run` to inspect first. Add `--purge` to also remove the default Vitrallis preferences and session logs; deletion requires typing `PURGE`. Purge still keeps `~/Documents/Vitrallis/Apps` and `AppData`, saves, App Center transaction backups, installation backups, user documents, system packages, and the original desktop. Custom XDG locations and edited or unrecognized files are preserved. Removal uses sudo to restore the stock greetd login commands.

A tiny update lock remains for safe concurrency. After successful removal the uninstaller itself is gone; running the line again reports a missing script and changes nothing. For interrupted or partial installs, retained paths, and the local recovery command, see [offline removal and recovery](docs/devices/pocketchip.md#offline-removal-and-recovery).
