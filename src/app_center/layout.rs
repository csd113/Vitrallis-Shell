//! Managed package and data locations. Active legacy programs keep their paths.
use super::{
    metadata,
    storage::{self, FileData, Locations},
};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

const CLAIM: &str = ".vitrallis-app-id";

pub(super) fn documents(home: &Path, config: &Path) -> Result<PathBuf, String> {
    if !cfg!(target_os = "linux") {
        return Ok(home.join("Documents"));
    }
    let path = config.join("user-dirs.dirs");
    let Some(data) = storage::read(&path, 64 * 1024)? else {
        return Ok(home.join("Documents"));
    };
    let source = std::str::from_utf8(&data.bytes)
        .map_err(|error| format!("Read {}: {error}", path.display()))?;
    parse_documents(source, home).map_err(|error| format!("Read {}: {error}", path.display()))
}

fn parse_documents(source: &str, home: &Path) -> Result<PathBuf, String> {
    let mut definitions = source
        .lines()
        .filter_map(|line| line.trim().split_once('='))
        .filter(|(key, _)| key.trim() == "XDG_DOCUMENTS_DIR");
    let Some((_, literal)) = definitions.next() else {
        return Ok(home.join("Documents"));
    };
    if definitions.next().is_some() {
        return Err("Duplicate XDG_DOCUMENTS_DIR".into());
    }
    let raw = literal
        .trim()
        .strip_prefix('"')
        .and_then(|text| text.strip_suffix('"'))
        .ok_or("XDG_DOCUMENTS_DIR must be a quoted path")?;
    let (base, suffix) = if raw == "$HOME" {
        (home, "")
    } else if let Some(relative) = raw.strip_prefix("$HOME/") {
        (home, relative)
    } else if let Some(absolute) = raw.strip_prefix('/') {
        (Path::new("/"), absolute)
    } else {
        return Err("XDG_DOCUMENTS_DIR must start with / or $HOME".into());
    };
    let mut name = String::new();
    let mut chars = suffix.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.next() {
                Some(escaped_character @ ('\\' | '"' | '$' | '`')) => name.push(escaped_character),
                _ => return Err("Invalid escape in XDG_DOCUMENTS_DIR".into()),
            },
            '"' | '$' | '`' => return Err("Unexpanded expression in XDG_DOCUMENTS_DIR".into()),
            value if value.is_control() => {
                return Err("Invalid control character in XDG_DOCUMENTS_DIR".into());
            }
            value => name.push(value),
        }
    }
    let child = Path::new(&name);
    if child.is_absolute()
        || child
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return Err("Unsafe XDG_DOCUMENTS_DIR".into());
    }
    Ok(base.join(child))
}

pub(super) fn active(root: &Path) -> bool {
    match fs::symlink_metadata(root) {
        Ok(info) if info.is_dir() => [
            ".vitrallis-receipt.json",
            ".installation-pending",
            "app.toml",
        ]
        .into_iter()
        .any(|name| exists_or_uncertain(&root.join(name))),
        Ok(_) => true,
        Err(error) => error.kind() != io::ErrorKind::NotFound,
    }
}

fn exists_or_uncertain(path: &Path) -> bool {
    !fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

pub(super) fn claim_present(container: &Path, id: &str) -> Result<bool, String> {
    let marker = container.join(CLAIM);
    let Some(data) = storage::read(&marker, 256)? else {
        return Ok(false);
    };
    if data.bytes != format!("{id}\n").as_bytes() {
        return Err(format!("Invalid managed app ID at {}", marker.display()));
    }
    let _owned_claim = require_owner(&marker, false)?;
    let _owned_container = require_owner(container, true)?;
    Ok(true)
}

fn require_owner(path: &Path, directory: bool) -> Result<fs::Metadata, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("Inspect {}: {error}", path.display()))?;
    if (directory && !metadata.is_dir()) || (!directory && !metadata.is_file()) {
        return Err(format!("Unexpected file type at {}", path.display()));
    }
    #[cfg(unix)]
    if metadata.uid() != vitrallis_native::process::effective_uid() {
        return Err(format!("Not owned by this user: {}", path.display()));
    }
    Ok(metadata)
}

impl Locations {
    pub(super) fn check_layout(&self, id: &str) -> Result<(), String> {
        metadata::identity(id)?;
        let legacy = self.legacy_apps().join(id);
        let container = self.apps().join(id);
        let is_legacy = active(&legacy);
        if is_legacy {
            storage::safe(&legacy)?;
            let _verified_root = require_owner(&legacy, true)?;
            if active(&container.join("Program")) {
                return Err(format!(
                    "Both legacy and new packages exist for {id}; keeping both unchanged"
                ));
            }
        } else {
            storage::safe(&container)?;
            if exists_or_uncertain(&container) {
                let _verified_root = require_owner(&container, true)?;
                let program = container.join("Program");
                if exists_or_uncertain(&program) {
                    let _owned_program = require_owner(&program, true)?;
                }
                if !claim_present(&container, id)? {
                    return Err(format!(
                        "Unmanaged app-folder collision at {}",
                        container.display()
                    ));
                }
            }
        }
        Ok(())
    }

    pub(super) fn prepare_app_data(&self, id: &str) -> Result<(), String> {
        self.check_layout(id)?;
        if active(&self.legacy_apps().join(id)) {
            return storage::private_directory(&self.legacy_data(id)?, &self.home);
        }
        let parent = self.apps();
        let container = parent.join(id);
        if !exists_or_uncertain(&container) {
            create_container(&parent, &container, id)?;
        }
        if !claim_present(&container, id)? {
            return Err(format!(
                "Unmanaged app-folder collision at {}",
                container.display()
            ));
        }
        let legacy = self.legacy_data(id)?;
        let data = container.join("Data");
        if exists_or_uncertain(&legacy) {
            if !exists_or_uncertain(&data) {
                adopt_data(&legacy, &data, &self.home)?;
            } else if !active(&container.join("Program")) {
                return Err(format!(
                    "App data exists in both {} and {}; keeping both unchanged",
                    legacy.display(),
                    data.display()
                ));
            }
        }
        storage::private_directory(&data, &self.home)
    }
}

fn create_container(parent: &Path, destination: &Path, id: &str) -> Result<(), String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    storage::preflight_write(destination)?;
    storage::directory(parent)?;
    let stage = parent.join(format!(
        ".vitrallis-app-{}-{}",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    let _mode = builder.mode(0o700);
    builder
        .create(&stage)
        .map_err(|error| format!("Create app staging folder {}: {error}", stage.display()))?;
    let marker = stage.join(CLAIM);
    let result = storage::atomic(
        &marker,
        &FileData {
            bytes: format!("{id}\n").into_bytes(),
            mode: 0o600,
        },
    )
    .and_then(|()| {
        vitrallis_native::files::rename_new(&stage, destination)
            .map_err(|error| format!("Publish app folder {}: {error}", destination.display()))
    });
    if let Err(primary) = result {
        // The stage name was exclusively allocated for this marker. Never
        // recursively remove anything if an unexpected entry appeared.
        match fs::remove_file(&marker) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(format!("{primary}; clean {}: {error}", marker.display())),
        }
        fs::remove_dir(&stage)
            .map_err(|error| format!("{primary}; clean {}: {error}", stage.display()))?;
        return Err(primary);
    }
    storage::sync(parent)
}

fn adopt_data(source: &Path, target: &Path, home: &Path) -> Result<(), String> {
    storage::private_data(source, home)?;
    storage::preflight_write(target)?;
    storage::preflight_write(source)?;
    let root = require_owner(source, true)?;
    let mut remaining = 20_000_usize;
    inspect_data_tree(source, &root, 0, &mut remaining)?;
    // An exclusive same-filesystem directory rename preserves every inode and
    // its bytes. A cross-filesystem or conflicting migration never leaves a
    // partly copied tree or retires a legacy directory.
    let current = require_owner(source, true)?;
    if !vitrallis_native::files::same_snapshot(&root, &current) {
        return Err(format!(
            "Legacy app data changed during verification: {}",
            source.display()
        ));
    }
    vitrallis_native::files::rename_new(source, target).map_err(|error| {
        format!(
            "Move legacy app data {} to {}: {error}; legacy data kept",
            source.display(),
            target.display()
        )
    })?;
    let published = fs::symlink_metadata(target)
        .map_err(|error| format!("Inspect relocated data {}: {error}", target.display()))?;
    #[cfg(unix)]
    if !published.is_dir() || published.dev() != root.dev() || published.ino() != root.ino() {
        return match vitrallis_native::files::rename_new(target, source) {
            Ok(()) => Err(format!(
                "Legacy app data changed during rename; restored {}",
                source.display()
            )),
            Err(error) => Err(format!(
                "Legacy data changed during rename; recover the retained entry at {}: {error}",
                target.display()
            )),
        };
    }
    if let Some(parent) = target.parent() {
        storage::sync(parent)
            .map_err(|error| format!("App data is at {}; {error}", target.display()))?;
    }
    if let Some(parent) = source.parent() {
        storage::sync(parent)
            .map_err(|error| format!("App data is at {}; {error}", target.display()))?;
    }
    Ok(())
}

fn inspect_data_tree(
    path: &Path,
    root: &fs::Metadata,
    depth: usize,
    remaining: &mut usize,
) -> Result<(), String> {
    if depth >= 64 || *remaining == 0 {
        return Err(format!(
            "Legacy app data exceeds verification limits at {}",
            path.display()
        ));
    }
    *remaining = remaining.saturating_sub(1);
    let info = fs::symlink_metadata(path)
        .map_err(|error| format!("Inspect legacy data {}: {error}", path.display()))?;
    if !(info.is_dir() || info.is_file()) {
        return Err(format!(
            "Legacy data contains a link or special entry: {}",
            path.display()
        ));
    }
    #[cfg(unix)]
    if info.uid() != root.uid() || info.dev() != root.dev() || (info.is_file() && info.nlink() != 1)
    {
        return Err(format!(
            "Legacy data contains a foreign owner, mount or hard link: {}",
            path.display()
        ));
    }
    if info.is_dir() {
        for child in fs::read_dir(path)
            .map_err(|error| format!("List legacy data {}: {error}", path.display()))?
        {
            let entry = child
                .map_err(|error| format!("Read legacy data in {}: {error}", path.display()))?;
            inspect_data_tree(&entry.path(), root, depth.saturating_add(1), remaining)?;
        }
    }
    if !vitrallis_native::files::same_snapshot(
        &info,
        &fs::symlink_metadata(path)
            .map_err(|error| format!("Recheck legacy data {}: {error}", path.display()))?,
    ) {
        return Err(format!(
            "Legacy app data changed during verification: {}",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_center::{
        install,
        tests::{generic, locations},
        uninstall,
    };
    #[test]
    fn documents_path_is_read_without_shell_evaluation() -> Result<(), String> {
        let home = Path::new("/home/chip");
        assert_eq!(
            parse_documents(r#"XDG_DOCUMENTS_DIR="$HOME/Mon Dossier/été""#, home)?,
            home.join("Mon Dossier/été")
        );
        assert_eq!(
            parse_documents(r#"XDG_DOCUMENTS_DIR="/mnt/storage/Documents""#, home)?,
            Path::new("/mnt/storage/Documents")
        );
        assert!(parse_documents(r#"XDG_DOCUMENTS_DIR="$HOME/../other""#, home).is_err());
        assert!(parse_documents(r#"XDG_DOCUMENTS_DIR="$HOME/$(touch unwanted)""#, home).is_err());
        Ok(())
    }

    #[test]
    fn legacy_program_stays_live_until_uninstall_then_reinstall_adopts_verified_data()
    -> Result<(), String> {
        let (_scratch, mut loc) = locations()?;
        loc.documents = loc.home.join("Mes documents");
        let (package, files) = generic()?;
        let old = loc.legacy_apps().join(&package.id);
        storage::atomic(
            &old.join(".installation-pending"),
            &FileData {
                bytes: b"Legacy pending fixture".to_vec(),
                mode: 0o600,
            },
        )?;
        let plan = install::prepare(&loc, package.clone(), files.clone())?;
        install::install(&loc, &plan)?;
        assert_eq!(loc.root(&package), old);
        let legacy = loc.legacy_data(&package.id)?;
        let bytes = FileData {
            bytes: b"original save".to_vec(),
            mode: 0o600,
        };
        storage::atomic(&legacy.join("Documents/note.txt"), &bytes)?;
        storage::atomic(&old.join("unmanaged.txt"), &bytes)?;
        let launcher = loc.state.join("launchers").join(&package.id);
        let original = fs::read_to_string(&launcher).map_err(|error| error.to_string())?;
        assert!(original.contains(&legacy.to_string_lossy().as_ref().replace('\'', "'\\''")));
        assert!(!loc.apps().exists());
        uninstall::uninstall(&loc, &package)?;
        assert_eq!(
            storage::read(&legacy.join("Documents/note.txt"), 100)?,
            Some(bytes.clone())
        );
        assert!(old.join("unmanaged.txt").is_file());

        let reinstall = install::prepare(&loc, package.clone(), files.clone())?;
        install::install(&loc, &reinstall)?;
        let migrated = loc.app_data(&package.id)?;
        assert_eq!(migrated, loc.apps().join(&package.id).join("Data"));
        assert!(!legacy.exists());
        assert_eq!(
            storage::read(&migrated.join("Documents/note.txt"), 100)?,
            Some(bytes.clone())
        );
        assert_eq!(
            loc.root(&package),
            loc.apps().join(&package.id).join("Program")
        );
        uninstall::uninstall(&loc, &package)?;
        install::install(&loc, &install::prepare(&loc, package, files)?)?;
        assert_eq!(
            storage::read(&migrated.join("Documents/note.txt"), 100)?,
            Some(bytes)
        );
        Ok(())
    }

    #[test]
    fn conflicts_and_symlinked_data_are_never_replaced() -> Result<(), String> {
        let (_scratch, loc) = locations()?;
        let (package, files) = generic()?;
        let folder = loc.apps().join(&package.id);
        let legacy = loc.legacy_data(&package.id)?;
        storage::private_directory(&legacy, &loc.home)?;
        let bytes = FileData {
            bytes: b"mine".to_vec(),
            mode: 0o600,
        };
        storage::atomic(&folder.join("unmanaged.txt"), &bytes)?;
        storage::atomic(&legacy.join("settings.txt"), &bytes)?;
        let collision = install::prepare(&loc, package, files)
            .err()
            .ok_or("unmanaged collision accepted")?;
        assert!(collision.contains("Unmanaged app-folder collision"));
        assert_eq!(
            storage::read(&legacy.join("settings.txt"), 20)?,
            Some(bytes.clone())
        );
        assert_eq!(
            storage::read(&folder.join("unmanaged.txt"), 20)?,
            Some(bytes)
        );
        assert!(!folder.join("Program").exists());
        #[cfg(unix)]
        {
            let other_id = "test.extra";
            let old = loc.legacy_data(other_id)?;
            storage::private_directory(&old, &loc.home)?;
            std::os::unix::fs::symlink(&legacy, old.join("unsafe"))
                .map_err(|error| error.to_string())?;
            assert!(loc.prepare_app_data(other_id).is_err());
            assert!(old.join("unsafe").is_symlink());
            assert!(!loc.apps().join(other_id).join("Data").exists());
        }
        Ok(())
    }
}
