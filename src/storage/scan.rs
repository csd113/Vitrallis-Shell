//! Bounded streaming traversal of explicitly owned roots, never the whole disk.
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::{
    collections::BTreeSet,
    fs::{self, Metadata},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

const MAX_ENTRIES: usize = 200_000;
const MAX_DEPTH: usize = 64;
const ROOT_ENTRIES: usize = 32_000;
const ROOT_TIME: Duration = Duration::from_secs(3);
const APP_ENTRIES: usize = 140_000;
const APP_TIME: Duration = Duration::from_secs(12);
const LIMIT: &str = "Scan limit reached; Refresh to retry";
const MAX_TIME: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Size {
    pub bytes: u64,
    pub incomplete: bool,
    pub issue: Option<String>,
}
impl Size {
    pub fn failed(error: impl std::fmt::Display) -> Self {
        let mut size = Self::default();
        size.fail(error);
        size
    }

    pub fn fail(&mut self, error: impl std::fmt::Display) {
        self.incomplete = true;
        if self.issue.is_none() {
            self.issue = Some(error.to_string());
        }
    }
    pub fn add(&mut self, other: &Self) {
        self.bytes = self.bytes.saturating_add(other.bytes);
        if other.incomplete {
            self.fail(other.issue.as_deref().unwrap_or("Some files unavailable"));
        }
    }
    pub fn reason(&self) -> &str {
        let issue = self.issue.as_deref().unwrap_or("");
        if issue.contains("ermission denied") || issue.contains("peration not permitted") {
            "No access"
        } else if issue.contains("Symlinked") {
            "Link skipped"
        } else if issue.contains("mount skipped") {
            "Mount skipped"
        } else if issue.contains("limit reached") {
            "Scan limit"
        } else if issue.contains("receipt") {
            "No valid receipt"
        } else if issue.contains("changed") {
            "Files changed"
        } else {
            "Read failed"
        }
    }

    pub fn label(&self) -> String {
        if self.incomplete && self.bytes == 0 {
            "Unavailable".into()
        } else {
            format!(
                "{}{}",
                if self.incomplete { ">= " } else { "" },
                super::format_bytes(self.bytes)
            )
        }
    }
}

pub struct Scanner<'a> {
    cancel: &'a AtomicBool,
    started: Instant,
    entries: usize,
    root_device: Option<u64>,
    pub root_bytes: u64,
    roots: BTreeSet<PathBuf>,
    entry_limit: usize,
    time_limit: Duration,
    root_start: Instant,
    root_end: usize,
    // Only multiply-linked files need identities retained; memory is bounded by MAX_ENTRIES.
    links: BTreeSet<(u64, u64)>,
}
impl<'a> Scanner<'a> {
    pub fn new(cancel: &'a AtomicBool) -> Self {
        Self {
            cancel,
            started: Instant::now(),
            entries: 0,
            root_device: fs::metadata("/").ok().map(|m| identity(&m).0),
            root_bytes: 0,
            roots: BTreeSet::new(),
            entry_limit: MAX_ENTRIES,
            time_limit: MAX_TIME,
            root_start: Instant::now(),
            root_end: MAX_ENTRIES,
            links: BTreeSet::new(),
        }
    }
    pub const fn app_phase(&mut self) {
        self.entry_limit = APP_ENTRIES;
        self.time_limit = APP_TIME;
    }

    pub const fn category_phase(&mut self) {
        self.entry_limit = MAX_ENTRIES;
        self.time_limit = MAX_TIME;
    }

    pub fn stopped(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
            || self.entries >= self.entry_limit
            || self.started.elapsed() >= self.time_limit
    }
    fn root_stopped(&self) -> bool {
        self.stopped() || self.entries >= self.root_end || self.root_start.elapsed() >= ROOT_TIME
    }

    fn already_attributed(&self, path: &Path) -> bool {
        path.ancestors()
            .any(|ancestor| self.roots.contains(ancestor))
    }

    pub fn measure(&mut self, path: &Path, optional: bool) -> Size {
        let mut size = Size::default();
        self.walk(path, optional, &mut |_, entry| match entry {
            Ok(bytes) => size.bytes = size.bytes.saturating_add(bytes),
            Err(error) => size.fail(error),
        });
        size
    }
    pub fn walk(
        &mut self,
        root: &Path,
        optional: bool,
        visit: &mut impl FnMut(&Path, Result<u64, &str>),
    ) {
        if let Err(error) = self.walk_root(root, optional, visit) {
            visit(root, Err(&error));
        }
    }

    fn walk_root(
        &mut self,
        root: &Path,
        optional: bool,
        visit: &mut impl FnMut(&Path, Result<u64, &str>),
    ) -> Result<(), String> {
        if self.stopped() {
            return Err(LIMIT.into());
        }
        if !root.is_absolute()
            || root
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
            || root
                .as_os_str()
                .as_encoded_bytes()
                .iter()
                .any(|&byte| byte < 32 || byte == 127)
        {
            return Err("Unsafe storage location".into());
        }
        if self.already_attributed(root) {
            return Ok(());
        }
        // Reject symlinks in root ancestors as well as entries encountered below.
        for parent in root.ancestors().skip(1) {
            match fs::symlink_metadata(parent) {
                Ok(m) if m.file_type().is_symlink() => {
                    return Err("Symlinked storage location skipped".into());
                }
                Ok(_) => (),
                Err(e) if optional && e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                Err(e) => return Err(e.to_string()),
            }
        }
        let metadata = match fs::symlink_metadata(root) {
            Ok(m) => m,
            Err(e) if optional && e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.to_string()),
        };
        if metadata.file_type().is_symlink() {
            return Err("Symlinked storage root skipped".into());
        }
        let device = identity(&metadata).0;
        self.root_start = Instant::now();
        self.root_end = self.entries.saturating_add(ROOT_ENTRIES);
        self.entry(root, &metadata, device, 0, visit);
        let _claimed = self.roots.insert(root.to_owned());
        Ok(())
    }
    fn entry(
        &mut self,
        path: &Path,
        metadata: &Metadata,
        device: u64,
        depth: usize,
        visit: &mut impl FnMut(&Path, Result<u64, &str>),
    ) {
        if self.root_stopped() || depth >= MAX_DEPTH {
            visit(path, Err(LIMIT));
            return;
        }
        self.entries = self.entries.saturating_add(1);
        if self.already_attributed(path) {
            return;
        }
        if identity(metadata).0 != device {
            visit(path, Err("Nested mount skipped"));
            return;
        }
        if metadata.is_file() && multiple_links(metadata) && !self.links.insert(identity(metadata))
        {
            // The path still exists for a receipt's inventory. Only its allocation
            // was counted under a different owner.
            visit(path, Ok(0));
            return;
        }
        // Symlinks contribute only their own allocation, never their target.
        let bytes = allocated(metadata);
        if self.root_device == Some(device) {
            self.root_bytes = self.root_bytes.saturating_add(bytes);
        }
        visit(path, Ok(bytes));
        if !metadata.is_dir() {
            return;
        }
        let entries = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(e) => {
                visit(path, Err(&e.to_string()));
                return;
            }
        };
        for item in entries {
            if self.root_stopped() {
                visit(path, Err(LIMIT));
                break;
            }
            let result = item.and_then(|entry| {
                // Recheck the directory before descending if it changed into a link/mount.
                let current = fs::symlink_metadata(path)?;
                if !current.is_dir() || identity(&current) != identity(metadata) {
                    return Err(std::io::Error::other("Directory changed during scan"));
                }
                let child = entry.path();
                match fs::symlink_metadata(&child) {
                    Ok(child_metadata) => self.entry(
                        &child,
                        &child_metadata,
                        device,
                        depth.saturating_add(1),
                        visit,
                    ),
                    Err(error) => visit(&child, Err(&error.to_string())),
                }
                Ok(())
            });
            if let Err(e) = result {
                visit(path, Err(&e.to_string()));
            }
        }
    }
}
#[cfg(unix)]
fn identity(m: &Metadata) -> (u64, u64) {
    (m.dev(), m.ino())
}
#[cfg(not(unix))]
fn identity(_: &Metadata) -> (u64, u64) {
    (0, 0)
}
#[cfg(unix)]
fn multiple_links(m: &Metadata) -> bool {
    m.nlink() > 1
}
#[cfg(not(unix))]
fn multiple_links(_: &Metadata) -> bool {
    false
}
#[cfg(unix)]
fn allocated(m: &Metadata) -> u64 {
    m.blocks().saturating_mul(512)
}
#[cfg(not(unix))]
fn allocated(m: &Metadata) -> u64 {
    m.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn work_depth_and_time_limits_are_explicit_partial_results() -> Result<(), String> {
        let scratch = crate::test_support::Scratch::new().map_err(|e| e.to_string())?;
        let root = scratch.0.canonicalize().map_err(|e| e.to_string())?;
        let cancel = AtomicBool::new(false);
        let mut scanner = Scanner::new(&cancel);
        scanner.entries = MAX_ENTRIES;
        assert!(scanner.measure(&root, false).incomplete);
        scanner.entries = 0;
        scanner.started = Instant::now()
            .checked_sub(MAX_TIME)
            .ok_or("the monotonic clock must be older than the scan time limit")?;
        assert!(scanner.measure(&root, false).incomplete);
        let mut path = root.clone();
        for _ in 0..MAX_DEPTH {
            path.push("nested");
            std::fs::create_dir(&path).map_err(|e| e.to_string())?;
        }
        assert!(Scanner::new(&cancel).measure(&root, false).incomplete);
        Ok(())
    }
}
