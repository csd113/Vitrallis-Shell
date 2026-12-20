# System Settings

Settings use the Linux handheld backend and the existing device utilities.

## Controls

- The launcher and settings header show the device's Wi-Fi IPv4 address, falling back to USB IPv4 when Wi-Fi has no address. Missing addresses display `IP --`. IPv6-only networks are not displayed by this backend.
- Settings headers identify the current section. Software updates display the version compiled into the running binary.
- Gear, Wi-Fi, brightness and volume icons are transparent PNG assets embedded in the binary. They load once, use linear filtering at small sizes, and require no runtime files or network access. [Asset guidance](../../../assets/system/README.md) documents the artwork requirements.
- **App Center** is the built-in native application manager. Its [package guide](../../app-center.md) covers catalogs, installation, updates and removal. Native shell updates live in **Software Updates**.
- Brightness and volume retain their existing live 10% sliders on the **Display & Sound** page. The home menu lists every category in a two-column grid: Display & Sound, Date & Time, Wireless Network, Background Apps, Storage, Screen & Startup, Software Updates and About. The cards show what they contain when space allows, and returning to the overview restores focus to the category you just left. Arrows move between options and Enter opens one. A single summary below the grid describes the focused category. **Power**, **Restart** and **Power off** are directly available beside **Close** on the overview; Down from the last category row reaches these buttons, and Left/Right selects one. Both power actions default to Cancel, expire after 15 seconds, and Escape always cancels. Screen & Startup contains screen timeout, touchscreen calibration, Boot splash and Home title.
- **Screen timeout:** Never, 30 seconds, 1, 2, 5, 10 or 30 minutes. Left/right keypad changes the selected timeout; tap the left portion to decrease or the remainder to increase. Wait for Applying to finish before another change. Touching a timeout row does not drag the brightness slider.
- **Boot splash:** On by default. Use Enter, tap the row, or use Left for Off and Right for On. The saved choice applies the next time Vitrallis starts. Turning it off skips the Vitrallis animation and fade; it does not change Debian boot or the restart and shutdown screens.
- **Home title:** Open **Screen & Startup → Home title**. Type on the keyboard or use the on-screen keys, then choose **Save**. To hide the title, choose **Clear**, then **Save**. The default is VITRALLIS. The setting affects only the main launcher heading, not the window, Settings, folders or boot graphic.
- **Background Apps:** Set the global auto-close timeout separately from **Keep apps running**. Check any number of eligible apps using Enter, Space, or a tap. Checked apps stay open when you leave them and remain checked even while automatic closing is off. A check does not launch or stop an app.
- **About:** The CPU model and labeled maximum, nominal or sampled current speed are shown when the operating system reports them. The GPU is identified separately from the current renderer, so software rendering does not rename the GPU. Unsupported readings remain unavailable.
- **Time zone:** choose from the installed `zone.tab` database plus UTC. Up/down moves one zone; left/right or page keys moves five. Touch selects a visible row; Previous/Next moves a page. `*` marks the current zone. Choosing a zone applies through timedatectl; when authorization is needed, a supervised terminal requests the normal device password through sudo. Ctrl+C cancels; after completion Enter returns to settings. No password is stored or read by Vitrallis. The clock and zone display refresh from system readback, including an immediate refresh when the authorization terminal closes.
- **Calibrate touchscreen:** launches the image's existing `/usr/local/bin/pocketchip-calibration` utility. Tap its crosshairs accurately; any key cancels. The existing utility saves completed calibration for future logins and restores the previous matrix when cancelled. A missing utility displays unavailable; the installer does not install or replace calibration tools.

A visible Back control remains available on every category while a setting reports Saved or an error. Escape dismisses a pending confirmation first, then returns exactly one level: the zone list returns to Date & Time, Tor returns to Wireless Network, and only the home menu returns to the launcher. F1 remains unbound.

## Battery Saver

Open **Settings → Power** and press Enter, Space or tap **Battery Saver**. It is off
by default. On a compatible backlight the mode limits brightness to 50% without
raising an already-dimmer display. When Linux CPUFreq exposes a supported lower
operating point and the session already has write access, Saver lowers the
maximum on the handheld's CPU policy and leaves normal scaling below it alone.
Unavailable limits are reported individually. Vitrallis does not grant extra
permissions. Off (or recovery after a restart) restores only recorded settings
whose applied value is still present. Saver defers optional App Center refreshes,
not active installs, transfers or background system services.

When returning to the Shell with a managed app running, Saver offers a ten-second
countdown. **Return to App** (the default, also Escape) returns to that session.
**Close App** or expiration asks for a graceful close. The Shell never forces a
close from this countdown. Files and Notepad can refuse while busy or holding
unsaved work. Terminal's ordinary confirmation protects foreground jobs. An app
without a safe close interface must be closed in the app before launching another.
The mode does not change the stored **Keep apps running** checklist.

The status bar distinguishes the Saver leaf, the charging bolt, and the plug
for external power without confirmed charging. Missing hardware readings do not
prevent the mode from applying the controls that are available.

## Wireless switches

Open **Wireless Network** for Wi-Fi and Bluetooth on/off switches, the connection manager and the Tor controls. Up/down selects
a row; Enter or a matched touch release toggles it. Left requests Off and Right
requests On. The Wi-Fi connections row opens the existing connection manager;
the main Settings Wi-Fi button also retains that behavior.

Wi-Fi uses the NetworkManager software radio switch. Bluetooth controls the
[BlueZ controller power state](https://github.com/bluez/bluez/blob/master/doc/org.bluez.Adapter.rst).
On means the controller is powered. The system bus and normal session permissions
govern both switches. Missing controllers or services appear as unavailable.
The shell leaves authorization policy unchanged.

Both switches run on the existing control worker and confirm state through
readback. Changes do not freeze input or start another poller. Repeated activation
is suppressed while Applying. A failed or mismatched readback never reports Saved.
The shell does not force radios on at startup or maintain another radio preference;
OS service policy determines persistence. Turning a radio off disconnects its links.
The switches have automated mock/input/render coverage. Wi-Fi off/on and
connection readback were exercised on the Debian 13 certification device.
The [earlier certification run](../../release-certification-2026-10-02.md)
found no Bluetooth controller. With [boot recovery](../pocketchip.md#bluetooth-at-boot)
enabled on Debian 13.7, the RTL8723BS registered as `hci0` after reboot,
BlueZ reported it powered and discovery worked. This check did not exercise
the Settings switch or pairing.

## Persistence, permissions and recovery

Timeout uses the X server's screen saver and DPMS timers, covering the current graphical session. The user confirmed that physical input wakes the display normally after a 30-second timeout. Synthetic XTest input did not wake DPMS on this X server; that automation limitation does not reproduce with physical input. This turns the display off; it does not lock the session or suspend the device. Applications that explicitly inhibit screen saving can still override X's idle behavior.

A selected timeout is saved atomically with mode 0600 in `~/.config/vitrallis/screen-timeout` and restored when Vitrallis next starts. Missing preferences leave the existing timer alone. Unsupported values and symlinked paths are rejected. A failed application/readback/save attempts to restore the previous X timers. The setting stays effective after leaving Vitrallis within the same X session; after a fresh login, Vitrallis restores it when launched. Choose Never to disable idle blanking, or choose the previous value to undo a change.

Time-zone changes use the existing device authorization policy and system zone database; no sudoers or polkit rule is installed. The interactive helper validates its single zone argument against that database and invokes the fixed sudo/timedatectl executables with explicit arguments. Only the password-taking subprocess receives the authentication input. All interactive settings utilities remain owned by the Vitrallis session and return to the additional settings page on exit.

The control worker watches radio and mixer changes independently of the periodic status snapshot. The volume label reports the measured percentage, including mixer rounding. Timestamped readback protects brightness, timeout and time-zone fields from older snapshots. Bounded, noninteractive helper commands retain the two-second deadline. The deliberate interactive password/calibration applications use the existing supervised app lifecycle instead.

Opening Settings changes no PocketHome binary, Awesome configuration, X startup
file, calibration implementation, default boot setting, system package or
authorization policy. Separately, the bootstrap installs missing Debian
prerequisites, and the platform helpers install the documented GPU trace unit and
the account-specific Carousel media sudoers rule; see [installation and
recovery](../pocketchip.md).

## Validation scope

The [historical settings qualification](history/device-validation.md#settings-qualification--september-10-2026) records the beta.1 observations, and the [USB record](validation-usb-session.md) records the September native-utility/installer checks.

The [current certification record](../../release-certification-2026-10-02.md#published-certification-prerelease) covers the exact tagged 1.0.0 ARM bundle on Debian 13 at 480×272. Brightness, volume, clock format, timezone, background timeout, keep-running policy, screen timeout and Tor mode survive leaving/re-entering Settings, Shell restart, tagged-bundle installation and reboot. Original values and private configuration bytes/ownership/modes are restored. Timezone authentication returns normally to Date & Time, and the owner accepted physical keyboard/touch navigation after the repaired integration's cold start. Missing/malformed configuration, permission faults and the complete public update/recovery matrix remain separately qualified or pending; this is not a stable release-readiness claim.
