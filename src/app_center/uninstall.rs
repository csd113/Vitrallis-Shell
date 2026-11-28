//! Receipt-scoped uninstall; saved data remains and removals use the install journal.
use super::{
    install, metadata, running, runtime_cleanup,
    storage::{self, FileData, Locations},
    transaction::{self, Write},
};
use std::{
    collections::BTreeSet,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

/// Resolve uninstall authority exclusively from local ownership metadata. This
/// works for removed/custom repositories and never acquires a remote catalog.
pub(super) fn local_package(loc: &Locations, id: &str) -> Result<metadata::Package, String> {
    metadata::identity(id)?;
    loc.check_layout(id)?;
    let root = loc.root_id(id);
    let receipt = install::receipt(&root)?.ok_or("No installed app receipt; uninstall refused")?;
    if metadata::field(&receipt, "id")?.as_str() != Some(id) {
        return Err("Installed receipt ID differs; uninstall refused".into());
    }
    let file = storage::read(&root.join("app.toml"), metadata::FILE_LIMIT)?
        .ok_or("Installed manifest missing")?;
    let manifest = metadata::manifest(&file.bytes)?;
    if metadata::field(&manifest, "id")?.as_str() != Some(id) {
        return Err("Installed manifest ID differs; uninstall refused".into());
    }
    Ok(metadata::Package {
        runtime: metadata::RuntimeKind::parse(&manifest)?,
        origin: super::sources::Repository::parse(metadata::text(
            metadata::field(&receipt, "origin")?,
            160,
        )?)?,
        repository: super::sources::Repository::parse(metadata::text(
            metadata::field(&receipt, "repository")?,
            160,
        )?)?,
        id: id.into(),
        name: metadata::text(metadata::field(&manifest, "name")?, 1000)?.into(),
        entry: metadata::manifest_entry(&manifest)?,
        version: metadata::version(metadata::text(metadata::field(&receipt, "version")?, 32)?)?,
        commit: metadata::text(metadata::field(&receipt, "commit")?, 40)?.into(),
        description: "Installed application (local receipt)".into(),
        changelog: None,
        icon: None,
        permissions: serde_json::json!({}),
        installable: false,
        notes: "Uninstall removes receipt-owned files and retains application data.".into(),
        directory: String::new(),
        files: Vec::new(),
    })
}

pub fn uninstall(loc: &Locations, package: &metadata::Package) -> Result<(), String> {
    use running::Processes;
    loc.check_layout(&package.id)?;
    let root = loc.root(package);
    let (entry, processes) = installed_process(&root, package)?;
    if !processes.list(&entry)?.is_empty() {
        return Err("Close the app before uninstalling; no files were removed".into());
    }
    install::recover(loc, package)?;
    let writes = plan(loc, package)?;
    transaction::preflight(&writes)?;
    if !processes.list(&entry)?.is_empty() {
        return Err("App started again; uninstall cancelled".into());
    }
    let marker = root.join(".installation-pending");
    let _validated_marker = storage::read(&marker, 1024)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let journal = install::journal_root(loc, package).join(format!("uninstall-{stamp}"));
    storage::atomic(
        &marker,
        &FileData {
            bytes: b"Uninstall incomplete; check and repair.\n".to_vec(),
            mode: 0o600,
        },
    )?;
    let result = transaction::commit(&journal, &writes, &marker);
    let cleanup = transaction::discard_finished_removals(&journal, |path| {
        runtime_cleanup::owned_file(&root, path)
    });
    match (result, cleanup) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) => Err(error),
        (Ok(()), Err(error)) => Err(format!(
            "App uninstalled; runtime backup cleanup failed: {error}"
        )),
        (Err(error), Err(cleanup_error)) => Err(format!(
            "{error}; runtime backup cleanup failed: {cleanup_error}"
        )),
    }
}
pub(super) fn installed_entry(
    root: &Path,
    p: &metadata::Package,
) -> Result<std::path::PathBuf, String> {
    installed_process(root, p).map(|(entry, _)| entry)
}

pub(super) fn installed_process(
    root: &Path,
    p: &metadata::Package,
) -> Result<(std::path::PathBuf, running::Native), String> {
    if let Some(file) = storage::read(&root.join("app.toml"), metadata::FILE_LIMIT)? {
        let manifest = metadata::manifest(&file.bytes)?;
        if metadata::field(&manifest, "id")?.as_str() != Some(p.id.as_str()) {
            return Err("Installed app ID differs; operation refused".into());
        }
        return Ok((
            root.join(metadata::manifest_entry(&manifest)?),
            running::Native::for_runtime(&metadata::RuntimeKind::parse(&manifest)?),
        ));
    }
    metadata::path(&p.entry)?;
    Ok((
        root.join(&p.entry),
        running::Native::for_runtime(&p.runtime),
    ))
}

fn plan(loc: &Locations, p: &metadata::Package) -> Result<Vec<Write>, String> {
    let root = loc.root(p);
    let installed_receipt = install::receipt(&root)?;
    let mut paths = BTreeSet::new();
    if let Some(receipt) = installed_receipt {
        if metadata::field(&receipt, "origin")?.as_str() != Some(p.origin.as_str())
            || metadata::field(&receipt, "repository")?.as_str() != Some(p.repository.as_str())
            || metadata::field(&receipt, "id")?.as_str() != Some(p.id.as_str())
        {
            return Err("Installed origin differs; uninstall refused".into());
        }
        for name in metadata::field(&receipt, "files")?
            .as_object()
            .ok_or("Invalid receipt")?
            .keys()
        {
            install::validate_owned_path(name)?;
            let _new_owned_path = paths.insert(root.join(name));
        }
    } else {
        return Err("No installed app receipt; uninstall refused".into());
    }
    let launcher = loc.state.join("launchers").join(&p.id);
    let _new_launcher_path = paths.insert(launcher.clone());
    let desktop = format!("{}.desktop", p.id);
    let exec = format!("Exec={}", install::desktop_quote(&launcher)?);
    for directory in [loc.data.join("applications"), loc.home.join("Desktop")] {
        let path = directory.join(&desktop);
        if let Some(file) = storage::read(&path, metadata::FILE_LIMIT)?
            && std::str::from_utf8(&file.bytes).is_ok_and(|s| s.lines().any(|line| line == exec))
        {
            let _new_desktop_path = paths.insert(path);
        }
    }
    let receipt_write = transaction::remove(root.join(".vitrallis-receipt.json"))?;
    let mut bytes = receipt_write
        .before
        .as_ref()
        .map_or(0, |data| data.bytes.len());
    let mut writes = Vec::new();
    for path in paths {
        let write = transaction::remove(path)?;
        bytes = bytes
            .checked_add(write.before.as_ref().map_or(0, |data| data.bytes.len()))
            .ok_or("App removal byte count overflow; no files were removed")?;
        // Bound locally edited payloads before retaining all runtime images.
        if bytes > 32 * 1024 * 1024 {
            return Err("App payload exceeds removal bounds; no files were removed".into());
        }
        writes.push(write);
    }
    runtime_cleanup::plan(&root, &mut writes)?;
    // Keep ownership metadata until the remaining removals have succeeded.
    writes.push(receipt_write);
    Ok(writes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_center::tests::{generic, locations};

    #[cfg(target_os = "linux")]
    #[test]
    fn invalid_utf8_runtime_filename_returns_error_without_mutation() -> Result<(), String> {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt};
        let (_scratch, loc) = locations()?;
        let (package, files) = generic()?;
        install::install(&loc, &install::prepare(&loc, package.clone(), files)?)?;
        let root = loc.root(&package);
        let file = root
            .join("runtime")
            .join("a".repeat(64))
            .join(OsString::from_vec(b"invalid-\xff.py".to_vec()));
        let original = FileData {
            bytes: b"retain this file".to_vec(),
            mode: 0o600,
        };
        storage::atomic(&file, &original)?;
        assert!(uninstall(&loc, &package).is_err());
        assert_eq!(install::label(&loc, &package)?, "0.1.0");
        assert!(!root.join(".installation-pending").exists());
        assert_eq!(storage::read(&file, 100)?, Some(original));
        Ok(())
    }

    #[test]
    fn generated_dependencies_are_journaled_and_custom_data_survives() -> Result<(), String> {
        let (_scratch, loc) = locations()?;
        let (package, files) = generic()?;
        install::install(
            &loc,
            &install::prepare(&loc, package.clone(), files.clone())?,
        )?;
        let root = loc.root(&package);
        let runtime = root.join("runtime").join(storage::sha(
            files
                .get("requirements.txt")
                .ok_or("missing requirements fixture")?,
        ));
        let executable = runtime.join("bin/python3");
        let library = runtime.join("lib/site-packages/dependency.py");
        // Real interpreter copies exceed the package's 2 MiB per-file limit.
        let interpreter = FileData {
            bytes: vec![42; 3 * 1024 * 1024],
            mode: 0o755,
        };
        storage::atomic(&executable, &interpreter)?;
        storage::atomic(
            &library,
            &FileData {
                bytes: b"generated dependency".to_vec(),
                mode: 0o600,
            },
        )?;
        let saved = FileData {
            bytes: b"user data".to_vec(),
            mode: 0o600,
        };
        let retained = [
            loc.app_data(&package.id)?.join("a note.txt"),
            root.join(".venv/custom.txt"),
            root.join("runtime/custom/user-note.txt"),
            root.join("unmanaged.txt"),
        ];
        for path in &retained {
            storage::atomic(path, &saved)?;
        }
        let writes = plan(&loc, &package)?;
        assert_eq!(
            writes.last().map(|w| &w.path),
            Some(&root.join(".vitrallis-receipt.json"))
        );
        let journal = install::journal_root(&loc, &package).join("injected-failure");
        assert!(
            transaction::apply_with(&journal, &writes, |i| {
                if writes.get(i).ok_or("missing removal step")?.path == executable {
                    Err("interrupted runtime removal".into())
                } else {
                    Ok(())
                }
            })
            .is_err()
        );
        assert_eq!(
            storage::read(&executable, metadata::BUNDLE_LIMIT)?,
            Some(interpreter)
        );
        assert_eq!(install::label(&loc, &package)?, "0.1.0");
        install::recover(&loc, &package)?;
        uninstall(&loc, &package)?;
        assert!(!executable.exists());
        assert!(!library.exists());
        assert!(!root.join(".vitrallis-receipt.json").exists());
        assert_eq!(reclaimed_runtime_backups(&loc, &package, &root)?, 2_i32);
        for path in &retained {
            assert_eq!(storage::read(path, 100)?, Some(saved.clone()));
        }
        install::install(&loc, &install::prepare(&loc, package.clone(), files)?)?;
        assert_eq!(install::label(&loc, &package)?, "0.1.0");
        for path in &retained {
            assert_eq!(storage::read(path, 100)?, Some(saved.clone()));
        }
        Ok(())
    }

    fn reclaimed_runtime_backups(
        loc: &Locations,
        package: &metadata::Package,
        root: &Path,
    ) -> Result<i32, String> {
        let mut reclaimed = 0_i32;
        for entry in
            std::fs::read_dir(install::journal_root(loc, package)).map_err(|e| e.to_string())?
        {
            let completed_journal = entry.map_err(|error| error.to_string())?.path();
            if let Some(completed) = storage::read(
                &completed_journal.join("completed.json"),
                metadata::CATALOG_LIMIT,
            )? {
                let rows = metadata::json(&completed.bytes)?;
                for (i, row) in rows
                    .as_array()
                    .ok_or("missing journal rows")?
                    .iter()
                    .enumerate()
                {
                    let path = std::path::PathBuf::from(
                        metadata::field(row, "path")?
                            .as_str()
                            .ok_or("missing path")?,
                    );
                    if runtime_cleanup::owned_file(root, &path) {
                        assert!(!completed_journal.join(format!("{i}.before")).exists());
                        reclaimed = reclaimed.checked_add(1).ok_or("reclaimed count overflow")?;
                    }
                }
            }
        }
        Ok(reclaimed)
    }

    #[test]
    fn oversized_runtime_refuses_uninstall_without_changing_payload() -> Result<(), String> {
        let (_scratch, loc) = locations()?;
        let (package, files) = generic()?;
        install::install(&loc, &install::prepare(&loc, package.clone(), files)?)?;
        let root = loc.root(&package);
        let runtime = root.join("runtime").join("a".repeat(64));
        storage::directory(&runtime)?;
        let large =
            std::fs::File::create(runtime.join("too-large.so")).map_err(|e| e.to_string())?;
        large
            .set_len(
                u64::try_from(metadata::BUNDLE_LIMIT)
                    .map_err(|e| e.to_string())?
                    .checked_add(1)
                    .ok_or("oversized fixture overflow")?,
            )
            .map_err(|e| e.to_string())?;
        assert!(uninstall(&loc, &package).is_err());
        assert_eq!(install::label(&loc, &package)?, "0.1.0");
        assert!(root.join("main.py").exists());
        assert!(!root.join(".installation-pending").exists());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn unsafe_runtime_links_refuse_uninstall_before_payload_mutation() -> Result<(), String> {
        use std::os::unix::fs::symlink;
        for hard_link in [false, true] {
            let (_scratch, loc) = locations()?;
            let (package, files) = generic()?;
            install::install(&loc, &install::prepare(&loc, package.clone(), files)?)?;
            let root = loc.root(&package);
            let runtime = root.join("runtime").join("a".repeat(64));
            storage::directory(&runtime)?;
            let external = loc.home.join("unrelated-note");
            std::fs::write(&external, b"preserve unrelated data").map_err(|e| e.to_string())?;
            let target = runtime.join("dependency");
            if hard_link {
                std::fs::hard_link(&external, &target).map_err(|e| e.to_string())?;
            } else {
                symlink(&external, &target).map_err(|e| e.to_string())?;
            }
            assert!(uninstall(&loc, &package).is_err());
            assert_eq!(install::label(&loc, &package)?, "0.1.0");
            assert!(root.join("main.py").is_file());
            assert!(!root.join(".installation-pending").exists());
            assert_eq!(
                std::fs::read(&external).map_err(|e| e.to_string())?,
                b"preserve unrelated data"
            );
        }
        Ok(())
    }
}
