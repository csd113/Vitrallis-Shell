//! Shell-only self-update orchestration. No app discovery, configuration or manifests.
pub mod bundle;
pub mod handoff;
mod release;
mod transport;

use crate::platform::update::{Relaunch, Target};
use release::Release;
use semver::Version;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read, Seek, SeekFrom, Write},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};
use transport::{Curl, Transport};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Version shown in the settings summary. Keep fixture labels stable across releases.
pub const fn settings_display_version() -> &'static str {
    #[cfg(test)]
    {
        "0.1.0-beta4.1"
    }
    #[cfg(not(test))]
    {
        VERSION
    }
}

#[derive(Debug, Default)]
pub enum State {
    #[default]
    Idle,
    Checking,
    Current,
    InstallerRequired(Version),
    Available(Release),
    Downloading {
        received: u64,
        total: u64,
    },
    Installing,
    Installed {
        version: Version,
        durable: bool,
        relaunch: Relaunch,
    },
    Restoring,
    Restored {
        version: Option<Version>,
        durable: bool,
        relaunch: Relaunch,
    },
    Failed(String),
}
impl State {
    pub const fn busy(&self) -> bool {
        matches!(
            self,
            Self::Checking
                | Self::Downloading {
                    received: _,
                    total: _
                }
                | Self::Installing
                | Self::Restoring
        )
    }
    pub fn detail(&self) -> String {
        match self {
            Self::Idle => "Check the official shell releases".into(),
            Self::Checking => "Checking GitHub for shell updates...".into(),
            Self::Current => "Vitrallis is up to date.".into(),
            Self::InstallerRequired(version) => format!(
                "Version {version} needs a PocketCHIP installer.\n\
                 Keep this build installed. Open the release notes at\n\
                 github.com/csd113/Vitrallis-Shell/releases\n\
                 Follow the PocketCHIP upgrade steps for {version}."
            ),
            Self::Available(release) => format!(
                "New version available: {}\nDownload size: {} MB",
                release.version,
                megabytes(release.binary.size)
            ),
            Self::Downloading { received, total } => format!(
                "Downloading shell update: {}%\n{} / {} MB",
                received
                    .saturating_mul(100)
                    .checked_div(*total)
                    .unwrap_or(0)
                    .min(100),
                megabytes(*received),
                megabytes(*total)
            ),
            Self::Installing => "Verifying and installing shell update...".into(),
            Self::Installed {
                version,
                durable: true,
                relaunch: _,
            } => format!("Shell updated to {version}. Relaunch required."),
            Self::Installed {
                durable: false,
                version: _,
                relaunch: _,
            } => "Shell replaced; disk sync failed. Backup retained.".into(),
            Self::Restoring => "Verifying and restoring the previous shell build...".into(),
            Self::Restored {
                version: Some(version),
                durable: true,
                relaunch: _,
            } => format!("Restored Vitrallis Shell {version}. Relaunch required."),
            Self::Restored {
                version: None,
                durable: true,
                relaunch: _,
            } => "Previous shell build restored. Relaunch required.".into(),
            Self::Restored {
                durable: false,
                version: _,
                relaunch: _,
            } => "Previous shell build restored; disk sync failed. Relaunch required.".into(),
            Self::Failed(error) => error.clone(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Pending {
    Restore,
    Handoff,
}

#[derive(Debug, Default)]
pub struct Updater {
    pub state: State,
    /// Set by the UI when the running installation retains a usable previous
    /// generation; gates the visible Restore control only.
    pub restore_available: bool,
    result: Option<Receiver<State>>,
    relaunch_requested: bool,
    relaunch_error: Option<String>,
    pub pending: Option<Pending>,
    restore_error: Option<String>,
    progress: Arc<Mutex<Option<State>>>,
}
impl Updater {
    pub fn detail(&self) -> String {
        // A busy update state carries the live diagnostic; a blocked-action
        // message stands in whenever no worker is running (including after a
        // failed update, where the Restore control is still offered).
        let transient = !self.state.busy();
        let mut detail = self
            .relaunch_error
            .clone()
            .or_else(|| self.restore_error.clone().filter(|_| transient))
            .unwrap_or_else(|| self.state.detail());
        if let Some(notice) = crate::platform::linux_handheld::gpu_setup_notice() {
            detail.push('\n');
            detail.push_str(notice);
        }
        detail
    }
    pub const fn request_relaunch(&mut self) {
        if matches!(
            self.state,
            State::Installed {
                version: _,
                durable: _,
                relaunch: _
            } | State::Restored {
                version: _,
                durable: _,
                relaunch: _
            }
        ) {
            self.relaunch_requested = true;
        }
    }
    pub const fn relaunch_pending(&self) -> bool {
        self.relaunch_requested
    }
    pub fn relaunch_if_requested(
        &mut self,
        blocked: bool,
        prepare: impl FnOnce() -> Result<bool, String>,
    ) -> bool {
        self.relaunch_with(blocked, prepare, Relaunch::execute)
    }
    fn relaunch_with(
        &mut self,
        blocked: bool,
        prepare: impl FnOnce() -> Result<bool, String>,
        execute: impl FnOnce(&Relaunch) -> Result<(), String>,
    ) -> bool {
        if !std::mem::take(&mut self.relaunch_requested) {
            return false;
        }
        let (State::Installed {
            relaunch,
            version: _,
            durable: _,
        }
        | State::Restored {
            relaunch,
            version: _,
            durable: _,
        }) = &self.state
        else {
            return false;
        };
        let result = if blocked {
            Err("Close running apps and wait for operations to finish, then select Relaunch Shell again".into())
        } else {
            match prepare() {
                Ok(true) => execute(relaunch),
                Ok(false) => {
                    self.relaunch_requested = true;
                    let message = "Finishing system operations before relaunch...";
                    let changed = self.relaunch_error.as_deref() != Some(message);
                    self.relaunch_error = Some(message.into());
                    return changed;
                }
                Err(error) => Err(error),
            }
        };
        self.relaunch_error = result.err();
        true
    }
    /// Ask for the retained previous generation to be activated. The main loop
    /// decides whether running apps or operations block the switch.
    pub fn request_restore(&mut self) {
        if matches!(
            self.state,
            State::Idle
                | State::Current
                | State::InstallerRequired(_)
                | State::Available(_)
                | State::Failed(_)
        ) {
            self.restore_error = None;
            self.pending = Some(Pending::Restore);
        }
    }
    pub fn restore_if_requested(&mut self, blocked: bool) -> bool {
        if self.pending != Some(Pending::Restore) {
            return false;
        }
        self.pending = None;
        if blocked {
            self.restore_error = Some(
                "Close running apps and finish App Center operations, then select Restore again"
                    .into(),
            );
        } else {
            self.restore();
        }
        true
    }
    fn restore(&mut self) {
        self.begin_restore(|_| restore());
    }
    #[cfg(test)]
    fn restore_with(&mut self, work: impl FnOnce() -> State + Send + 'static) {
        self.begin_restore(|_| work());
    }
    fn begin_restore(
        &mut self,
        work: impl FnOnce(&Mutex<Option<State>>) -> State + Send + 'static,
    ) {
        if self.state.busy()
            || matches!(
                self.state,
                State::Installed {
                    version: _,
                    durable: _,
                    relaunch: _
                } | State::Restored {
                    version: _,
                    durable: _,
                    relaunch: _
                }
            )
        {
            return;
        }
        self.restore_error = None;
        self.start(State::Restoring, work);
    }
    pub fn start_handoff(&mut self, blocked: bool) -> bool {
        if self.pending != Some(Pending::Handoff) || !handoff::enabled() || self.state.busy() {
            return false;
        }
        self.pending = None;
        if blocked {
            self.state = State::Failed("Close apps and finish App Center work first.".into());
        } else {
            self.start(State::Installing, |_| {
                handoff::launch().map_or_else(State::Failed, |()| State::Idle)
            });
        }
        true
    }
    pub fn check(&mut self) {
        if self.state.busy()
            || matches!(
                self.state,
                State::Installed {
                    version: _,
                    durable: _,
                    relaunch: _
                } | State::Restored {
                    version: _,
                    durable: _,
                    relaunch: _
                }
            )
        {
            return;
        }
        self.start(State::Checking, |_| {
            check(&Curl, VERSION, Target::current)
                .unwrap_or_else(|error| State::Failed(format!("Update check failed: {error}")))
        });
    }
    pub fn install(&mut self) {
        let State::Available(release) = &self.state else {
            return;
        };
        let selected_release = release.clone();
        self.start(
            State::Downloading {
                received: 0,
                total: selected_release.binary.size,
            },
            move |progress| {
                install(&Curl, &selected_release, &mut |state| {
                    // Replace the previous sample so the UI always reads the latest byte count.
                    if let Ok(mut latest) = progress.lock() {
                        *latest = Some(state);
                    }
                })
                .map_or_else(
                    |error| State::Failed(format!("Update failed: {error}")),
                    |(durable, relaunch)| State::Installed {
                        version: selected_release.version,
                        durable,
                        relaunch,
                    },
                )
            },
        );
    }
    fn start(
        &mut self,
        state: State,
        work: impl FnOnce(&Mutex<Option<State>>) -> State + Send + 'static,
    ) {
        // Any new worker action supersedes a blocked-restore diagnostic.
        self.restore_error = None;
        let (send, receive) = mpsc::sync_channel(1);
        self.progress = Arc::default();
        let progress = Arc::clone(&self.progress);
        match thread::Builder::new()
            .name("shell-update".into())
            .spawn(move || {
                let result = work(&progress);
                if send.send(result).is_err() {
                    eprintln!("level=debug event=shell_update_screen_closed");
                }
            }) {
            Ok(_) => {
                self.state = state;
                self.result = Some(receive);
            }
            Err(error) => {
                self.state = State::Failed(format!("Cannot start shell updater: {error}"));
            }
        }
    }
    pub fn poll(&mut self) -> bool {
        let Some(receiver) = &self.result else {
            return false;
        };
        self.state = match receiver.try_recv() {
            Ok(state) => state,
            Err(TryRecvError::Empty) => {
                let Ok(mut latest) = self.progress.lock() else {
                    return false;
                };
                let Some(state) = latest.take() else {
                    return false;
                };
                state
            }
            Err(TryRecvError::Disconnected) => {
                State::Failed("Shell update worker stopped; check again".into())
            }
        };
        if let State::Failed(error) = &self.state {
            eprintln!("level=warning event=shell_update_failed message={error:?}");
        }
        if !self.state.busy() {
            self.result = None;
        }
        true
    }
}

fn check(
    transport: &impl Transport,
    installed_version: &str,
    target: impl FnOnce() -> Result<Target, String>,
) -> Result<State, String> {
    let current = Version::parse(installed_version)
        .map_err(|error| format!("Installed build has an invalid version: {error}"))?;
    let mut releases = Vec::new();
    // GitHub's /latest can designate a lower maintenance release. Inspect all
    // pages, with an explicit cap; never claim current after a partial listing.
    for page in 1_i32..=10_i32 {
        let mut bytes = Vec::new();
        transport.fetch(
            &format!("{}?per_page=100&page={page}", release::API),
            2 * 1024 * 1024,
            &mut bytes,
        )?;
        let values: Vec<Value> = serde_json::from_slice(&bytes)
            .map_err(|error| format!("GitHub returned malformed release metadata: {error}"))?;
        let complete = values.len() < 100;
        releases.extend(values);
        if complete {
            let (latest, version) = release::latest(&releases, &current)?;
            if version.cmp_precedence(&current).is_le() {
                return Ok(State::Current);
            }
            let available = version.to_string();
            return target()
                .and_then(|selected_target| {
                    let name = selected_target.artifact();
                    if release::requires_installer(latest, &name)? {
                        return Ok(State::InstallerRequired(version));
                    }
                    release::select(latest, version, name).map(State::Available)
                })
                .map_err(|error| format!("Version {available} available; {error}"));
        }
    }
    Err("Too many release pages; cannot determine the newest version safely".into())
}

#[cfg(unix)]
fn restore() -> State {
    crate::platform::update::Installation::current()
        .and_then(|installation| installation.rollback())
        .map_or_else(
            |error| State::Failed(format!("Restore failed: {error}")),
            |restored| State::Restored {
                version: restored.version,
                durable: restored.durable,
                relaunch: restored.relaunch,
            },
        )
}
#[cfg(not(unix))]
fn restore() -> State {
    State::Failed("Restore failed: unsupported on this operating system".into())
}

#[cfg(unix)]
fn install(
    transport: &impl Transport,
    release: &Release,
    progress: &mut dyn FnMut(State),
) -> Result<(bool, Relaunch), String> {
    let target = Target::current()?;
    if target.artifact() != release.name {
        return Err("Update platform changed; check again".into());
    }
    let mut installation = crate::platform::update::Installation::current()
        .map_err(|error| format!("Cannot stage Vitrallis update: {error}"))?;
    let mut file = installation.payload()?;
    let sha256 = download(transport, release, &mut file, progress)?;
    let _rewound_offset = file.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    installation.ready(file, &release.version, target, sha256)?;
    let durable = installation.commit()?;
    Ok((durable, installation.relaunch_target()?))
}
#[cfg(not(unix))]
fn install(
    _transport: &impl Transport,
    _release: &Release,
    _progress: &mut dyn FnMut(State),
) -> Result<(bool, Relaunch), String> {
    Err("Shell installation is unsupported on this operating system".into())
}

fn download(
    transport: &impl Transport,
    release: &Release,
    file: &mut std::fs::File,
    progress: &mut dyn FnMut(State),
) -> Result<[u8; 32], String> {
    let mut expected = release.binary.digest.clone();
    if let Some(asset) = &release.checksum {
        let mut bytes = Vec::new();
        transport.fetch(&asset.url, asset.size, &mut bytes)?;
        verify_bytes(&bytes, asset)?;
        let checksum = release::checksum(&bytes, &release.name)?;
        if expected.as_ref().is_some_and(|digest| *digest != checksum) {
            return Err("Release checksums disagree; install refused".into());
        }
        expected = Some(checksum);
    }
    let expected_digest = expected.ok_or("No checksum available; install refused")?;
    transport.fetch(
        &release.binary.url,
        release.binary.size,
        &mut DownloadWriter {
            output: file,
            received: 0,
            total: release.binary.size,
            progress,
        },
    )?;
    if file.metadata().map_err(|e| e.to_string())?.len() != release.binary.size {
        return Err("Shell download is incomplete".into());
    }
    progress(State::Installing);
    let _rewound_offset = file.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let mut buffer = [0; 16384];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|e| format!("Verify download: {e}"))?;
        if count == 0 {
            break;
        }
        hash.update(
            buffer
                .get(..count)
                .ok_or("Invalid shell verification read length")?,
        );
    }
    let digest: [u8; 32] = hash.finalize().into();
    if hex_digest(&digest) != expected_digest {
        return Err("Shell SHA-256 verification failed; install refused".into());
    }
    Ok(digest)
}
fn verify_bytes(bytes: &[u8], asset: &release::Asset) -> Result<(), String> {
    if u64::try_from(bytes.len()).map_err(|error| format!("Checksum byte count: {error}"))?
        != asset.size
    {
        return Err("Checksum download is incomplete".into());
    }
    if asset
        .digest
        .as_ref()
        .is_some_and(|digest| *digest != hex_digest(&Sha256::digest(bytes)))
    {
        return Err("Checksum file verification failed".into());
    }
    Ok(())
}

fn hex_digest(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| {
            [byte >> 4_i32, byte & 15].map(|nibble| {
                char::from(if nibble < 10 {
                    b'0'.saturating_add(nibble)
                } else {
                    b'a'.saturating_add(nibble.saturating_sub(10))
                })
            })
        })
        .collect()
}

// Decimal megabytes, rounded to two places without floating-point conversions.
fn megabytes(bytes: u64) -> String {
    let hundredths = bytes.saturating_add(5_000) / 10_000;
    format!("{}.{:02}", hundredths / 100, hundredths % 100)
}

struct DownloadWriter<'a> {
    output: &'a mut dyn Write,
    received: u64,
    total: u64,
    progress: &'a mut dyn FnMut(State),
}
impl Write for DownloadWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let length = u64::try_from(bytes.len()).map_err(io::Error::other)?;
        let available = self
            .total
            .checked_sub(self.received)
            .ok_or_else(|| io::Error::other("download length exceeds expected size"))?;
        if length > available {
            return Err(io::Error::other("download exceeds expected size"));
        }
        let count = self.output.write(bytes)?;
        self.received = self
            .received
            .checked_add(u64::try_from(count).map_err(io::Error::other)?)
            .filter(|received| *received <= self.total)
            .ok_or_else(|| io::Error::other("download byte count overflow"))?;
        if count != 0 {
            (self.progress)(State::Downloading {
                received: self.received,
                total: self.total,
            });
        }
        Ok(count)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.output.flush()
    }
}

#[cfg(test)]
pub mod tests;
