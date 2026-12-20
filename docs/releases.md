# Release validation and assets

## 1.1.0 — PocketCHIP Wayland upgrade (unreleased)

**Coming from 1.0.6?** Save work and close apps. Use
[Settings → Software Updates](../README.md#install-pocketchip-wayland-110).
Install, relaunch, then select **Set up Wayland**. Administrator approval
covers missing Debian packages, platform services and next login. Restart
after success. Files and app data remain in place. X11-only apps need a port.

**Release order.** Build and package the six-program ARM Wayland bundle
and matching helpers first. Build the X11 assistant with their combined
SHA-256 pin and the same Cargo version. Package the five-program ARM
bundle under the exact historical filename, then seal its generation
digest into the installer. Only this digest field is normalized when
computing the pin. Verify both bundles, helper sidecars and the complete
Settings flow in isolation before publishing the single reviewed draft.
Review the [assistant lockfile patch](dependencies.md#frozen-x11-assistant),
[remaining advisories](dependencies.md#advisory-review)
and [license inventory](dependency-licenses.md) before approving distribution.

The shipped 1.0.6 updater picks the newest stable tag first, then probes
all four Vitrallis versions. A separate 1.0.7 release would disappear from
that path. Keep building a matching assistant on **every** newest stable
release during the migration window. Never rename a previous binary. Verify
the GitHub SHA-256 digest is present for the assistant. Keep earlier
assets available for users who deferred setup after relaunch.

For future releases, keep the same bundle name only when the installed
session, system services and helpers remain compatible. If they must change,
use a new bundle contract, omit the old asset and include the pinned installer
and upgrade instructions. Software Updates then directs users to the release
without replacing their working build.

## 1.0.6 — App Center fixes

- Older PocketCHIP Places installs can update from App Center to the official
  Vitrallis-Apps package. The update keeps the existing app data.
- App Center uses the installed receipt when removing an app, even if its
  catalog source has moved.
- Unrelated Linux login services no longer block native app installs, updates
  or removal. App Center still refuses to modify an app if it cannot safely
  tell whether that app is running.

The update bundle and system requirements are unchanged. This release retains
Arti 2.7.0 and the [three dependency advisories reported in 1.0.5](#compatibility-and-security).

## 1.0.5 — release candidate

- Files can cancel copies and move regular files across filesystems without
  removing the source until the copied data has been verified.
- Settings adds Boot splash, Home title, a **Keep apps running** checklist,
  hardware details and measured storage breakdowns.
- Battery Saver limits supported hardware controls and asks running apps
  to close gracefully. A leaf, bolt and plug distinguish Saver, charging
  and external power.
- App Center reports the operation and path for permission failures.
  New installs separate the program and durable data in
  `Documents/Apps/<stable-id>/`. Existing managed apps keep their working
  paths, and safe reinstall can adopt verified legacy data.
- Repeated Settings interactions present fewer frames. The workspace
  uses the pinned Rust 1.100.1 toolchain.

Host and Linux simulator checks cover these changes. No new physical
PocketCHIP certification has been performed. The new app data is retained
when restoring an older shell, but packages under the new program root
are visible only in shells that support it.

### Compatibility and security

This bridge ships genuine Arti 2.7.0 so already-installed 1.0.4 updaters can
install it. The separate reviewed lock removes the Rustls, WebPKI, URL, ctutils
and Zstandard findings in the original publisher lock. The three remaining
dependency advisories concern bundled SQLite opening locally writable
database/WAL data, RSA private-key timing, and variable-time operations on
secret integers. Vitrallis keeps Arti state in a private user directory. That
limits access by other local accounts, but is not a SQLite fix or a defense
against another process running as the same user. The crypto findings remain
open, and reachability in the bundled client was not established.
[SQLite](https://rustsec.org/advisories/RUSTSEC-2026-0459),
[RSA](https://rustsec.org/advisories/RUSTSEC-2023-0071), and
[crypto-bigint](https://rustsec.org/advisories/RUSTSEC-2026-0387).

From 1.0.5 onward, a verified bundle can use stable Arti 2.x from 2.7 onward
if it still supports the required proxy interface. The four Vitrallis
executables must still match the selected release exactly. Bundle and file
checksums, target ABI, verified restore, and the runtime SOCKS readiness
check are unchanged.

## 1.0.4 — reliability hardening release

Authorized as a full release on 2026-10-05. This release hardens the existing shell and native
utilities for continuous use on small Linux systems, preserving screen layouts,
keyboard/touch controls and Documents-based application storage.

- App Center now recognizes the Python interpreter options used by installed
  launchers. Updating a running app correctly prompts before replacement;
  Cancel keeps it open and Close and Update stops it before committing.
- Process cleanup retains child ownership until termination and reaping complete.
  Linux external-app closing uses process handles and rechecks executable/script
  and start identity, preventing signals from reaching a reused PID. Unsupported
  kernels or ambiguous process arguments require manual closing.
- State writes, file copies, package downloads and recovery preserve original
  failures, validate permissions and file identity, and reject unsafe files,
  duplicate entries, oversized payloads and arithmetic overflow.
- Stale UI selections, UTF-8 editing, image buffers and screenshots have checked
  boundaries. Worker and cleanup failures remain visible; artwork caches and
  idle rendering retain their bounded resource behavior.
- All five packages inherit the permanent Rust 1.99 lint policy. The audit resolves
  3,128 initial unique findings with zero final strict Clippy diagnostics; every
  local exception has a documented range or API justification.

Formatting, locked checks, strict Clippy, full Rust/Python suites, release builds,
renderer references, native accelerated readback and smoke tests pass on the
macOS/Linux hosts. Real 480×272 Linux simulations pass App Center install/update/
uninstall/error paths, keyboard/touch shortcuts, Settings persistence and the
Awesome/native-app lifecycle. See the [full hardening report](rust-lint-hardening.md)
for commands, changed files, exceptions and retained qualifications.

This release has no new physical PocketCHIP certification. Optional online
catalog validation encounters a package without a compatible host binary, and
in-process macOS GPU probes cannot initialize their video backend; process-isolated
accelerated CLI checks pass. Linux external-app closing requires Linux 5.3+
process handles. Release bundles retain glibc 2.36+, SDL2 2.26.5+ and Arti 2.7.0.

## 1.0.3 — authorized certification prerelease

The owner approved 1.0.3 and subsequent prerelease version changes until the
actual full release. This candidate repairs actual X keyboard focus after a
background app exits, including exits observed after foreground ownership has
already cleared. Another focused app keeps its focus.

At the owner's request, development, the declared minimum and release builds
use Rust 1.99.0. Current dependency requirements and the workspace lockfile are
refreshed; libc advances to 0.2.190, lazy_static to 1.5.1, and the separately
bundled Arti advances to 2.7.0 with matching consumers and verified notices.
Current direct crates are at their latest stable releases. Three older
transitive versions remain required by upstream SDL2/PNG; see the
[dependency review](dependencies.md#upstream-transitive-constraints).

Full canonical validation passes on macOS and Linux, including strict Clippy,
380/383 Rust tests, 181 Python cases with platform exclusions, renderer goldens,
SDL smokes and documentation checks. The real Awesome/X11 focus regression
passes with the refreshed dependencies. ARMv7 build and five-executable packaging
pass. The exact tagged workflow and all four source review checks pass. All 19
published assets and tagged helper/legal bytes verify. Fully clean public first
and repeat installation, sustained-focus software reboot, hardware/native smokes,
Calculator lifecycle and all 93 retained entries pass. All 15 Tor tests also pass
against the exact public Arti binary. Final owner cold-power/input/display and
audible-audio acceptance passes, with a new boot and exact installed hashes
independently verified. The candidate is release ready; see the
[readiness report](release-readiness-2026-10-02.md) for the retained qualifications.
After manual app use, all 93 tracked paths retain ownership and permissions;
91 retain identical contents and two contain valid Music/Sketch setting changes.
Cold-start brightness and saved ALSA volume match the original values; the live
volume after manual audio testing is an owner-confirmed change and is preserved.
An additional controlled software reboot passes all eight original settings,
including live volume, and retains identical saved ALSA bytes. The pre-test live
volume and all 93 post-owner data entries are preserved afterward.
The process scanner also handles Linux ESRCH when a process disappears during
inspection; permission and other I/O errors still fail closed. Its regression
and renewed canonical validation pass. Prepared device install/reinstall retains
all 93 saved entries and eight settings, and all 15 Tor cases pass with real
Arti 2.7.0 bootstrap and cleanup. Public 1.0.2 and earlier release bytes remain immutable. Older prereleases
expecting Arti 2.6.0 need the README setup route to replace them with the current bundle.
The stable update endpoint has no stable release until the first full release is
published; 1.0.3 remains a certification prerelease.

## 1.0.2 — certification prerelease

The owner authorized Shell 1.0.2 on 2026-10-04. The
[certification prerelease](https://github.com/csd113/Vitrallis-Shell/releases/tag/v1.0.2)
is published from tagged source `6f0a155b53d84c68423e2240f57127e463cf0980`.
It joins owned background system queries and Tor work before relaunching, keeps
the waiting view responsive, and hides inactive actions until preparation
finishes. Setup cancellation exits with a short recovery message instead of a
Python traceback.

Mac/Linux canonical validation and all six exact-source review checks pass.
The exact tagged workflow builds both platforms, and all 19 assets verify against
GitHub sizes/digests and tagged helper/legal bytes. Prepared installation and
repeat installation of the exact ARM bundle pass on PocketCHIP, preserving all
93 saved entries and eight settings. Mali400 graphics self-test and three utility
hardware smokes pass with VSync and no fallback; the 480×272 launcher owns actual
keyboard focus, with no PocketHome or owned zombie. Fully clean public README
installation, completed repeat execution, saved-config checks and software reboot
pass. A later Python app-exit check leaves actual X keyboard focus unset while
Settings is visible. The prepared correction passes canonical validation and a
real-device regression, but is unpublished. Final physical acceptance is postponed
until the correction is released; stable readiness is not declared.

## 1.0.1 — certification prerelease

The owner authorized this fresh recovery correction release on 2026-10-04 UTC.
The [certification prerelease](https://github.com/csd113/Vitrallis-Shell/releases/tag/v1.0.1)
is published from tagged source `b2ff6d48be33b0a70c373d56d1a8c2f354501db2`.
The installer preserves a distinct previous generation when reinstalling the
active bundle. The published-code regression fails, while the correction passes
all 42 installer tests, full Mac/Linux canonical validation and all six review
CI jobs. The exact tagged workflow builds both platforms; all 19 assets verify.
Prepared installation and repeat installation of the tagged ARMv7 bundle pass
on the PocketCHIP, retaining 1.0.0 as the previous build and all 93 saved entries.
Native hardware graphics smokes and a software reboot with sustained actual
keyboard focus pass. Strict software/hardware readback equality differs by one
colour level on a small number of pixels; this remains explicitly qualified.
Fully clean public README installation, repeat execution, software reboot and
native utility smoke pass. Official public update, interrupted download,
checksum rejection, extraction interruption and Restore/relaunch round trips
also pass, with their revision-specific qualifications in the
[certification record](release-certification-2026-10-02.md).

A later Restore/relaunch exposes a persistent unreaped background system query.
Published setup also prints a Python traceback when cancelled. The prepared
corrections in [PR #8](https://github.com/csd113/Vitrallis-Shell/pull/8) pass host
and device tests but are not included in this immutable release. Activation
interruption and recovery pass with the qualifications recorded in the
certification record. Low-storage and exact new-candidate physical checks
continue. Stable release readiness is not declared.

## 1.0.0 — certification prerelease

The owner authorized this version on 2026-10-02 and subsequently authorized
publication of the [certification prerelease](https://github.com/csd113/Vitrallis-Shell/releases/tag/v1.0.0).
It was published on 2026-10-04 from tagged source
`a57b107830b802372afe72fcb584386f1c3f6abd`. The exact public README command,
repeat installation and software reboot pass on the physical PocketCHIP.
Certification is still in progress; stable release readiness is not declared.

The published installer has a confirmed recovery defect: reinstalling the active
bundle after changing generations replaces the saved previous-generation pointer
with the active generation. The correction is published in authorized 1.0.1;
the published 1.0.0 assets remain unchanged. See the
[certification record](release-certification-2026-10-02.md#reinstall-rollback-pointer-regression).

Managed packages now live in `Documents/Vitrallis/Apps/<id>` and persistent
state in private `Documents/Vitrallis/AppData/<id>` directories. Launchers
provide explicit data/package paths, use a private umask and start in AppData.
Updates and normal uninstall preserve user data. See the
[application storage contract](application-storage.md).

An explicit saved-data import tool previews selected old files, validates them
and publishes private AppData without overwriting an existing destination.
Sources remain available until their imported data has been checked. Files can
open Notepad while Files is still in the foreground; native requests continue
to wait while another launch or Shell dialog is pending.
Files' footer now follows the direction of the Left and Right keys.

Screen-timeout persistence now validates paths before writing, creates private
directories and syncs the renamed preference. A storage sync failure reports
uncertain reboot persistence while keeping the committed timer and saved value
consistent. Artwork provenance records the owner's ChatGPT generation and MIT
redistribution confirmation, with a per-file digest inventory.

The public installer's private umask no longer makes root-owned GPU status
unreadable by the desktop user. Dedicated status/telemetry directories retain
their required traversal permissions, private account files stay private, and
new multimedia-helper directories remain usable by the desktop account.
The supervised session also selects the launcher when its real window becomes
ready, including a window whose title arrives after creation, and removes its
temporary focus hooks on exit. Later title changes do not interrupt apps.
Installation now replaces the existing PocketHome launch inside Awesome with
Vitrallis instead of running both desktops. Setup requests a reboot when
PocketHome is still active; uninstall restores its original launch command.
The competing-desktop focus guards and delayed startup timer are removed.

App Center reports an incomplete refresh when a repository or catalog entry
fails, while keeping cached packages available for offline management. A
successful retry removes the error entries and reports completion. Diagnostic
Details show the failure reason and recovery step instead of placeholder app
versions and download sizes. Failed downloads show their cause before the file
path, and transfer timeouts suggest checking the connection and retrying. Full
operation errors are recorded in the private session log.
Notepad's save errors identify the failed action and suggest freeing disk space
or choosing a writable folder when those conditions cause the failure.

The obsolete beta3.9/beta4 four-executable update bridge has been removed.
Installed generations and release bundles require all five executables, including
Arti. Equal versions remain current. Replace obsolete pre-release layouts with
the current installer.

Python app launchers reuse installed library bytecode while disabling cache
writes and always validating hash-based caches. Managed module caches are removed
before source replacement, and inherited cache prefixes are cleared. The former
per-release cache namespace forced repeated library compilation and has been
removed. Recreate obsolete pre-release app installations with the current Shell;
persistent AppData remains separate, and custom launchers are protected.

## 1.0.0-beta-2

This beta polishes the existing PocketCHIP-sized interface and keeps the shared
SDL backbuffer/VSync policy. Settings now has eight clear categories, and App
Center uses denser app rows. One-command PocketCHIP setup prepares prerequisites
and enables Vitrallis at desktop login, with PocketHome available on exit or
startup failure.

Wireless now draws all four controls, including Tor, at the same bounds used by
touch. Tor arrows, read-only pages and partial time-zone lists keep keyboard
focus on visible controls. Wireless headings and hints match the other Settings
pages, and busy update actions use the disabled text treatment.

App Center confirmations now show their warning instead of an empty body or the
underlying app details. Warnings wrap within the content area, stay above the
buttons and ignore the previous page's scroll offset. Cancel remains the default.
Stale publisher/trust selections cannot panic or dispatch an approval. Search
and repository text stay above the on-screen keyboard.

The renderer gate now requires a complete reviewed reference set on Linux
and macOS: 337 frames per reviewed OS/CPU profile across 320×200, 480×272, 800×480 and 1280×720,
including individual Wireless/Tor focus and all App Center confirmation types.
Missing OS/CPU references or unreviewed frames fail validation. The README and
visual-validation instructions describe the current build and release workflow.
See [beta-2 validation](release-beta-2-validation.md) for results and scope.

This release has no new physical PocketCHIP test record. Real radio/service,
touch, NAND durability and physical VSync acceptance remain in the
[hardware checklist](devices/pocketchip/v1.0-hardware-acceptance.md). Linux bundles
require glibc 2.36+ and SDL2 2.26.5+; apps run with the user's permissions.

## 1.0.0 Beta

This is the first 1.0.0 beta release of Vitrallis Shell and represents the
current release-candidate baseline ahead of the final 1.0.0 release. This beta
is intended for testing; it is a pre-release and is not the final stable 1.0.0.

A UI geometry and text-layout audit focused on 480×272 PocketCHIP correctness,
with the same screens re-checked at 800×480, 1280×720 and other supported sizes.
Text that was clipped or drawn across a control's border now shortens with a
visible ellipsis, so long application names, versions, status strings, storage
values, network names and paths stay inside their own control. Centering, padding,
row baselines, selection highlights and control spacing now come from one shared
measurement, wrapping and centering path instead of per-screen arithmetic.

The user-visible fixes: the App Center list no longer draws a row name over its
border, and its details page keeps every line above the pinned buttons with the
failure summary always visible; Files, the file pickers and Notepad keep the end
of long paths visible; the Timezone page's `current` marker scales with the
display; Notepad's position readout can no longer collide with its status text;
Files rows center their label in the selection highlight; and the desktop
Manage [F10]/Shortcuts screens and the boot fallback text now scale with the
display like every other surface.

The audit added deterministic geometry and layout regression tests and
re-baselined the renderer reference images, expanded with folder, error-dialog and
long-content samples at the checked sizes. It also removed two per-frame
text-allocation paths from the App Center and the shortcut editor while making
these corrections.

This pass also adds **Restore Previous Build**: when a retained `previous`
generation exists and validates in full (whole-bundle digest, file safety), the
Software Updates page offers **Restore**, which asks for confirmation, requires
owned apps and App Center operations to be stopped, swaps `current` and
`previous` with atomic per-pointer renames under the existing update lock, keeps
apps and user data, and takes effect after Relaunch Shell. Failure paths were
hardened too: bounded Tor child reaping and IPC inbox shutdown, UTF-8 offset
validation in the shared document model, safe handling of stale App Center
indices, and bounded window-discovery/focus retries that no longer spawn
window-manager queries indefinitely on a slow device.

Release packaging now validates and stages `LICENSE`, `THIRD_PARTY_NOTICES.md`
and `THIRD_PARTY_LICENSES.txt` once in each release payload, beside the
architecture bundles, so released payloads carry the required legal
companions. The per-file artwork record in
[artwork provenance](../assets/PROVENANCE.md) records the artwork and its redistribution basis. The project owner confirmed
on 2026-10-02 that the referenced artwork was generated with ChatGPT at their
request and is covered by the project MIT grant. Earlier published notices
remain historical release bytes.

The App Center no longer holds its cross-process storage lock across catalog
and bundle-download network work. Catalog refreshes fetch metadata and
presentation bytes outside the lock and commit under it after revalidating the
source snapshot; installs prompt for a running app and download the bundle
outside the lock, then revalidate source approval, readiness and running state
before the journaled commit. Slow or stalled downloads can no longer block
another Shell instance's storage operations; Python venv/pip provisioning
still runs inside the commit lock. This pass also fixed Python application
updates under the device's shared umask `002`: bytecode caches created
group-writable by the app are removed as regenerable derived data instead of
being rejected by the strict shared-storage guard.

## 0.1.0-beta4.1

Merges the polish run, including shell UI refinements, safe background application
policy, storage accounting and the desktop's `Manage [F10]` action label.
The release contains complete five-executable bundles for Linux x86-64 and ARMv7,
with matching session helpers and SHA-256 sidecars. The beta4-only four-executable
transition bundles are not included.

## 0.1.0-beta4

Adds shared, Shell-managed Arti as a separate supervised process, on-demand Tor
application requirements, fail-closed required-app networking and keyboard/touch
Tor Settings. Arti 2.6.0 is the fifth executable in the complete v2 bundle.
See [Tor architecture](tor.md) and [Tor validation](tor-validation.md).

Existing users update through Settings. beta3.9 installs the full beta4 bundle
directly. Users skipping beta3.9 receive a compatible four-executable beta4 entry
point, then repeat Check/Install/Relaunch once to complete the same release with
Arti. Complete installations do not repeat the update. See the
[upgrade paths and prerequisites](beta4-upgrade.md) for the tested contracts.

## 0.1.0-beta3.9

A four-executable update bridge that prepares existing Shell installations for
beta4's full five-executable bundle and Arti's independent version. It preserves
the existing atomic generation-switch transaction and ordinary app behavior.
It does not include the Tor service. No manual reinstallation is needed.

## 0.1.0-beta3.1

This release improves App Manager installation synchronization, keeps the Apps
footer focused on Actions, adds static running-app badges and persistent local
folders, and supports precompiled Rust application packages alongside Python.
Native packages select a compatible Linux target, validate ELF architecture and
permissions, and use the existing install, update and uninstall transactions.

Python dependency provisioning waits for process completion and output EOF,
preserves useful failure diagnostics, and reports dependency work separately from
the application commit. Folder deletion returns apps to the normal view without
uninstalling them. Folder actions, navigation and confirmations remain usable with
keyboard and touch.

The [PocketCHIP validation record](devices/pocketchip/app-manager-validation.md)
documents the development build's Python and Rust lifecycles, folder and keyboard
checks, resource samples and the user's clean physical display observation. The
release artifacts are rebuilt from the versioned tag and follow the CI, checksum
and bundle review gates below.

## 0.1.0-beta3

This release merges the GPU hardware acceleration work into main. The shell,
Terminal, Notepad and Files share SDL renderer selection with automatic software
fallback. Renderer artwork caching and a shared font atlas reduce repeated work;
graphics diagnostics identify software Mesa renderers and reject them when
hardware acceleration is explicitly required.

See the [hardware acceleration guide](hardware-acceleration.md),
[rendering performance report](rendering-performance.md) and
[PocketCHIP graphics validation](devices/pocketchip/graphics-phase3.md) for
configuration, measurements and the scope of recorded device checks. Those device
checks cover the development build; release artifacts follow the gates below.

## 0.1.0-beta2.7.2

App Center now installs missing declared Python dependencies automatically in an
isolated app-local environment, including Carousel's Pillow dependency. Failed
provisioning cleans up its staged environment, existing environments are retained,
and app code is validated before installation. System Python/Tk and venv support
remain prerequisites; dependency downloads require network access.

This release also includes the removal of obsolete shell implementations already
on main. Validation uses the host and release CI gates below; this patch has no
recorded device validation.

## 0.1.0-beta2.7.1

This patch fixes the built-in PocketCHIP Fn layer in the launcher and native
apps. Fn+1–0, minus and equals produce F1–F12; Terminal receives Fn punctuation
without an unintended Alt/Meta Escape prefix. Desktop keyboards retain their
existing behavior. See the [device keyboard notes](devices/pocketchip.md#built-in-fn-keyboard)
for device verification and its limits.

Both architecture bundles and matching helpers follow the release gates below.

## 0.1.0-beta2.7

Release `v0.1.0-beta2.7` adds native desktop shortcuts for ordinary Linux
programs and scripts, including executable/icon browsing, editing, explicit
shell mode and native terminal launching. Keyboard, mouse and touch actions use
provenance-specific removal: custom records are removed without deleting their
targets, managed apps use App Center's existing uninstall transaction, and
unmanaged entries are hidden only. See the [shortcut guide](desktop-shortcuts.md)
and [validation audit](desktop-shortcuts-validation.md).

This release also includes the stock PocketHome/session integration and matching
`install-session.py` helper added since beta2.6. Release CI builds and checks both
architecture bundles; the draft's uploaded assets must pass the review below
before publication.

## 0.1.0-beta2.6

Release `v0.1.0-beta2.6` packages the shell, Terminal, Notepad and Files as one
native generation. It includes the App Center stabilization and UI pass, cached
release notes, targeted local state updates, corrected launcher/menu refresh,
verified update finalization, and a reproducible Docker lifecycle simulator.
See the [App Center audit](app-center-validation.md) for reproduced causes,
regressions, scenario results and software/device boundaries.

The [GitHub release](https://github.com/csd113/Vitrallis-Shell/releases/tag/v0.1.0-beta2.6)
is a beta prerelease.

## beta4 source asset inventory (published 2026-09; historical)

The complete beta4 bundle contains Shell, Terminal, Notepad, Files and Arti:

- `vitrallis-x86_64-unknown-linux-gnu-glibc2.36-v2.vtrbundle`
- `vitrallis-x86_64-unknown-linux-gnu-glibc2.36-v2.vtrbundle.sha256`
- `vitrallis-armv7-unknown-linux-gnueabihf-glibc2.36-v2.vtrbundle`
- `vitrallis-armv7-unknown-linux-gnueabihf-glibc2.36-v2.vtrbundle.sha256`

beta4 additionally publishes both architecture bundles under the original names
(without `-v2`) as four-executable OTA entry points, each with its own sidecar.
The ARM job packages `bootstrap.py`, `install-session.py`, `uninstall.py`,
`vitrallis-session.py`, `platform-setup.py` and `media-setup.py`, each with its own
sidecar. beta4 therefore has 20 assets. beta3.9 has the original 16-asset inventory.
The matching beta4 bootstrap uses the complete v2 bundle directly.

Native OTA updates switch the binary generation and preserve installed session
helpers and user configuration. The narrowly scoped four-file transition was
specific to the published beta3.9/beta4 upgrade and has been removed from current
source. Current installed generations and bundles require all five executables;
older standalone layouts remain outside the managed updater contract. See the
[historical upgrade record](beta4-upgrade.md).

## Release gates

The tag workflow builds on Debian 12 with Rust 1.100.1 and runs
`sh scripts/validate.sh`: formatting, locked workspace check, strict Clippy,
complete Rust/Python tests, native release build, SDL smoke checks and
repository/documentation validation. Separate host CI also validates the declared Rust 1.100.1 minimum and latest stable.

Packaging checks each executable's target and version: the four Vitrallis binaries
match the workspace version. Arti independently reports a stable compatible
version and must expose its proxy configuration interface. ARMv7
cross-builds are checked under QEMU with the Cortex-A8 CPU model, including
version probes, a 480×272 shell frame and native-app smokes. Both architecture
bundles require glibc 2.36+ and SDL2 2.26.5+.

The workflow prepares a draft and refuses to alter an already published release.
Before publication, review the complete asset inventory, verify uploaded bytes
against checksums and bundle contents, confirm the license and notice assets
appear exactly once, and confirm successful release CI.
The release description records those checks for the published artifacts.

Published validation and its limits are recorded in the [hardware follow-up](devices/pocketchip/history/beta2.6-device-validation.md).
Those beta2.6 artifacts predate the stock-session integration changes. Beta2.7
packages matching bundles and helpers; the previous hardware checks do not
constitute physical-device validation of beta2.7.
