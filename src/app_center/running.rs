//! Match an owned Python script or native executable and process start identity before TERM.
#[cfg(target_os = "linux")]
use std::os::unix::fs::MetadataExt;
use std::{
    path::Path,
    time::{Duration, Instant},
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub pid: u32,
    pub start: String,
}
pub trait Processes {
    fn list(&self, entry: &Path) -> Result<Vec<Identity>, String>;
    fn terminate(&self, entry: &Path, identity: &Identity) -> Result<(), String>;
}
#[derive(Default)]
pub struct Native {
    #[cfg(target_os = "linux")]
    python_only: bool,
}
impl Native {
    #[cfg(target_os = "linux")]
    pub const fn for_runtime(runtime: &super::metadata::RuntimeKind) -> Self {
        Self {
            python_only: matches!(runtime, super::metadata::RuntimeKind::Python),
        }
    }
    #[cfg(not(target_os = "linux"))]
    pub const fn for_runtime(_: &super::metadata::RuntimeKind) -> Self {
        Self {}
    }
}
impl Processes for Native {
    fn list(&self, entry: &Path) -> Result<Vec<Identity>, String> {
        #[cfg(target_os = "linux")]
        {
            linux(entry, self.python_only)
        }
        #[cfg(not(target_os = "linux"))]
        {
            portable(entry)
        }
    }
    fn terminate(&self, entry: &Path, identity: &Identity) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        {
            // Acquire a kernel reference before rechecking the requested app's
            // start identity; a later exit/reuse cannot redirect the signal.
            let Some(handle) = vitrallis_native::process::ProcessHandle::open(identity.pid)
                .map_err(|error| {
                    format!("Cannot safely close this process: {error}; close the app manually")
                })?
            else {
                return Ok(());
            };
            let uid = std::fs::metadata("/proc/self")
                .map_err(|error| format!("Read process owner at /proc/self: {error}"))?
                .uid();
            if inspect_linux_identity(entry, identity.pid, uid, self.python_only)?.as_ref()
                == Some(identity)
            {
                handle
                    .terminate()
                    .map_err(|error| format!("App close failed: {error}"))?;
            }
            Ok(())
        }
        #[cfg(not(target_os = "linux"))]
        {
            if self.list(entry)?.contains(identity) {
                return Err("This host cannot safely signal an external process by identity; close the app manually".into());
            }
            Ok(())
        }
    }
}
pub fn close(
    processes: &impl Processes,
    entry: &Path,
    confirmed: &[Identity],
    timeout: Duration,
) -> Result<(), String> {
    let deadline = Instant::now()
        .checked_add(timeout)
        .ok_or("App close deadline overflow")?;
    for identity in confirmed {
        processes.terminate(entry, identity)?;
    }
    while !processes.list(entry)?.is_empty() {
        if Instant::now() >= deadline {
            return Err("App did not close within eight seconds; skipped".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}
pub(super) fn python(program: &str) -> bool {
    Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            (name == "python" || name == "Python")
                || name.strip_prefix("python").is_some_and(|v| {
                    !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit() || c == b'.')
                })
        })
}
#[cfg(target_os = "linux")]
fn linux(entry: &Path, python_only: bool) -> Result<Vec<Identity>, String> {
    let uid = std::fs::metadata("/proc/self")
        .map_err(|error| format!("Read process owner at /proc/self: {error}"))?
        .uid();
    let mut found = Vec::new();
    for directory in
        std::fs::read_dir("/proc").map_err(|error| format!("List processes at /proc: {error}"))?
    {
        let proc_entry =
            directory.map_err(|error| format!("Read process entry at /proc: {error}"))?;
        let Ok(pid) = proc_entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if let Some(identity) = inspect_linux_identity(entry, pid, uid, python_only)? {
            found.push(identity);
        }
    }
    Ok(found)
}
#[cfg(target_os = "linux")]
fn inspect_linux_identity(
    entry: &Path,
    pid: u32,
    uid: u32,
    python_only: bool,
) -> Result<Option<Identity>, String> {
    process_identity_result(linux_identity(entry, pid, uid, python_only)).map_err(|error| {
        format!(
            "Inspect running app {} at /proc/{pid}: {error}",
            entry.display()
        )
    })
}

#[cfg(target_os = "linux")]
fn linux_identity(
    entry: &Path,
    pid: u32,
    uid: u32,
    python_only: bool,
) -> std::io::Result<Option<Identity>> {
    let path = std::path::PathBuf::from("/proc").join(pid.to_string());
    if std::fs::metadata(&path)?.uid() != uid {
        return Ok(None);
    }
    let initial_start = linux_start(&path)?;
    let bytes = proc_read(&path.join("cmdline"), 64 * 1024)?;
    let args = bytes.split(|byte| *byte == 0).collect::<Vec<_>>();
    // For a verified Python manifest, a different invocation cannot be the
    // installed script. Reading exe for every unrelated process can return
    // EACCES even for the same owner (e.g. a non-dumpable process).
    if python_only && !python_target(entry, &args)? {
        return Ok(None);
    }
    let executable = match std::fs::read_link(path.join("exe")) {
        Ok(executable) => executable,
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            if !python_only && different_system_command(entry, &path, &args)? {
                if initial_start != linux_start(&path)? {
                    return Err(std::io::Error::other(
                        "Process changed during identity inspection; retry",
                    ));
                }
                return Ok(None);
            }
            return Err(std::io::Error::new(
                error.kind(),
                format!(
                    "Read executable link {}: {error}",
                    path.join("exe").display()
                ),
            ));
        }
        Err(error) => return Err(error),
    };
    if python_only && !executable.to_str().is_some_and(python) {
        return Err(std::io::Error::other(
            "Cannot verify Python interpreter identity; close the app manually",
        ));
    }
    if !python_only && executable != entry && !python_target(entry, &args)? {
        return Ok(None);
    }
    if initial_start != linux_start(&path)? {
        return Err(std::io::Error::other(
            "Process changed during identity inspection; retry",
        ));
    }
    Ok(Some(Identity {
        pid,
        start: initial_start,
    }))
}

/// An unreadable exe is normal for some same-user system services. Exclude
/// only a distinct system command or a recognizable login helper with its
/// expected parent. These are exclusion hints only: a possible app match
/// still needs the exact executable and start identity.
#[cfg(target_os = "linux")]
fn different_system_command(entry: &Path, process: &Path, args: &[&[u8]]) -> std::io::Result<bool> {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let (Some(program), Some(entry_name)) = (args.first(), entry.file_name()) else {
        return Ok(false);
    };
    let command = Path::new(OsStr::from_bytes(program));
    if args
        .iter()
        .any(|arg| Path::new(OsStr::from_bytes(arg)).file_name() == Some(entry_name))
    {
        return Ok(false);
    }
    let comm_bytes = proc_read(&process.join("comm"), 64)?;
    let comm = comm_bytes.strip_suffix(b"\n").unwrap_or(&comm_bytes);
    let app_name = entry_name.as_bytes();
    if matches_comm(app_name, comm) {
        return Ok(false);
    }
    if !command.is_absolute() {
        return login_helper(process, program, comm);
    }
    let Some(name) = command.file_name() else {
        return Ok(false);
    };
    let expected = name.as_bytes();
    if !matches_comm(expected, comm) {
        return Ok(false);
    }
    let Ok(system_path) = command.canonicalize() else {
        return Ok(false);
    };
    if !system_path.starts_with("/usr") {
        return Ok(false);
    }
    let Ok(system_file) = std::fs::metadata(system_path) else {
        return Ok(false);
    };
    if !system_file.is_file() || system_file.uid() != 0 || system_file.mode() & 0o022 != 0 {
        return Ok(false);
    }
    match std::fs::metadata(entry) {
        Ok(app) => Ok((app.dev(), app.ino()) != (system_file.dev(), system_file.ino())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error),
    }
}
#[cfg(target_os = "linux")]
fn python_target(entry: &Path, args: &[&[u8]]) -> std::io::Result<bool> {
    let Some((program, remaining)) = args.split_first() else {
        return Ok(false);
    };
    if !std::str::from_utf8(program).is_ok_and(python) {
        return Ok(false);
    }
    let texts = remaining
        .iter()
        .map(|argument| std::str::from_utf8(argument))
        .collect::<Result<Vec<_>, _>>();
    let script = texts
        .as_ref()
        .ok()
        .and_then(|arguments| script_argument(arguments))
        .map(str::as_bytes);
    let target = entry.as_os_str().as_encoded_bytes();
    if script.is_none() && remaining.contains(&target) {
        return Err(std::io::Error::other(
            "Unrecognized Python options for this app; close it manually",
        ));
    }
    Ok(script == Some(target))
}

#[cfg(target_os = "linux")]
fn matches_comm(name: &[u8], comm: &[u8]) -> bool {
    // Linux stores at most 15 bytes of a command name in task comm.
    comm.len() == name.len().min(15) && name.starts_with(comm)
}

#[cfg(target_os = "linux")]
fn login_helper(process: &Path, program: &[u8], comm: &[u8]) -> std::io::Result<bool> {
    let pam = comm == b"(sd-pam)" && program == comm;
    let ssh = matches!(comm, b"sshd" | b"sshd-session")
        && program
            .strip_prefix(comm)
            .is_some_and(|suffix| suffix.starts_with(b": "));
    if !pam && !ssh {
        return Ok(false);
    }
    let Some(proc_root) = process.parent() else {
        return Ok(false);
    };
    let parent = proc_root.join(linux_stat_field(process, 1)?);
    let parent_comm = proc_read(&parent.join("comm"), 64)?;
    let parent_cmdline = proc_read(&parent.join("cmdline"), 64 * 1024)?;
    if pam {
        return Ok(parent_comm == b"systemd\n"
            && (parent_cmdline.starts_with(b"/usr/lib/systemd/systemd\0--user\0")
                || parent_cmdline.starts_with(b"/lib/systemd/systemd\0--user\0")));
    }
    Ok(std::fs::metadata(parent)?.uid() == 0
        && (parent_comm == b"sshd\n" || parent_comm == b"sshd-session\n")
        && parent_cmdline
            .split(|byte| *byte == 0)
            .next()
            .is_some_and(|title| title.ends_with(b" [priv]")))
}

#[cfg(target_os = "linux")]
fn linux_start(path: &Path) -> std::io::Result<String> {
    linux_stat_field(path, 19)
}
#[cfg(target_os = "linux")]
fn linux_stat_field(path: &Path, index: usize) -> std::io::Result<String> {
    let bytes = proc_read(&path.join("stat"), 16 * 1024)?;
    let record = std::str::from_utf8(&bytes).map_err(std::io::Error::other)?;
    record
        .rsplit_once(')')
        .and_then(|(_, fields)| fields.split_whitespace().nth(index))
        .filter(|start| start.parse::<u64>().is_ok())
        .map(str::to_owned)
        .ok_or_else(|| std::io::Error::other("Invalid process identity"))
}
#[cfg(target_os = "linux")]
fn proc_read(path: &Path, limit: u64) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let sentinel = limit
        .checked_add(1)
        .ok_or_else(|| std::io::Error::other("proc limit overflow"))?;
    let mut bytes = Vec::new();
    let _bytes_read = std::fs::File::open(path)?
        .take(sentinel)
        .read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).map_err(std::io::Error::other)? > limit {
        return Err(std::io::Error::other(
            "Process metadata exceeds inspection bounds",
        ));
    }
    Ok(bytes)
}
#[cfg(target_os = "linux")]
fn process_identity_result(
    result: std::io::Result<Option<Identity>>,
) -> Result<Option<Identity>, String> {
    match result {
        // procfs can report ESRCH instead of ENOENT while a process exits.
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                || error.raw_os_error() == Some(libc::ESRCH) =>
        {
            Ok(None)
        }
        outcome => outcome.map_err(|error| error.to_string()),
    }
}
#[cfg(not(target_os = "linux"))]
fn portable(entry: &Path) -> Result<Vec<Identity>, String> {
    let uid = crate::platform::command::run("/usr/bin/id", &["-u"])?;
    let output = crate::platform::command::run_bounded(
        "/bin/ps",
        &["-u", uid.trim(), "-o", "uid=,pid=,lstart=,comm="],
        1024 * 1024,
    )?;
    let script = entry.to_str().ok_or("Process path must be UTF-8")?;
    let mut found = Vec::new();
    for line in output.lines() {
        let parts: Vec<_> = line.split_whitespace().collect();
        let [
            owner,
            pid_field,
            day,
            month,
            date,
            clock,
            year,
            executable @ ..,
        ] = parts.as_slice()
        else {
            continue;
        };
        if executable.is_empty() || *owner != uid.trim() {
            continue;
        }
        let program = executable.join(" ");
        if program == script {
            found.push(Identity {
                pid: pid_field
                    .parse::<u32>()
                    .map_err(|error| format!("Invalid PID: {error}"))?,
                start: [*day, *month, *date, *clock, *year].join(" "),
            });
            continue;
        }
        if !python(&program) {
            continue;
        }
        let pid = pid_field
            .parse::<u32>()
            .map_err(|error| format!("Invalid PID: {error}"))?;
        let Some(command) = crate::platform::command::process_arguments(pid)? else {
            continue;
        };
        // ps returns flattened arguments, not trusted boundaries. A process
        // which could contain a whitespace-delimited target is ambiguous, but
        // do not reject an unrelated interpreter just because the app lives
        // under a localized Documents directory.
        if script.chars().any(char::is_whitespace) {
            if command.contains(script) {
                return Err("Cannot verify this Python script's whitespace in process arguments; close the app manually".into());
            }
            continue;
        }
        let Some(arguments) = command.trim().strip_prefix(&program) else {
            if command.contains(script) {
                return Err(
                    "Target process changed during inspection; retry after closing it".into(),
                );
            }
            continue;
        };
        let args: Vec<_> = arguments.split_whitespace().collect();
        if script_argument(&args).is_none() && args.contains(&script) {
            return Err("Unrecognized Python options for this app; close it manually".into());
        }
        if script_argument(&args) == Some(script) {
            found.push(Identity {
                pid,
                start: [*day, *month, *date, *clock, *year].join(" "),
            });
        }
    }
    Ok(found)
}
fn script_argument<'a>(args: &[&'a str]) -> Option<&'a str> {
    let mut arguments = args.iter().copied();
    while let Some(arg) = arguments.next() {
        match arg {
            "-u" | "-B" | "-s" | "-E" | "-I" | "-O" | "-OO" => {}
            "--" => return arguments.next(),
            "--check-hash-based-pycs" => {
                if !matches!(arguments.next(), Some("default" | "always" | "never")) {
                    return None;
                }
            }
            option if option.starts_with('-') => return None,
            script => return Some(script),
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "linux")]
    #[test]
    fn unreadable_exe_can_exclude_a_distinct_system_command_only() -> Result<(), String> {
        let scratch = crate::test_support::Scratch::new().map_err(|error| error.to_string())?;
        let process = &scratch.0;
        let app = process.join("app");
        let differs = |args: &[&[u8]]| {
            different_system_command(&app, process, args).map_err(|error| error.to_string())
        };
        std::fs::write(process.join("comm"), b"sleep\n").map_err(|error| error.to_string())?;
        assert!(differs(&[b"/usr/bin/sleep", b"80"])?);
        assert!(!differs(&[b"sleep", b"80"])?);
        assert!(!differs(&[
            b"/usr/bin/sleep",
            app.as_os_str().as_encoded_bytes()
        ])?);
        assert!(!differs(&[app.as_os_str().as_encoded_bytes()])?);
        let same_inode =
            different_system_command(Path::new("/bin/sleep"), process, &[b"/usr/bin/sleep"]);
        assert!(!same_inode.map_err(|error| error.to_string())?);
        std::fs::write(process.join("comm"), b"app\n").map_err(|error| error.to_string())?;
        assert!(!differs(&[b"/usr/bin/sleep", b"80"])?);
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pam_process_title_needs_the_user_service_parent() -> Result<(), String> {
        let scratch = crate::test_support::Scratch::new().map_err(|error| error.to_string())?;
        let parent = scratch.0.join("606");
        let process = scratch.0.join("612");
        for path in [&parent, &process] {
            std::fs::create_dir(path).map_err(|error| error.to_string())?;
        }
        let write = |path: &Path, contents: &[u8]| {
            std::fs::write(path, contents).map_err(|error| error.to_string())
        };
        write(&process.join("comm"), b"(sd-pam)\n")?;
        write(&process.join("stat"), b"612 ((sd-pam)) S 606")?;
        write(&parent.join("comm"), b"systemd\n")?;
        write(
            &parent.join("cmdline"),
            b"/usr/lib/systemd/systemd\0--user\0",
        )?;
        let app = scratch.0.join("app");
        let classify = |args: &[&[u8]]| {
            different_system_command(&app, &process, args).map_err(|error| error.to_string())
        };
        assert!(classify(&[b"(sd-pam)"])?);
        assert!(!classify(&[b"(sd-pam)", b"/path/to/app"])?);
        write(
            &parent.join("cmdline"),
            b"/usr/lib/systemd/systemd\0--system\0",
        )?;
        assert!(!classify(&[b"(sd-pam)"])?);
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn disappeared_processes_do_not_hide_other_scan_errors() -> Result<(), String> {
        let identity = Identity {
            pid: 42,
            start: "verified".into(),
        };
        assert_eq!(
            process_identity_result(Ok(Some(identity.clone())))?,
            Some(identity)
        );
        for code in [libc::ENOENT, libc::ESRCH] {
            assert_eq!(
                process_identity_result(Err(std::io::Error::from_raw_os_error(code)))?,
                None
            );
        }
        for code in [libc::EACCES, libc::EPERM, libc::EIO] {
            let error = std::io::Error::from_raw_os_error(code);
            let message = error.to_string();
            assert_eq!(process_identity_result(Err(error)), Err(message));
        }
        Ok(())
    }
    #[test]
    fn identity_and_timeout_are_conservative() {
        struct Stuck;
        impl Processes for Stuck {
            fn list(&self, _: &Path) -> Result<Vec<Identity>, String> {
                Ok(vec![Identity {
                    pid: 42,
                    start: "later".into(),
                }])
            }
            fn terminate(&self, _: &Path, _: &Identity) -> Result<(), String> {
                Ok(())
            }
        }
        assert!(python("/usr/bin/python3.13"));
        assert!(!python("python-helper"));
        assert_eq!(script_argument(&["-u", "-B", "/app.py"]), Some("/app.py"));
        assert_eq!(script_argument(&["-c", "/app.py"]), None);
        for value in ["default", "always", "never"] {
            assert_eq!(
                script_argument(&["--check-hash-based-pycs", value, "/app.py"]),
                Some("/app.py")
            );
        }
        assert_eq!(script_argument(&["--check-hash-based-pycs"]), None);
        assert_eq!(
            script_argument(&["--check-hash-based-pycs", "/app.py"]),
            None
        );
        assert_eq!(
            script_argument(&["--check-hash-based-pycs", "invalid", "/app.py"]),
            None
        );
        assert_eq!(script_argument(&["--", "-app.py"]), Some("-app.py"));
        assert!(close(&Stuck, Path::new("/app.py"), &[], Duration::ZERO).is_err());
    }
}
