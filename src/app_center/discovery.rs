//! Discover installed manifest packages and the built-in App Center.
use super::{
    metadata,
    storage::{self, Locations},
};
use crate::{
    app::{AppEntry, AppManifest},
    discovery::Catalog,
};
pub fn integrate(catalog: &mut Catalog) {
    match Locations::current() {
        Ok(loc) => {
            if let Err(error) = installed(catalog, &loc) {
                catalog.diagnostics.push(error);
            }
        }
        Err(error) => catalog.diagnostics.push(error),
    }
    catalog.apps.retain(|a| a.id != super::TILE_ID);
    catalog.apps.insert(
        0,
        AppEntry {
            source: crate::app::AppSource::System,
            id: super::TILE_ID.into(),
            name: "App Center".into(),
            icon: None,
            manifest: AppManifest {
                entry: "/vitrallis/builtin/app-center".into(),
                ..AppManifest::default()
            },
            unavailable: None,
        },
    );
}
pub fn refresh_apps(apps: &[AppEntry]) -> Result<Vec<AppEntry>, String> {
    let loc = Locations::current()?;
    let mut catalog = Catalog {
        apps: apps
            .iter()
            .filter(|a| a.source != crate::app::AppSource::AppCenter)
            .cloned()
            .collect(),
        ..Catalog::default()
    };
    installed(&mut catalog, &loc)?;
    for error in &catalog.diagnostics {
        eprintln!("level=warn event=installed_app_discovery error={error:?}");
    }
    Ok(catalog.apps)
}
/// Shared, validated installed-manifest inventory for launcher and storage consumers.
/// Invalid entries remain diagnostics instead of suppressing the rest of the inventory.
type InstalledManifest = (std::path::PathBuf, serde_json::Value);

pub(super) fn manifests(
    loc: &Locations,
    keep_going: impl Fn() -> bool,
) -> Result<Vec<Result<InstalledManifest, String>>, String> {
    let mut manifests = Vec::new();
    storage::safe(&loc.home)?;
    let mut visited = 0_usize;
    for (base, current) in [(loc.legacy_apps(), false), (loc.apps(), true)] {
        let entries = match storage::safe(&base).and_then(|()| match std::fs::read_dir(&base) {
            Ok(entries) => Ok(Some(entries)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!("List apps in {}: {error}", base.display())),
        }) {
            Ok(Some(entries)) => entries,
            Ok(None) => continue,
            Err(error) => {
                manifests.push(Err(error));
                continue;
            }
        };
        for entry_result in entries {
            if !keep_going() || visited >= 1000 {
                manifests.push(Err("App discovery cancelled or limit reached".into()));
                return Ok(manifests);
            }
            visited = visited.saturating_add(1);
            match app_manifest(loc, entry_result, current) {
                Ok(Some(app)) => manifests.push(Ok(app)),
                Ok(None) => (),
                Err(error) => manifests.push(Err(error)),
            }
        }
    }
    Ok(manifests)
}

fn app_manifest(
    loc: &Locations,
    entry: std::io::Result<std::fs::DirEntry>,
    current: bool,
) -> Result<Option<InstalledManifest>, String> {
    let item = entry.map_err(|error| error.to_string())?;
    let name = item.file_name();
    let kind = item.file_type().map_err(|error| error.to_string())?;
    if !kind.is_dir() && !kind.is_symlink() {
        return Ok(None); // Loose files are not applications.
    }
    let directory = item.path();
    let path = if current {
        let Some(id) = name
            .to_str()
            .filter(|candidate| metadata::identity(candidate).is_ok())
        else {
            return Ok(None);
        };
        if !super::layout::claim_present(&directory, id)? {
            return Ok(None); // Never interpret an unclaimed Documents/Apps folder as ours.
        }
        let program = directory.join("Program");
        if super::layout::active(&loc.legacy_apps().join(id)) {
            return if super::layout::active(&program) {
                Err(format!(
                    "Both legacy and new packages exist for {id}; using the legacy app"
                ))
            } else {
                Ok(None)
            };
        }
        program
    } else {
        directory
    };
    storage::safe(&path)?;
    let Some(file) = storage::read(&path.join("app.toml"), metadata::FILE_LIMIT)? else {
        return Ok(None);
    };
    let value = metadata::manifest(&file.bytes)?;
    if name != std::ffi::OsStr::new(metadata::text(metadata::field(&value, "id")?, 128)?) {
        return Err("App directory must match app ID".into());
    }
    Ok(Some((path, value)))
}
pub(super) fn installed(catalog: &mut Catalog, loc: &Locations) -> Result<(), String> {
    for manifest in manifests(loc, || true)? {
        let result = (|| {
            let (path, v) = manifest?;
            let id = metadata::text(metadata::field(&v, "id")?, 128)?;
            let entry = path.join(metadata::manifest_entry(&v)?);
            let executable = storage::read(&entry, metadata::FILE_LIMIT)?;
            let native = metadata::field(&v, "runtime")? == "rust";
            let native_ready = executable.is_some_and(|file| !native || file.mode & 0o111 != 0);
            let launch = loc.state.join("launchers").join(id);
            let available =
                storage::read(&launch, metadata::FILE_LIMIT)?.is_some_and(|d| d.mode & 0o111 != 0);
            let pending = storage::read(&path.join(".installation-pending"), 1024)?.is_some();
            Ok(Some(AppEntry {
                source: crate::app::AppSource::AppCenter,
                id: id.into(),
                name: metadata::text(metadata::field(&v, "name")?, 1000)?.into(),
                icon: Some(path.join("icon.png")),
                manifest: AppManifest {
                    entry: launch,
                    tor: crate::tor::Requirement::parse(&v)?,
                    ..AppManifest::default()
                },
                unavailable: if pending {
                    Some("Installation incomplete; repair in App Center".into())
                } else {
                    (!available || !native_ready)
                        .then(|| "Missing executable; repair in App Center".into())
                },
            }))
        })();
        match result {
            Ok(Some(app)) => {
                // An imported alias of the installed launcher must not suppress
                // the canonical managed tile (and bypass uninstall). Explicit
                // custom shortcuts remain independent even for the same target.
                catalog.apps.retain(|old| {
                    old.source == crate::app::AppSource::Custom
                        || old.manifest.entry != app.manifest.entry
                        || old.manifest.runtime.is_some()
                        || !old.manifest.args.is_empty()
                });
                for old in &mut catalog.apps {
                    if old.id == app.id {
                        old.id = format!(
                            "vitrallis-discovered-{}",
                            storage::sha(
                                format!("{:?}:{}:{:?}", old.source, old.id, old.manifest)
                                    .as_bytes()
                            )
                        );
                    }
                }
                // Match full discovery ordering, which appends custom records
                // after installed apps. Retain custom identities across refresh.
                let index = catalog
                    .apps
                    .iter()
                    .position(|old| old.source == crate::app::AppSource::Custom)
                    .unwrap_or(catalog.apps.len());
                catalog.apps.insert(index, app);
            }
            Ok(None) => (),
            Err(e) => catalog.diagnostics.push(e),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_storage_has_no_baked_apps_and_installed_entries_deduplicate() -> Result<(), String> {
        let scratch = crate::test_support::Scratch::new().map_err(|e| e.to_string())?;
        let home = scratch.0.canonicalize().map_err(|e| e.to_string())?;
        let data = home.join("data");
        let loc = Locations {
            sources: home.join("sources.json"),
            state: data.join("vitrallis/app-center"),
            documents: home.join("Documents"),
            home,
            data,
        };
        let mut catalog = Catalog::default();
        installed(&mut catalog, &loc)?;
        assert_eq!(catalog.apps.len(), 0);
        let root = loc.legacy_apps().join("io.vitrallis.hello");
        for (name, bytes) in [
            (
                "app.toml",
                include_bytes!("../../tests/fixtures/app-center/app.toml").as_slice(),
            ),
            ("main.py", b"print('hello')".as_slice()),
        ] {
            storage::atomic(
                &root.join(name),
                &storage::FileData {
                    bytes: bytes.to_vec(),
                    mode: 0o644,
                },
            )?;
        }
        installed(&mut catalog, &loc)?;
        installed(&mut catalog, &loc)?;
        assert_eq!(catalog.apps.len(), 1);
        assert!(
            catalog
                .apps
                .first()
                .ok_or("Missing fixture element")?
                .unavailable
                .is_some()
        );
        Ok(())
    }
}

#[cfg(test)]
mod integration_tests {
    use super::super::{install, tests};
    use super::*;

    #[test]
    fn installed_manifest_supplies_identity_icon_and_launch_entry() -> Result<(), String> {
        let (_scratch, loc) = tests::locations()?;
        let (mut package, mut files) = tests::generic()?;
        package.entry = "tools/start.py".into();
        let manifest =
            String::from_utf8((*files.get("app.toml").ok_or("Missing fixture element")?).clone())
                .map_err(|e| e.to_string())?;
        drop(
            files.insert(
                "app.toml".into(),
                manifest
                    .replace("entry = \"main.py\"", "entry = \"tools/start.py\"")
                    .into_bytes(),
            ),
        );
        drop(files.insert(
            "tools/start.py".into(),
            b"print('manifest entry')\n".to_vec(),
        ));
        let checked_package = tests::inventory(package, &files);
        install::install(
            &loc,
            &install::prepare(&loc, checked_package.clone(), files)?,
        )?;
        let mut catalog = Catalog::default();
        installed(&mut catalog, &loc)?;
        assert_eq!(catalog.diagnostics, Vec::<String>::new());
        assert_eq!(catalog.apps.len(), 1);
        let app = catalog.apps.first().ok_or("Missing fixture element")?;
        assert_eq!(app.id, checked_package.id);
        assert_eq!(app.name, checked_package.name);
        assert_eq!(app.icon, Some(loc.root(&checked_package).join("icon.png")));
        assert!(app.unavailable.is_none());
        let output = std::process::Command::new(&app.manifest.entry)
            .current_dir(&loc.home)
            .output()
            .map_err(|e| e.to_string())?;
        assert!(output.status.success());
        assert_eq!(output.stdout, b"manifest entry\n");
        Ok(())
    }
}
