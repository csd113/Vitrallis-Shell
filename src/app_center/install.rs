//! Manifest-based application package installation and receipt-scoped repair.
use super::{
    metadata::{self, Files, Package},
    runtime::{self, Runtime},
    storage::{self, FileData, Locations},
    transaction::{self, Write},
};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
/// Discovery retains only catalog metadata, never acquired files or write plans.
#[derive(Debug, Clone)]
pub struct Checked {
    pub package: Package,
    pub installed: String,
    pub status: String,
    pub ready: bool,
}

pub fn check(loc: &Locations, p: Package) -> Result<Checked, String> {
    validate_paths(&p)?;
    loc.check_layout(&p.id)?;
    let root = loc.root(&p);
    // Recovery may need payload backups; defer it to the selected installation.
    // An interrupted transaction can leave a receipt/inventory only partly replaced.
    if storage::read(&root.join(".installation-pending"), 1024)?.is_some() {
        return Ok(Checked {
            installed: label(loc, &p).unwrap_or_else(|_| "incomplete".into()),
            package: p,
            status: "incomplete / repair".into(),
            ready: true,
        });
    }
    let installed = label(loc, &p)?;
    let saved = receipt(&root)?;
    let mut ready = true;
    let mut source_move = false;
    if let Some(r) = &saved {
        let local = installed_version(r)?;
        source_move = check_source(&p, r, &local)?;
        if local > p.version {
            return Err("Installed version is newer; downgrade blocked".into());
        }
        let hashes = p
            .files
            .iter()
            .map(|f| (f.path.clone(), Value::String(f.sha256.clone())))
            .collect::<serde_json::Map<_, _>>();
        if local == p.version && metadata::field(r, "files")? != &Value::Object(hashes) {
            return Err("Same version has a different inventory; keeping local files".into());
        }
        ready = local != p.version;
        for (name, hash) in metadata::field(r, "files")?
            .as_object()
            .ok_or("Invalid receipt")?
        {
            match storage::read(&root.join(name), metadata::FILE_LIMIT)? {
                Some(old) if hash != &storage::sha(&old.bytes) => {
                    return Err(format!("Local edit preserved: {name}"));
                }
                None => ready = true,
                Some(_) => (),
            }
        }
        if matches!(p.runtime, metadata::RuntimeKind::Rust(_))
            && storage::read(&root.join(&p.entry), metadata::FILE_LIMIT)?
                .is_none_or(|file| file.mode & 0o111 == 0)
        {
            ready = true;
        }
        let launcher = loc.state.join("launchers").join(&p.id);
        if storage::read(&launcher, metadata::FILE_LIMIT)?.is_none_or(|f| f.mode & 0o111 == 0) {
            ready = true;
        }
        let desktop = format!("{}.desktop", p.id);
        for directory in [loc.data.join("applications"), loc.home.join("Desktop")] {
            if storage::read(&directory.join(&desktop), metadata::FILE_LIMIT)?.is_none() {
                ready = true;
            }
        }
    } else if installed != "not installed" {
        return Err("Unknown installed origin/version; keeping existing files".into());
    }
    let status = if !ready {
        "up to date"
    } else if installed == "not installed" {
        "ready to install"
    } else if source_move {
        "Update moves Places to the official Vitrallis-Apps source. Data is kept."
    } else {
        "update / repair available"
    }
    .into();
    Ok(Checked {
        package: p,
        installed,
        status,
        ready,
    })
}

fn installed_version(receipt: &Value) -> Result<metadata::Version, String> {
    metadata::version(metadata::text(metadata::field(receipt, "version")?, 32)?)
}

/// The official catalog moved the handheld Places package into its own
/// repository. Recognize that one direction only, not catalog-asserted
/// publisher switches in general. The normal inventory, local edit and
/// transaction checks still apply and write the new receipt only on commit.
fn check_source(p: &Package, receipt: &Value, local: &metadata::Version) -> Result<bool, String> {
    if metadata::field(receipt, "origin")?.as_str() == Some(p.origin.as_str())
        && metadata::field(receipt, "id")?.as_str() == Some(p.id.as_str())
    {
        let previous = metadata::field(receipt, "repository")?.as_str();
        if previous == Some(p.repository.as_str()) {
            return Ok(false);
        }
        if p.origin.as_str() == super::sources::DEFAULT
            && p.repository == p.origin
            && p.id == "io.vitrallis.liminalrust"
            && previous == Some("csd113/places")
            && p.directory == "apps/places-pocketchip"
            && matches!(&p.runtime, metadata::RuntimeKind::Rust(targets) if targets.contains_key("armv7-unknown-linux-gnueabihf"))
            && *local < metadata::version("0.12.0")?
            && p.version >= metadata::version("0.12.0")?
        {
            return Ok(true);
        }
    }
    Err("Installed origin differs; refusing publisher/source switch".into())
}

fn validate_paths(p: &Package) -> Result<(), String> {
    metadata::check_paths(p.files.iter().map(|f| f.path.as_str()))?;
    for file in &p.files {
        validate_owned_path(&file.path)?;
    }
    Ok(())
}
pub(super) fn validate_owned_path(name: &str) -> Result<(), String> {
    metadata::path(name)?;
    if name.split('/').any(|c| {
        matches!(
            c.to_ascii_lowercase().as_str(),
            ".vitrallis-receipt.json"
                | ".installation-pending"
                | ".venv"
                | "runtime"
                | "__pycache__"
        )
    }) {
        return Err("Package path collides with installer/runtime state".into());
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct Planned {
    pub package: Package,
    pub status: String,
    pub prepared: Option<Prepared>,
}
#[derive(Debug, Clone)]
pub struct Prepared {
    root: PathBuf,
    pub files: Files,
    pub writes: Vec<Write>,
    pub created_at: Instant,
}
pub fn label(loc: &Locations, p: &Package) -> Result<String, String> {
    let root = loc.root(p);
    if let Some(receipt) = receipt(&root)? {
        return Ok(metadata::text(metadata::field(&receipt, "version")?, 32)?.into());
    }
    if storage::read(&root.join(&p.entry), metadata::FILE_LIMIT)?.is_none()
        && storage::read(&root.join("app.toml"), metadata::FILE_LIMIT)?.is_none()
    {
        return Ok("not installed".into());
    }
    Ok("local / unknown".into())
}
pub(super) fn receipt(root: &Path) -> Result<Option<Value>, String> {
    storage::read(
        &root.join(".vitrallis-receipt.json"),
        metadata::CATALOG_LIMIT,
    )?
    .map(|d| {
        let v = metadata::json(&d.bytes)?;
        metadata::fields(&v, "version origin repository commit id files")?;
        let _validated_version =
            metadata::version(metadata::text(metadata::field(&v, "version")?, 32)?)?;
        let _validated_origin = super::sources::Repository::parse(metadata::text(
            metadata::field(&v, "origin")?,
            160,
        )?)?;
        let _validated_repository = super::sources::Repository::parse(metadata::text(
            metadata::field(&v, "repository")?,
            160,
        )?)?;
        metadata::identity(metadata::text(metadata::field(&v, "id")?, 128)?)?;
        metadata::hex(metadata::text(metadata::field(&v, "commit")?, 40)?, 40)?;
        let files = metadata::field(&v, "files")?
            .as_object()
            .filter(|m| m.len() <= 256)
            .ok_or("Invalid receipt inventory")?;
        metadata::check_paths(files.keys().map(String::as_str))?;
        for name in files.keys() {
            validate_owned_path(name)?;
        }
        for hash in files.values() {
            metadata::hex(metadata::text(hash, 64)?, 64)?;
        }
        Ok(v)
    })
    .transpose()
}
#[cfg(test)]
pub fn prepare(loc: &Locations, p: Package, files: Files) -> Result<Planned, String> {
    prepare_with_modes(loc, p, files, &std::collections::BTreeMap::new())
}
pub fn prepare_with_modes(
    loc: &Locations,
    p: Package,
    files: Files,
    modes: &std::collections::BTreeMap<String, u32>,
) -> Result<Planned, String> {
    metadata::validate_bundle(&p, &files)?;
    validate_paths(&p)?;
    loc.check_layout(&p.id)?;
    recover(loc, &p)?;
    let root = loc.root(&p);
    storage::private_data(&loc.app_data(&p.id)?, &loc.home)?;
    let installed = label(loc, &p)?;
    let old_receipt = receipt(&root)?;
    protect(&p, &root, &files, old_receipt.as_ref())?;
    loc.prepare_app_data(&p.id)?;
    let runtime = if p.runtime == metadata::RuntimeKind::Python {
        let interpreter = runtime::ensure(&root, &files)?;
        runtime::validate(&interpreter, &files)?;
        Some(interpreter)
    } else {
        None
    };
    let mut writes = Vec::new();
    for (name, bytes) in &files {
        writes.push(transaction::plan(
            root.join(name),
            FileData {
                bytes: bytes.clone(),
                mode: if matches!(&p.runtime, metadata::RuntimeKind::Rust(binaries) if binaries.values().any(|entry| entry == name)) { 0o755 } else { modes.get(name).copied().unwrap_or(0o644) },
            },
        )?);
    }
    obsolete(&root, &files, old_receipt.as_ref(), &mut writes)?;
    let manifest = metadata::manifest(files.get("app.toml").ok_or("Missing app manifest")?)?;
    support(
        loc,
        &p,
        runtime.as_ref(),
        crate::tor::Requirement::parse(&manifest)?,
        &mut writes,
    )?;
    let changed = writes.iter().any(|w| w.before != w.after);
    let pending = storage::read(&root.join(".installation-pending"), 1024)?.is_some();
    let receipt = serde_json::json!({"version":p.version.to_string(),"origin":p.origin.as_str(),"repository":p.repository.as_str(),"commit":p.commit,"id":p.id,"files":files.iter().map(|(k,v)|(k.clone(),Value::String(storage::sha(v)))).collect::<serde_json::Map<_,_>>()});
    writes.push(transaction::plan(
        root.join(".vitrallis-receipt.json"),
        FileData {
            bytes: serde_json::to_vec_pretty(&receipt).map_err(|e| e.to_string())?,
            mode: 0o600,
        },
    )?);
    let status = if pending {
        "incomplete / repair"
    } else if changed && installed == "not installed" {
        "ready to install"
    } else if changed {
        "update / repair available"
    } else {
        "up to date"
    }
    .to_owned();
    Ok(Planned {
        package: p,
        status,
        prepared: (changed || pending).then_some(Prepared {
            root,
            files,
            writes,
            created_at: Instant::now(),
        }),
    })
}
fn obsolete(
    root: &Path,
    files: &Files,
    receipt: Option<&Value>,
    writes: &mut Vec<Write>,
) -> Result<(), String> {
    let mut modules = std::collections::BTreeSet::new();
    let old = receipt
        .and_then(|r| r.get("files"))
        .and_then(Value::as_object);
    for name in files.keys().chain(old.into_iter().flat_map(|r| r.keys())) {
        if old.is_some_and(|r| r.contains_key(name)) && !files.contains_key(name) {
            writes.push(transaction::remove(root.join(name))?);
        }
        let path = Path::new(name);
        if path.extension().is_some_and(|ext| ext == "py") {
            let parent = root.join(path.parent().ok_or("Missing module parent")?);
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or("Invalid module name")?;
            let _new_module = modules.insert((parent, stem.to_owned()));
        }
    }
    // Python timestamp bytecode may remain valid across same-size, same-second
    // replacements. Remove only caches belonging to managed source modules.
    // Bytecode is regenerable derived data, so it is removed directly instead
    // of journaled; `__pycache__` is app-created and group-writable under the
    // device's common shared umask 002, which the strict shared-storage guard
    // would reject and thereby block every update of an app that has run.
    for (parent, stem) in modules {
        remove_module_cache(root, &parent, &stem)?;
    }
    if writes.len() > 2048 {
        return Err("Installation transaction exceeds bounds".into());
    }
    Ok(())
}
/// Removes bytecode for one managed module. The strict shared-storage guard is
/// deliberately not used: Python creates `__pycache__` with the process umask,
/// so the device's shared umask 002 makes it group-writable. The directory and
/// every removed entry must still be owned by the app directory's owner, never
/// be a symlink, and never be world-writable.
#[cfg(unix)]
fn remove_module_cache(root: &Path, parent: &Path, stem: &str) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt;
    let cache = parent.join("__pycache__");
    let owner = match std::fs::symlink_metadata(root) {
        Ok(metadata) => metadata.uid(),
        // A fresh installation has no app root and therefore no cache.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.to_string()),
    };
    let directory = match std::fs::symlink_metadata(&cache) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.to_string()),
    };
    if !directory.is_dir() || directory.uid() != owner || directory.mode() & 0o002 != 0 {
        return Err(format!(
            "Unsafe Python cache directory: {}",
            cache.display()
        ));
    }
    let prefix = format!("{stem}.");
    let entries = std::fs::read_dir(&cache).map_err(|e| e.to_string())?;
    for (index, entry) in entries.enumerate() {
        if index >= 1024 {
            return Err("Python cache directory exceeds bounds".into());
        }
        let directory_entry = entry.map_err(|error| error.to_string())?;
        let name = directory_entry.file_name();
        if !name.to_str().is_some_and(|n| {
            n.starts_with(&prefix) && Path::new(n).extension().is_some_and(|ext| ext == "pyc")
        }) {
            continue;
        }
        let path = directory_entry.path();
        let metadata = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if !metadata.is_file()
            || metadata.uid() != owner
            || metadata.mode() & 0o002 != 0
            || metadata.nlink() != 1
        {
            return Err(format!("Unsafe Python cache entry: {}", path.display()));
        }
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[cfg(not(unix))]
const fn remove_module_cache(_root: &Path, _parent: &Path, _stem: &str) -> Result<(), String> {
    Ok(())
}
fn protect(p: &Package, root: &Path, files: &Files, receipt: Option<&Value>) -> Result<(), String> {
    if let Some(r) = receipt {
        let local = installed_version(r)?;
        let _source_move = check_source(p, r, &local)?;
        if local > p.version {
            return Err("Installed version is newer; downgrade blocked".into());
        }
        if local == p.version {
            let hashes = files
                .iter()
                .map(|(name, bytes)| (name.clone(), Value::String(storage::sha(bytes))))
                .collect::<serde_json::Map<_, _>>();
            if metadata::field(r, "files")? != &Value::Object(hashes) {
                return Err("Same version has a different inventory; keeping local files".into());
            }
        }
        for (name, hash) in metadata::field(r, "files")?
            .as_object()
            .ok_or("Invalid receipt")?
        {
            if let Some(old) = storage::read(&root.join(name), metadata::FILE_LIMIT)? {
                if hash != &storage::sha(&old.bytes) {
                    return Err(format!("Local edit preserved: {name}"));
                }
                if local == p.version && files.get(name).is_some_and(|b| b != &old.bytes) {
                    return Err("Same version has different files; local copy preserved".into());
                }
            }
        }
    } else if storage::read(&root.join(&p.entry), metadata::FILE_LIMIT)?.is_some()
        || storage::read(&root.join("app.toml"), metadata::FILE_LIMIT)?.is_some()
    {
        return Err("Unknown installed origin/version; keeping existing files".into());
    }
    for (name, bytes) in files {
        if let Some(old) = storage::read(&root.join(name), metadata::FILE_LIMIT)? {
            let owned = receipt.is_some_and(|r| {
                r.get("files")
                    .and_then(|inventory| inventory.get(name))
                    .is_some()
            });
            if !owned && old.bytes != *bytes {
                return Err(format!("Unmanaged custom file preserved: {name}"));
            }
        }
    }
    Ok(())
}
fn support(
    loc: &Locations,
    p: &Package,
    runtime: Option<&Runtime>,
    tor: crate::tor::Requirement,
    writes: &mut Vec<Write>,
) -> Result<(), String> {
    let root = loc.root(p);
    let launch_path = loc.state.join("launchers").join(&p.id);
    let before = storage::read(&launch_path, metadata::FILE_LIMIT)?;
    let after = FileData {
        bytes: runtime::environment(
            &crate::tor::wrap_launcher(
                match runtime {
                    Some(interpreter) => runtime::launcher(interpreter, &root.join(&p.entry))?,
                    None => super::native::launcher(&root.join(&p.entry))?,
                },
                tor,
                &loc.data.join("vitrallis/tor"),
            )?,
            &root,
            &loc.app_data(&p.id)?,
            &p.id,
        )?,
        mode: 0o755,
    };
    if let Some(old) = &before {
        let old_entry = super::uninstall::installed_entry(&root, p)?;
        let mut old_files = Files::new();
        if let Some(requirements) = storage::read(&root.join("requirements.txt"), 65536)? {
            let _previous_requirements =
                old_files.insert("requirements.txt".into(), requirements.bytes);
        }
        let manifest = storage::read(&root.join("app.toml"), metadata::FILE_LIMIT)?
            .ok_or("Installed manifest missing; cannot verify launcher ownership")?;
        let old_manifest = metadata::manifest(&manifest.bytes)?;
        let old_runtime = metadata::RuntimeKind::parse(&old_manifest)?;
        let old_tor = crate::tor::Requirement::parse(&old_manifest)?;
        let wrap = |bytes| {
            runtime::environment(
                &crate::tor::wrap_launcher(bytes, old_tor, &loc.data.join("vitrallis/tor"))?,
                &root,
                &loc.app_data(&p.id)?,
                &p.id,
            )
        };
        let managed_launcher = if old_runtime == metadata::RuntimeKind::Python {
            runtime::candidates(&root, &old_files)
                .into_iter()
                .map(|program| runtime::launcher(&Runtime { program }, &old_entry).and_then(wrap))
                .collect::<Result<Vec<_>, _>>()?
                .contains(&old.bytes)
        } else {
            old.bytes == wrap(super::native::launcher(&old_entry)?)?
        };
        if old.bytes != after.bytes && !managed_launcher {
            return Err("App launcher was edited; preserve your changes and restore the managed launcher before updating".into());
        }
    }
    writes.push(Write {
        path: launch_path.clone(),
        before,
        after: Some(after),
    });

    let icon = root.join("icon.png");
    let desktop = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nIcon={}\nTerminal=false\nCategories=Utility;\n",
        p.name.replace('\\', "\\\\"),
        desktop_quote(&launch_path)?,
        icon.to_str()
            .ok_or("Icon path must be UTF-8")?
            .replace('\\', "\\\\")
    );
    let filename = format!("{}.desktop", p.id);
    for directory in [loc.data.join("applications"), loc.home.join("Desktop")] {
        let path = directory.join(&filename);
        let existing_shortcut = storage::read(&path, metadata::FILE_LIMIT)?;
        // Existing shortcuts are user-owned and may contain custom launch options.
        let shortcut = existing_shortcut.clone().unwrap_or_else(|| FileData {
            bytes: desktop.as_bytes().to_vec(),
            mode: 0o755,
        });
        writes.push(Write {
            path,
            before: existing_shortcut,
            after: Some(shortcut),
        });
    }
    Ok(())
}
pub(super) fn desktop_quote(path: &Path) -> Result<String, String> {
    let s = path.to_str().ok_or("Desktop path must be UTF-8")?;
    if s.contains('%') {
        return Err("Desktop paths containing % are unsupported".into());
    }
    Ok(format!(
        "\"{}\"",
        s.replace('\\', "\\\\\\\\")
            .replace('"', "\\\"")
            .replace('`', "\\`")
            .replace('$', "\\$")
    ))
}
pub(super) fn journal_root(loc: &Locations, p: &Package) -> PathBuf {
    loc.state
        .join("transactions")
        .join(storage::sha(p.key().as_bytes()))
}
pub fn recover(loc: &Locations, p: &Package) -> Result<(), String> {
    let base = journal_root(loc, p);
    storage::safe(&base)?;
    let entries = match std::fs::read_dir(&base) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("List recovery directory {}: {e}", base.display())),
    };
    for entry in entries {
        let directory_entry =
            entry.map_err(|error| format!("Read recovery entry in {}: {error}", base.display()))?;
        let _recovered_journal =
            transaction::recover(&directory_entry.path(), |path| allowed(loc, p, path))?;
        transaction::discard_finished_removals(&directory_entry.path(), |path| {
            super::runtime_cleanup::owned_file(&loc.new_root(&p.id), path)
                || super::runtime_cleanup::owned_file(&loc.legacy_apps().join(&p.id), path)
        })?;
    }
    Ok(())
}
fn allowed(loc: &Locations, p: &Package, path: &Path) -> bool {
    path.starts_with(loc.new_root(&p.id))
        || path.starts_with(loc.legacy_apps().join(&p.id))
        || path == loc.state.join("launchers").join(&p.id)
        || [loc.data.join("applications"), loc.home.join("Desktop")]
            .iter()
            .any(|d| path == d.join(format!("{}.desktop", p.id)))
}
pub fn install(loc: &Locations, checked: &Planned) -> Result<(), String> {
    let prepared = checked
        .prepared
        .as_ref()
        .ok_or("No verified update available")?;
    if prepared.created_at.elapsed() > Duration::from_mins(15) {
        return Err("Installation plan expired; retry installation".into());
    }
    metadata::validate_bundle(&checked.package, &prepared.files)?;
    for w in &prepared.writes {
        if storage::read(&w.path, metadata::BUNDLE_LIMIT)? != w.before {
            return Err("File changed since preparation; retry installation".into());
        }
    }
    loc.check_layout(&checked.package.id)?;
    transaction::preflight(&prepared.writes)?;
    let root = loc.root(&checked.package);
    if root != prepared.root {
        return Err("App folder changed since preparation; check again".into());
    }
    let marker = root.join(".installation-pending");
    let _validated_marker = storage::read(&marker, 1024)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let journal = journal_root(loc, &checked.package).join(stamp.to_string());
    storage::atomic(
        &marker,
        &FileData {
            bytes: b"Installation incomplete; check and repair.\n".to_vec(),
            mode: 0o600,
        },
    )?;
    transaction::commit(&journal, &prepared.writes, &marker)
}
