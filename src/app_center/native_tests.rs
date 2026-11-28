//! Real native package lifecycle; fixture compilation stays on the build host.
#![cfg(target_os = "linux")]
use super::{
    install,
    metadata::{self, Files},
    running::{self, Processes},
    tests, uninstall,
};
use std::{
    io::{BufRead, BufReader},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

fn binary(directory: &Path, version: &str) -> Result<Vec<u8>, String> {
    let output = if let Some(fixtures) = std::env::var_os("VITRALLIS_QA_NATIVE_FIXTURES") {
        PathBuf::from(fixtures).join(version)
    } else {
        let source = directory.join(format!("{version}.rs"));
        let source_text = format!(
            "fn main() {{ println!(\"{version}\"); std::thread::sleep(std::time::Duration::from_secs(60)); }}"
        );
        std::fs::write(&source, source_text).map_err(|e| e.to_string())?;
        let output = directory.join(version);
        let result = Command::new("rustc")
            .args(["--crate-name", "fixture", "-C", "strip=symbols", "-o"])
            .arg(&output)
            .arg(&source)
            .output()
            .map_err(|e| e.to_string())?;
        if !result.status.success() {
            return Err(String::from_utf8_lossy(&result.stderr).into_owned());
        }
        output
    };
    std::fs::read(output).map_err(|e| e.to_string())
}
fn package(version: &str, bytes: Vec<u8>) -> Result<(metadata::Package, Files), String> {
    let (mut p, mut files) = tests::generic()?;
    assert!(
        files.remove("main.py").is_some(),
        "replace the Python entry with a native fixture"
    );
    assert!(
        files.remove("requirements.txt").is_some(),
        "remove the Python fixture requirements"
    );
    let target = metadata::native_target();
    let manifest = format!(
        "manifest_version = 1\nname = {:?}\nid = {:?}\nversion = {:?}\nruntime = \"rust\"\n[binaries]\n{target} = \"bin/fixture\"\n[permissions]\nnetwork = false\naudio = false\nstorage = false\n",
        p.name, p.id, version
    );
    assert!(
        files
            .insert("app.toml".into(), manifest.into_bytes())
            .is_some(),
        "replace the Python manifest"
    );
    assert!(
        files.insert("bin/fixture".into(), bytes).is_none(),
        "native fixture path is new"
    );
    p.version = metadata::version(version)?;
    p.runtime = metadata::RuntimeKind::Rust([(target.into(), "bin/fixture".into())].into());
    p.entry = "bin/fixture".into();
    p.permissions = serde_json::json!({"network":false,"audio":false,"storage":false});
    Ok((tests::inventory(p, &files), files))
}
#[test]
fn native_install_launch_process_detection_update_and_uninstall() -> Result<(), String> {
    let (scratch, loc) = tests::locations()?;
    let (p, files) = package("0.1.0", binary(&scratch.0, "v1")?)?;
    install::install(&loc, &install::prepare(&loc, p.clone(), files.clone())?)?;
    let root = loc.root(&p);
    assert_eq!(
        std::fs::metadata(root.join(&p.entry))
            .map_err(|e| e.to_string())?
            .permissions()
            .mode()
            & 0o777,
        0o755
    );
    assert!(!root.join("runtime").exists());
    assert!(install::prepare(&loc, p.clone(), files)?.prepared.is_none());
    std::fs::write(root.join("saved-data"), b"keep").map_err(|e| e.to_string())?;
    run_and_close(&loc, &p, "v1")?;
    let (next, upgraded_files) = package("0.2.0", binary(&scratch.0, "v2")?)?;
    install::install(&loc, &install::prepare(&loc, next.clone(), upgraded_files)?)?;
    run_and_close(&loc, &next, "v2")?;
    uninstall::uninstall(&loc, &next)?;
    assert!(!root.join("bin/fixture").exists());
    assert_eq!(
        std::fs::read(root.join("saved-data")).map_err(|e| e.to_string())?,
        b"keep"
    );
    Ok(())
}

#[test]
fn official_places_source_move_updates_legacy_install_and_local_uninstall_works_independently()
-> Result<(), String> {
    let (scratch, loc) = tests::locations()?;
    let old_source = super::sources::Repository::parse("csd113/places")?;
    let official = super::sources::Repository::parse(super::sources::DEFAULT)?;
    let ((old, old_files), (next, next_files)) = (
        {
            let (p, f) = package("0.11.2", binary(&scratch.0, "v1")?)?;
            places_package(p, f, old_source.clone())?
        },
        {
            let (p, f) = package("0.12.0", binary(&scratch.0, "v2")?)?;
            places_package(p, f, official.clone())?
        },
    );
    let legacy = seed_legacy_places(&loc, &old, &old_files)?;
    assert_eq!(loc.root(&old), legacy);
    let mut untrusted = next.clone();
    untrusted.repository = super::sources::Repository::parse("other/source")?;
    assert!(install::check(&loc, untrusted).is_err());
    let mut wrong_package = next.clone();
    wrong_package.directory = "apps/places".into();
    assert!(install::check(&loc, wrong_package).is_err());
    let check = install::check(&loc, next.clone())?;
    assert!(check.ready);
    assert!(check.status.contains("official Vitrallis-Apps source"));
    let next_plan = install::prepare(&loc, next.clone(), next_files)?;
    assert_eq!(
        uninstall::local_package(&loc, &old.id)?.repository,
        old_source
    );
    install::install(&loc, &next_plan)?;
    assert_eq!(
        uninstall::local_package(&loc, &next.id)?.repository,
        official
    );
    assert_eq!(
        uninstall::local_package(&loc, &next.id)?.version,
        next.version
    );
    assert!(legacy.join(&next.entry).is_file());
    assert_eq!(
        std::fs::read(loc.app_data(&old.id)?.join("sentinel")).map_err(|e| e.to_string())?,
        b"keep saved data"
    );

    let (_second, removal_loc) = tests::locations()?;
    let removal_root = seed_legacy_places(&removal_loc, &old, &old_files)?;
    // Open the installed-app controls with a newer catalog row already
    // selected. The worker must keep that row but uninstall by the receipt.
    let public_row = install::check(&removal_loc, next.clone())?;
    let mut rows = vec![public_row];
    let (updates, _events) = super::mpsc::channel();
    let key = super::select_installed(&removal_loc, &old.id, &mut rows, &updates)?;
    assert_eq!(key, next.key());
    let kept_row = rows.first().ok_or("Missing catalog row")?;
    assert_eq!(kept_row.package.repository, official);
    let mut other_origin = kept_row.clone();
    other_origin.package.origin = super::sources::Repository::parse("other/catalog")?;
    assert!(super::uninstall_row(&removal_loc, &other_origin).is_err());
    assert!(removal_root.join(&old.entry).is_file());
    super::uninstall_row(&removal_loc, kept_row)?;
    assert!(!removal_root.join(&old.entry).exists());
    assert_eq!(
        std::fs::read(removal_loc.legacy_data(&old.id)?.join("sentinel"))
            .map_err(|e| e.to_string())?,
        b"keep saved data"
    );
    Ok(())
}
fn places_package(
    mut p: metadata::Package,
    mut files: Files,
    repository: super::sources::Repository,
) -> Result<(metadata::Package, Files), String> {
    let arm = if metadata::native_target() == "armv7-unknown-linux-gnueabihf" {
        "bin/fixture"
    } else {
        // The secondary target is validated but never executed on this host.
        let mut elf = vec![0; 64];
        elf.get_mut(..7)
            .ok_or("Missing ELF header")?
            .copy_from_slice(b"\x7fELF\x01\x01\x01");
        *elf.get_mut(16).ok_or("Missing ELF type")? = 2;
        *elf.get_mut(18).ok_or("Missing ELF machine")? = 40;
        elf.get_mut(36..40)
            .ok_or("Missing ELF flags")?
            .copy_from_slice(&0x0500_0400_u32.to_le_bytes());
        let _previous = files.insert("bin/arm-fixture".into(), elf);
        "bin/arm-fixture"
    };
    let manifest = format!(
        "manifest_version = 1\nname = \"Places\"\nid = \"io.vitrallis.liminalrust\"\nversion = {:?}\nruntime = \"rust\"\n[binaries]\narmv7-unknown-linux-gnueabihf = {arm:?}\n{}[permissions]\nnetwork = false\naudio = false\nstorage = false\n",
        p.version.to_string(),
        if metadata::native_target() == "armv7-unknown-linux-gnueabihf" {
            String::new()
        } else {
            format!("{} = \"bin/fixture\"\n", metadata::native_target())
        },
    );
    let _old_manifest = files.insert("app.toml".into(), manifest.into_bytes());
    p.id = "io.vitrallis.liminalrust".into();
    p.name = "Places".into();
    p.origin = super::sources::Repository::parse(super::sources::DEFAULT)?;
    p.repository = repository;
    p.runtime = metadata::RuntimeKind::parse(&metadata::manifest(
        files.get("app.toml").ok_or("No fixture manifest")?,
    )?)?;
    p.directory = "apps/places-pocketchip".into();
    Ok((tests::inventory(p, &files), files))
}
fn seed_legacy_places(
    loc: &super::storage::Locations,
    old: &metadata::Package,
    old_files: &Files,
) -> Result<PathBuf, String> {
    // Install first as an ordinary managed package, then move its fixture
    // payload to the legacy root.
    let plan = install::prepare(loc, old.clone(), old_files.clone())?;
    install::install(loc, &plan)?;
    let old_root = loc.root(old);
    let legacy = loc.legacy_apps().join(&old.id);
    std::fs::create_dir_all(loc.legacy_apps()).map_err(|error| error.to_string())?;
    std::fs::rename(&old_root, &legacy).map_err(|error| error.to_string())?;
    let launcher = loc.state.join("launchers").join(&old.id);
    // A missing generated launcher is repairable and is not user data.
    std::fs::remove_file(launcher).map_err(|error| error.to_string())?;
    let data = loc.app_data(&old.id)?;
    std::fs::create_dir_all(&data).map_err(|error| error.to_string())?;
    std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o700))
        .map_err(|error| error.to_string())?;
    std::fs::write(data.join("sentinel"), b"keep saved data").map_err(|error| error.to_string())?;
    Ok(legacy)
}
fn run_and_close(
    loc: &super::storage::Locations,
    p: &metadata::Package,
    expected: &str,
) -> Result<(), String> {
    let mut child = Command::new(loc.state.join("launchers").join(&p.id))
        .env("HOME", &loc.home)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let entry = loc.root(p).join(&p.entry);
    let result = (|| {
        let deadline = Instant::now()
            .checked_add(Duration::from_secs(5))
            .ok_or("Native fixture deadline overflow")?;
        let identities = loop {
            let identities = running::Native::default().list(&entry)?;
            if identities.iter().any(|identity| identity.pid == child.id()) {
                break identities;
            }
            if Instant::now() > deadline {
                return Err("Native app was not detected".into());
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(uninstall::uninstall(loc, p).is_err());
        // Read the version before TERM; this also proves the binary executed.
        let mut line = String::new();
        let line_bytes = BufReader::new(child.stdout.take().ok_or("stdout missing")?)
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        assert!(
            line_bytes > 0,
            "native fixture writes its version before closing"
        );
        assert_eq!(
            line.trim(),
            expected,
            "native fixture executed the selected release"
        );
        running::close(
            &running::Native::default(),
            &entry,
            &identities,
            Duration::from_secs(3),
        )
    })();
    crate::process::cleanup_child(&mut child);
    result
}

#[test]
#[ignore = "explicit isolated physical UI fixture; requires VITRALLIS_QA_HOME and prebuilt binaries"]
fn physical_native_fixture() -> Result<(), String> {
    let home = std::env::var_os("VITRALLIS_QA_HOME")
        .map(PathBuf::from)
        .ok_or("Missing isolated QA home")?;
    super::storage::safe(&home)?;
    let loc = super::storage::Locations {
        data: home.join(".local/share"),
        state: home.join(".local/share/vitrallis/app-center"),
        sources: home.join(".config/vitrallis/app-center.json"),
        documents: home.join("Documents"),
        home,
    };
    let action = std::env::var("VITRALLIS_QA_NATIVE_ACTION").map_err(|e| e.to_string())?;
    let (version, fixture) = match action.as_str() {
        "install" => ("0.1.0", "v1"),
        "update" | "uninstall" => ("0.2.0", "v2"),
        _ => return Err("Unknown QA action".into()),
    };
    let (p, files) = package(version, binary(&loc.home, fixture)?)?;
    if action == "uninstall" {
        uninstall::uninstall(&loc, &p)?;
    } else {
        if !running::Native::default()
            .list(&uninstall::installed_entry(&loc.root(&p), &p)?)?
            .is_empty()
        {
            return Err("Close the QA native app before updating".into());
        }
        install::install(&loc, &install::prepare(&loc, p, files)?)?;
    }
    eprintln!("Physical native fixture {action} passed");
    Ok(())
}
