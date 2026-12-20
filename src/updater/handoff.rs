//! Only the five-record release build has a pin. Never infer migration mode
//! from user-controlled session variables, a missing binary or a version.
use std::{env, process::Command};
use vitrallis_native::ui::{Options, Session, Ui};

const PIN: Option<&str> = option_env!("VITRALLIS_HANDOFF_PIN");

pub const fn enabled() -> bool {
    PIN.is_some()
}

/// The X11 supervisor stops its entire cgroup. Give setup its own transient
/// unit and controlling terminal, so sudo alone handles password entry.
pub fn launch() -> Result<(), String> {
    let shell = env::current_exe().map_err(|error| error.to_string())?;
    let mut command = Command::new("/usr/bin/systemd-run");
    let _unit = command.args([
        "--user",
        "--wait",
        "--collect",
        "--unit=vitrallis-wayland-setup",
        "--property=UMask=0077",
        "--setenv=SDL_VIDEODRIVER=x11",
    ]);
    for key in ["DISPLAY", "XAUTHORITY", "DBUS_SESSION_BUS_ADDRESS"] {
        let value = env::var(key).map_err(|_error| format!("Missing {key}. Restart X11."))?;
        if value.is_empty() || value.contains(['\r', '\n']) {
            return Err(format!("Invalid {key}. Restart X11."));
        }
        let _environment = command.arg(format!("--setenv={key}={value}"));
    }
    let status = command
        .arg(shell.with_file_name("vitrallis-terminal"))
        .args(["--fullscreen", "--command"])
        .arg(shell)
        .arg("--finish-wayland")
        .status()
        .map_err(|error| format!("Cannot open setup: {error}"))?;
    if !status.success() {
        return Err("Cannot open setup. Check your session and retry.".into());
    }
    Ok(())
}

pub fn run(print_pin: bool) -> Result<(), String> {
    let embedded = PIN.ok_or("This build is not an X11 upgrade assistant")?;
    let pin = super::release::parse_digest(embedded)?;
    if print_pin {
        println!("{pin}");
        return Ok(());
    }
    // Reuse the installer’s fixed package list, APT simulation and archive
    // guard. Stop before its network bootstrap. Neither script comes from disk.
    let (prepare, _) = include_str!("../../integrations/pocketchip/bootstrap.sh")
        .split_once("printf '%s\\n' 'Prerequisites ready.")
        .ok_or("Missing setup boundary")?;
    let noninteractive = format!("sudo() {{ /usr/bin/sudo -n \"$@\"; }}\n{prepare}");
    let preparation = serde_json::to_string(&format!("{noninteractive}\n)"))
        .map_err(|error| error.to_string())?;
    let bootstrap = include_str!("../../integrations/pocketchip/bootstrap.py");
    let program = format!("HANDOFF = ('{pin}', {preparation})\n{bootstrap}");
    let status = Command::new("/usr/bin/python3")
        .args([
            "-I",
            "-u",
            "-c",
            &program,
            "--release",
            concat!("v", env!("CARGO_PKG_VERSION")),
        ])
        .status()
        .map_err(|error| error.to_string())?;
    if !status.success() {
        println!("Setup stopped. Press Enter, then close Terminal to retry in Software Updates.");
        let mut acknowledgement = String::new();
        let _bytes = std::io::stdin()
            .read_line(&mut acknowledgement)
            .map_err(|error| error.to_string())?;
        return Err("Wayland setup did not finish".into());
    }
    let options = Options {
        fullscreen: true,
        ..Options::default()
    };
    let session = Session::new("Software Updates", &options)?;
    let creator = session.canvas.texture_creator();
    let mut ui = Ui::new(session, &creator)?;
    if ui.choose(
        "Wayland installed",
        "Restart to start your new desktop.",
        &["Later", "Restart"],
    )? == 1
    {
        let reboot = Command::new("/usr/bin/systemctl")
            .args(["--no-ask-password", "reboot"])
            .status();
        if !reboot.is_ok_and(|result| result.success()) {
            ui.error("Restart was denied. Restart from the system power menu.")?;
        }
    }
    Ok(())
}
