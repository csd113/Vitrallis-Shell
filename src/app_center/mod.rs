//! Native App Center services and screen state, independent of device adapters.
pub mod accounting;
mod cache;
mod discovery;
mod install;
mod layout;
pub mod metadata;
mod native;
mod network;
mod running;
mod runtime;
mod runtime_cleanup;
mod screen;
mod sources;
pub mod storage;
#[cfg(test)]
mod tests;
mod transaction;
mod uninstall;
pub use discovery::integrate;
pub use discovery::refresh_apps;
pub use screen::{Center, Geometry, PageKind, RowState, Target};
static STORAGE_REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub fn storage_revision() -> u64 {
    STORAGE_REVISION.load(Ordering::Relaxed)
}

pub const TILE_ID: &str = "vitrallis-app-center";
use install::Checked;
use sources::Sources;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
};
use storage::Locations;
#[derive(Debug)]
enum Command {
    Check,
    Scan,
    Save(Sources),
    Install(Vec<String>),
    Uninstall(String),
    SelectInstalled(String),
    Answer(u64, bool),
}
#[derive(Debug)]
enum Update {
    Sources(Sources),
    Progress(String),
    Rows(Vec<Row>),
    Row(Box<Row>),
    Confirm(u64, String),
    Done(Result<String, String>, bool),
    SelectedInstalled(String),
}
#[derive(Debug)]
struct Worker {
    send: Sender<Command>,
    receive: Receiver<Update>,
    cancelled: Arc<AtomicBool>,
}
impl Worker {
    fn start() -> Result<Self, String> {
        let loc = Locations::current()?;
        let (send, commands) = mpsc::channel();
        let (updates, receive) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancelled = Arc::clone(&cancelled);
        // The service exits when its command sender is dropped; installs observe
        // cancellation before commit and finish any transaction already begun.
        let _worker = thread::Builder::new()
            .name("app-center".into())
            .spawn(move || service(&loc, &commands, &updates, &worker_cancelled, &network::Curl))
            .map_err(|e| e.to_string())?;
        Ok(Self {
            send,
            receive,
            cancelled,
        })
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}
/// Informational updates may outlive a closed screen. Log delivery failure and
/// let any in-progress commit finish; interactive confirmations and download
/// progress remain fallible so disconnects stop work before the commit boundary.
fn notify(updates: &Sender<Update>, update: Update) {
    if let Err(error) = updates.send(update) {
        eprintln!("level=debug event=app_center_update_disconnected message={error}");
    }
}
fn service(
    loc: &Locations,
    commands: &Receiver<Command>,
    updates: &Sender<Update>,
    cancelled: &AtomicBool,
    fetch: &impl network::Fetch,
) {
    let mut rows = Vec::new();
    let initial = Sources::load(&loc.sources);
    let mut expected_sources = initial.as_ref().ok().cloned();
    if let Ok(sources) = &initial {
        rows = cache::load(loc, sources);
        notify(updates, Update::Sources(sources.clone()));
        notify(updates, Update::Rows(rows.iter().map(Row::from).collect()));
    }
    notify(
        updates,
        Update::Done(initial.map(|_| initial_message(&rows).into()), false),
    );
    while let Ok(command) = commands.recv() {
        let mut changed = false;
        let mut selected_installed = None;
        let mut success = String::from(match &command {
            Command::Save(_) => "Sources saved. Refresh to load available apps",
            Command::Uninstall(_) => "App uninstalled. Other data kept; removed files backed up.",
            Command::Install(_) => "Complete. The installed version is ready to open.",
            Command::Check
            | Command::Scan
            | Command::SelectInstalled(_)
            | Command::Answer(_, _) => "Ready. Select an app to continue.",
        });
        let result = (|| {
            match command {
                Command::Check => {
                    let (sources, message) = refresh_catalog(loc, fetch, &mut rows, updates)?;
                    expected_sources = Some(sources);
                    success = message;
                }
                Command::Scan => {
                    let _lock = storage::Lock::take(&loc.state)?;
                    scan_local(loc, &mut rows, updates)?;
                    changed = true;
                    success = "Installed apps checked".into();
                }
                Command::SelectInstalled(id) => {
                    let _lock = storage::Lock::take(&loc.state)?;
                    selected_installed = Some(select_installed(loc, &id, &mut rows, updates)?);
                }
                Command::Save(sources) => {
                    let _lock = storage::Lock::take(&loc.state)?;
                    if Some(Sources::load(&loc.sources)?) != expected_sources {
                        return Err("Source settings changed; Refresh before editing".into());
                    }
                    sources.save(&loc.sources)?;
                    expected_sources = Some(sources.clone());
                    rows.retain(|r| sources.catalogs.contains(&r.package.origin));
                    for row in &mut rows {
                        refresh_local(loc, &sources, row);
                    }
                    notify(updates, Update::Sources(sources));
                    notify(updates, Update::Rows(rows.iter().map(Row::from).collect()));
                }
                Command::Install(keys) => {
                    let (attempted, result) =
                        install_keys(loc, keys, &mut rows, commands, updates, cancelled, fetch);
                    changed = attempted;
                    result?;
                }
                Command::Uninstall(key) => {
                    let _lock = storage::Lock::take(&loc.state)?;
                    let row = rows
                        .iter_mut()
                        .find(|r| r.package.key() == key)
                        .ok_or("Check is no longer valid")?;
                    notify(
                        updates,
                        Update::Progress(format!("Uninstalling {}", row.package.name)),
                    );
                    let result = uninstall_row(loc, row);
                    changed = true;
                    refresh_after_uninstall(loc, row);
                    notify(updates, Update::Row(Box::new(Row::from(&*row))));
                    result?;
                }
                Command::Answer(_, _) => {
                    return Err("No running-app confirmation is pending".into());
                }
            }
            Ok(())
        })();
        finish_storage_operation(updates, result.map(|()| success), changed);
        if let Some(key) = selected_installed {
            notify(updates, Update::SelectedInstalled(key));
        }
    }
}
fn uninstall_row(loc: &Locations, row: &Checked) -> Result<(), String> {
    // The advertised source can change after installation. Only the local
    // receipt may authorize removal, even from a catalog row.
    let local = uninstall::local_package(loc, &row.package.id)?;
    if local.origin != row.package.origin {
        return Err("Select the installed publisher before uninstalling".into());
    }
    uninstall::uninstall(loc, &local)
}
fn install_keys(
    loc: &Locations,
    keys: Vec<String>,
    rows: &mut [Checked],
    commands: &Receiver<Command>,
    updates: &Sender<Update>,
    cancelled: &AtomicBool,
    fetch: &impl network::Fetch,
) -> (bool, Result<(), String>) {
    let mut attempted = false;
    let result = (|| {
        {
            // Fail fast on an active storage operation; download and prompt stay unlocked.
            let _probe = storage::Lock::take(&loc.state)?;
        }
        let sources = Sources::load(&loc.sources)?;
        let mut errors = Vec::new();
        for key in keys {
            let Some(row) = rows.iter_mut().find(|r| r.package.key() == key) else {
                errors.push("App selection is no longer available; Refresh the catalog".into());
                continue;
            };
            attempted = true;
            let result = install_one(loc, &sources, row, commands, updates, cancelled, fetch);
            if let Err(e) = result {
                errors.push(format!("{}: {e}", row.package.name));
            }
            refresh_local(loc, &sources, row);
            notify(updates, Update::Row(Box::new(Row::from(&*row))));
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    })();
    (attempted, result)
}

fn finish_storage_operation(
    updates: &Sender<Update>,
    result: Result<String, String>,
    changed: bool,
) {
    if let Err(error) = &result {
        eprintln!("level=warn event=app_center_operation error={error:?}");
    }
    if changed {
        let _previous_revision = STORAGE_REVISION.fetch_add(1, Ordering::Relaxed);
    }
    notify(updates, Update::Done(result, changed));
}

fn scan_local(
    loc: &Locations,
    rows: &mut [Checked],
    updates: &Sender<Update>,
) -> Result<(), String> {
    let sources = Sources::load(&loc.sources)?;
    for row in rows {
        refresh_local(loc, &sources, row);
        notify(updates, Update::Row(Box::new(Row::from(&*row))));
    }
    Ok(())
}

fn refresh_after_uninstall(loc: &Locations, row: &mut Checked) {
    if !row.package.installable {
        row.installed = install::label(loc, &row.package).unwrap_or_else(|_| "unavailable".into());
        row.ready = false;
        row.status = if row.installed == "not installed" {
            "Not installed"
        } else {
            "Installed locally"
        }
        .into();
        return;
    }
    match Sources::load(&loc.sources) {
        Ok(sources) => refresh_local(loc, &sources, row),
        Err(error) => {
            // Source configuration does not own installed files. Keep local
            // state accurate even when unrelated repository settings are broken.
            row.installed =
                install::label(loc, &row.package).unwrap_or_else(|_| "unavailable".into());
            row.ready = false;
            row.status = error;
        }
    }
}
fn select_installed(
    loc: &Locations,
    id: &str,
    rows: &mut Vec<Checked>,
    updates: &Sender<Update>,
) -> Result<String, String> {
    let package = uninstall::local_package(loc, id)?;
    let key = package.key();
    if rows.iter().any(|row| row.package.key() == key) {
        return Ok(key);
    }
    rows.push(Checked {
        installed: package.version.to_string(),
        status: "Installed locally".into(),
        ready: false,
        package,
    });
    notify(updates, Update::Rows(rows.iter().map(Row::from).collect()));
    Ok(key)
}
const fn initial_message(rows: &[Checked]) -> &'static str {
    if rows.is_empty() {
        "Refresh to load available apps"
    } else {
        "Saved catalog ready. Refresh to check for new releases."
    }
}
fn refresh_catalog(
    loc: &Locations,
    fetch: &impl network::Fetch,
    rows: &mut Vec<Checked>,
    updates: &Sender<Update>,
) -> Result<(Sources, String), String> {
    {
        // Fail fast when another storage operation is active; the fetch itself
        // is unlocked and this probe is released before it starts.
        let _probe = storage::Lock::take(&loc.state)?;
    }
    let sources = Sources::load(&loc.sources)?;
    notify(updates, Update::Sources(sources.clone()));
    let fetched = cache::fetch_documents(loc, &sources, fetch, |s| {
        notify(updates, Update::Progress(s));
    });
    let _lock = storage::Lock::take(&loc.state)?;
    if Sources::load(&loc.sources)? != sources {
        return Err("Source settings changed; Refresh again".into());
    }
    *rows = cache::store_documents(loc, &sources, fetched, rows);
    let success = if rows.iter().any(|row| row.package.entry.is_empty()) {
        "Refresh incomplete. Cached apps kept; see error entries.".into()
    } else if rows.is_empty() {
        "Refresh finished: repositories contain no apps".into()
    } else {
        format!("Refresh complete: {} entries. Select an app.", rows.len())
    };
    notify(updates, Update::Rows(rows.iter().map(Row::from).collect()));
    Ok((sources, success))
}
fn install_one(
    loc: &Locations,
    sources: &Sources,
    row: &Checked,
    commands: &Receiver<Command>,
    updates: &Sender<Update>,
    cancelled: &AtomicBool,
    fetch: &impl network::Fetch,
) -> Result<(), String> {
    use running::Processes;
    // Phase A: cheap snapshot checks against the caller's view, unlocked.
    cancellation(cancelled)?;
    if !sources.catalogs.contains(&row.package.origin)
        || !sources.trusted(&row.package.origin, &row.package.repository)
    {
        return Err("Source removed or approval revoked; check again".into());
    }
    if !row.ready {
        return Err("No available update".into());
    }
    // Phase B: interactive running-app handling, unlocked.
    let (entry, inspector) = uninstall::installed_process(&loc.root(&row.package), &row.package)?;
    let processes = inspector.list(&entry)?;
    if !processes.is_empty() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static PROMPT: AtomicU64 = AtomicU64::new(1);
        let id = PROMPT.fetch_add(1, Ordering::Relaxed);
        updates
            .send(Update::Confirm(
                id,
                format!(
                    "Close and update? Unsaved work may be lost. App: {}",
                    row.package.name
                ),
            ))
            .map_err(|e| e.to_string())?;
        let now = std::time::Instant::now();
        let deadline = now
            .checked_add(std::time::Duration::from_secs(120))
            .ok_or("Confirmation deadline overflow")?;
        loop {
            match commands
                .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
            {
                Ok(Command::Answer(token, true)) if token == id => {
                    running::close(
                        &inspector,
                        &entry,
                        &processes,
                        std::time::Duration::from_secs(8),
                    )?;
                    break;
                }
                Ok(Command::Answer(token, _)) if token != id => (),
                _ => return Err("Cancelled; app left running".into()),
            }
        }
    }
    if !inspector.list(&entry)?.is_empty() {
        return Err("App started again; update skipped".into());
    }
    // Phase C: bundle download, unlocked and cancellable.
    let mut progress = |s: String| -> Result<(), String> {
        cancellation(cancelled)?;
        updates.send(Update::Progress(s)).map_err(|e| e.to_string())
    };
    let bundle = network::download(fetch, &row.package, &mut progress)?;
    cancellation(cancelled)?;
    progress(format!("Verifying {}", row.package.name))?;
    progress(match row.package.runtime {
        metadata::RuntimeKind::Python => format!(
            "Checking/installing Python dependencies for {}",
            row.package.name
        ),
        metadata::RuntimeKind::Rust(_) => format!(
            "Checking native binary compatibility for {}",
            row.package.name
        ),
    })?;
    // Phase D: reacquire and revalidate, then prepare and commit under the lock.
    let _lock = storage::Lock::take(&loc.state)?;
    let current_sources = Sources::load(&loc.sources)?;
    if !current_sources.catalogs.contains(&row.package.origin)
        || !current_sources.trusted(&row.package.origin, &row.package.repository)
    {
        return Err("Source removed or approval revoked; check again".into());
    }
    let checked = install::check(loc, row.package.clone())?;
    if !checked.ready {
        return Err("No available update".into());
    }
    let (current_entry, current_inspector) =
        uninstall::installed_process(&loc.root(&row.package), &row.package)?;
    if !current_inspector.list(&current_entry)?.is_empty() {
        return Err("App started again; update skipped".into());
    }
    let planned =
        install::prepare_with_modes(loc, row.package.clone(), bundle.files, &bundle.modes)?;
    if !current_inspector.list(&current_entry)?.is_empty() {
        return Err("App started again; update skipped".into());
    }
    cancellation(cancelled)?;
    // Once commit begins, let the transaction finish or roll back without interruption.
    notify(
        updates,
        Update::Progress(format!(
            "Installing {}: {}",
            row.package.name, planned.status
        )),
    );
    install::install(loc, &planned).map_err(|e| format!("Installation failed: {e}"))
}
fn cancellation(cancelled: &AtomicBool) -> Result<(), String> {
    if cancelled.load(Ordering::Relaxed) {
        Err("Cancelled before installation".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
fn check_all(
    loc: &Locations,
    sources: &Sources,
    fetch: &impl network::Fetch,
    mut progress: impl FnMut(String),
) -> Vec<Checked> {
    let mut rows = Vec::new();
    for origin in &sources.catalogs {
        progress(format!("Checking {}", origin.as_str()));
        match network::catalog(fetch, origin) {
            Err(error) => {
                // Keep a non-installable source diagnostic row alongside successful origins.
                rows.push(source_error(origin, &error));
            }
            Ok(packages) => {
                for package in packages {
                    let installed = install::label(loc, &package).unwrap_or_else(|e| e);
                    let result = (|| {
                        if !package.installable {
                            return Err(format!("Disabled: {}", package.notes));
                        }
                        if !sources.trusted(origin, &package.repository) {
                            return Err(format!(
                                "Approval required for source {}",
                                package.repository.as_str()
                            ));
                        }
                        install::check(loc, package.clone())
                    })();
                    rows.push(result.unwrap_or_else(|status| Checked {
                        package,
                        installed,
                        status,
                        ready: false,
                    }));
                }
            }
        }
    }
    rows
}
fn refresh_local(loc: &Locations, sources: &Sources, row: &mut Checked) {
    if row.package.entry.is_empty() {
        return;
    }
    let result = if !row.package.installable {
        Err(format!("Unavailable: {}", row.package.notes))
    } else if !sources.trusted(&row.package.origin, &row.package.repository) {
        Err(format!(
            "Approval required for source {}",
            row.package.repository.as_str()
        ))
    } else {
        install::check(loc, row.package.clone())
    };
    match result {
        Ok(checked) => *row = checked,
        Err(error) => {
            row.installed =
                install::label(loc, &row.package).unwrap_or_else(|_| "unavailable".into());
            row.ready = false;
            row.status = error;
        }
    }
}
fn source_error(origin: &sources::Repository, error: &str) -> Checked {
    Checked {
        package: metadata::Package {
            runtime: metadata::RuntimeKind::Python,
            origin: origin.clone(),
            repository: origin.clone(),
            id: "io.vitrallis.sourceerror".into(),
            name: format!("Source: {}", origin.as_str()),
            description: "Repository unavailable".into(),
            changelog: None,
            icon: None,
            version: metadata::Version::zero(),
            entry: String::new(),
            permissions: serde_json::Value::Null,
            installable: false,
            notes: String::new(),
            commit: String::new(),
            directory: String::new(),
            files: vec![],
        },
        installed: "unavailable".into(),
        status: error.into(),
        ready: false,
    }
}

#[derive(Debug)]
struct Row {
    package: metadata::Package,
    installed: String,
    status: String,
    ready: bool,
    download_size: usize,
}
impl From<&Checked> for Row {
    fn from(c: &Checked) -> Self {
        let package = c.package.display_metadata();
        Self {
            package,
            installed: c.installed.clone(),
            status: c.status.clone(),
            ready: c.ready,
            download_size: c.package.files.iter().map(|f| f.size).sum(),
        }
    }
}

impl Row {
    fn can_uninstall(&self) -> bool {
        !self.package.entry.is_empty()
            && !matches!(self.installed.as_str(), "not installed" | "unavailable")
    }
    fn update_available(&self) -> bool {
        self.package.installable
            && metadata::version(&self.installed)
                .is_ok_and(|installed| self.package.version > installed)
    }
}

#[cfg(test)]
mod native_tests;
