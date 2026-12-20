use super::*;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    io::Write,
    time::{Duration, Instant},
};

struct Mock {
    responses: BTreeMap<String, Result<Vec<u8>, String>>,
    requests: RefCell<Vec<String>>,
}
impl Transport for Mock {
    fn fetch(&self, url: &str, limit: u64, output: &mut dyn Write) -> Result<(), String> {
        self.requests.borrow_mut().push(url.into());
        let bytes = self
            .responses
            .get(url)
            .ok_or("Unexpected network request")?
            .as_ref()
            .map_err(Clone::clone)?;
        if u64::try_from(bytes.len()).map_err(|error| error.to_string())? > limit {
            return Err("fixture exceeds download limit".into());
        }
        for chunk in bytes.chunks(2) {
            output.write_all(chunk).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
fn target() -> Result<Target, String> {
    Target::for_triple("x86_64-unknown-linux-gnu")
}
fn metadata(version: &str) -> Result<Value, String> {
    let name = target()?.artifact();
    Ok(serde_json::json!({
        "tag_name": format!("v{version}"), "draft": false, "prerelease": false,
        "assets": [{ "name": name, "state": "uploaded", "size": 5,
            "browser_download_url": format!("https://github.com/csd113/Vitrallis-Shell/releases/download/v{version}/{name}"),
            "digest": format!("sha256:{}", hex_digest(&Sha256::digest(b"shell"))) }]
    }))
}
fn mock(releases: &[Value]) -> Result<Mock, serde_json::Error> {
    Ok(Mock {
        responses: BTreeMap::from([(
            format!("{}?per_page=100&page=1", release::API),
            Ok(serde_json::to_vec(releases)?),
        )]),
        requests: RefCell::default(),
    })
}
pub fn release() -> Result<Release, String> {
    release::select(
        &metadata("1.0.0")?,
        Version::new(1, 0, 0),
        target()?.artifact(),
    )
}

#[test]
fn versions_use_semantic_precedence_and_ignore_drafts_prereleases()
-> Result<(), Box<dyn std::error::Error>> {
    for (current, newest, available) in [
        ("1.0.0", "1.0.0", false),
        ("1.9.0", "1.10.0", true),
        ("2.0.0", "1.99.0", false),
        ("1.0.0-beta.10", "1.0.0", true),
        ("1.0.0+local", "1.0.0+release", false),
        ("0.9.0", "1.0.0", true),
    ] {
        let transport = mock(&[metadata(newest)?])?;
        let state = check(&transport, current, target)?;
        assert_eq!(
            matches!(state, State::Available(_)),
            available,
            "{current} / {newest}"
        );
        assert!(matches!(state, State::Available(_) | State::Current));
    }
    let mut draft = metadata("99.0.0")?;
    *draft
        .get_mut("draft")
        .ok_or("Missing release fixture field")? = true.into();
    let mut pre = metadata("98.0.0")?;
    *pre.get_mut("prerelease")
        .ok_or("Missing release fixture field")? = true.into();
    let transport = mock(&[
        metadata("1.9.0")?,
        draft,
        metadata("1.10.0")?,
        pre,
        metadata("3.0.0-beta.1")?,
    ])?;
    let State::Available(release) = check(&transport, "1.0.0", target)? else {
        return Err("missing update".into());
    };
    assert_eq!(release.version, Version::new(1, 10, 0));
    Ok(())
}

#[test]
fn beta_builds_receive_published_previews_without_downgrades()
-> Result<(), Box<dyn std::error::Error>> {
    for (current, newest, available) in [
        ("1.0.0-beta", "1.0.0-beta-2", true),
        ("1.0.0-beta-2", "1.0.0-beta", false),
        ("1.0.0-beta-2", "1.0.0-beta-2", false),
        ("0.1.0-beta.1", "0.1.0-beta.2", true),
        ("0.1.0-beta.2", "0.1.0-beta2.1", true),
        ("0.1.0-beta2.1", "0.1.0-beta.2", false),
        ("0.1.0-beta.2", "0.1.0-beta.10", true),
        ("0.1.0-beta.10", "0.1.0-beta.2", false),
        ("0.1.0-beta.2", "0.1.0-beta.2", false),
        ("0.1.0-beta.2+old", "0.1.0-beta.2+new", false),
        ("0.1.0-beta.2", "0.1.0-rc.1", true),
        ("0.1.0-beta.2", "0.1.0", true),
    ] {
        for flagged in [false, true] {
            let mut value = metadata(newest)?;
            *value
                .get_mut("prerelease")
                .ok_or("Missing release fixture field")? = flagged.into();
            let state = check(&mock(&[value])?, current, target)?;
            assert_eq!(
                matches!(state, State::Available(_)),
                available,
                "{current} / {newest}"
            );
            assert!(matches!(state, State::Available(_) | State::Current));
        }
    }
    let mut draft = metadata("99.0.0-beta.1")?;
    *draft
        .get_mut("draft")
        .ok_or("Missing release fixture field")? = true.into();
    let mut beta = metadata("0.1.0-beta.10")?;
    *beta
        .get_mut("prerelease")
        .ok_or("Missing release fixture field")? = true.into();
    let transport = mock(&[beta, draft.clone(), metadata("0.1.0-beta.2")?])?;
    let State::Available(release) = check(&transport, "0.1.0-beta.1", target)? else {
        return Err("missing beta update".into());
    };
    assert_eq!(release.version, Version::parse("0.1.0-beta.10")?);
    assert!(check(&mock(&[draft])?, "0.1.0-beta.1", target).is_err());
    assert!(check(&transport, "0.1.0", target).is_err());
    let mut invalid = metadata("0.1.0-beta.2")?;
    *invalid
        .get_mut("prerelease")
        .ok_or("Missing release fixture field")? = "true".into();
    assert!(check(&mock(&[invalid])?, "0.1.0-beta.1", target).is_err());
    Ok(())
}

#[test]
fn armhf_beta_selects_the_standard_arm_artifact_and_verifies_download()
-> Result<(), Box<dyn std::error::Error>> {
    let arm = || Target::for_triple("armv7-unknown-linux-gnueabihf");
    let name = arm()?.artifact();
    assert_eq!(
        name,
        "vitrallis-armv7-unknown-linux-gnueabihf-glibc2.36-wayland-v2.vtrbundle"
    );
    let mut value = metadata("0.1.0-beta.2")?;
    *value
        .get_mut("prerelease")
        .ok_or("Missing release fixture field")? = true.into();
    assert!(check(&mock(&[value.clone()])?, "0.1.0-beta.1", arm).is_err());
    *value
        .pointer_mut("/assets/0/name")
        .ok_or("Missing asset field fixture")? = name.clone().into();
    let url =
        format!("https://github.com/csd113/Vitrallis-Shell/releases/download/v0.1.0-beta.2/{name}");
    *value
        .pointer_mut("/assets/0/browser_download_url")
        .ok_or("Missing asset field fixture")? = url.clone().into();
    let mut migration = value.clone();
    *migration
        .pointer_mut("/assets/0/name")
        .ok_or("Missing name")? = name.replace("-wayland-v2", "-wayland-v3").into();
    *migration
        .pointer_mut("/assets/0/browser_download_url")
        .ok_or("Missing URL")? = url.replace("-wayland-v2", "-wayland-v3").into();
    let mut next = migration.clone();
    *next.get_mut("tag_name").ok_or("Missing tag")? = "v0.1.0-beta.3".into();
    *next
        .pointer_mut("/assets/0/browser_download_url")
        .ok_or("Missing URL")? = url
        .replace("-wayland-v2", "-wayland-v3")
        .replace("beta.2", "beta.3")
        .into();
    let hop = check(&mock(&[next.clone(), value.clone()])?, "0.1.0-beta.1", arm)?;
    assert!(
        matches!(hop, State::Available(ref selected) if selected.version.to_string() == "0.1.0-beta.2")
    );
    assert!(matches!(
        check(&mock(&[next, value.clone()])?, "0.1.0-beta.2", arm)?,
        State::InstallerRequired(_)
    ));
    let listing = mock(&[migration])?;
    let notice = check(&listing, "0.1.0-beta.1", arm)?;
    assert!(matches!(notice, State::InstallerRequired(_)));
    assert!(notice.detail().contains("0.1.0-beta.2"));
    assert!(
        notice
            .detail()
            .contains("github.com/csd113/Vitrallis-Shell/releases")
    );
    assert_eq!(listing.requests.borrow().len(), 1);
    let mut transport = mock(&[value])?;
    drop(transport.responses.insert(url, Ok(b"shell".to_vec())));
    let State::Available(release) = check(&transport, "0.1.0-beta.1", arm)? else {
        return Err("missing ARMv7 beta update".into());
    };
    assert_eq!(release.name, name);
    let scratch = crate::test_support::Scratch::new()?;
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(scratch.0.join("download"))?;
    let mut samples = Vec::new();
    let _download_digest = download(&transport, &release, &mut file, &mut |state| {
        samples.push(state);
    })?;
    assert!(matches!(
        samples.as_slice(),
        [
            State::Downloading {
                received: 2,
                total: 5
            },
            State::Downloading {
                received: 4,
                total: 5
            },
            State::Downloading {
                received: 5,
                total: 5
            },
            State::Installing,
        ]
    ));
    assert_eq!(std::fs::read(scratch.0.join("download"))?, b"shell");
    Ok(())
}

#[test]
fn invalid_metadata_network_and_unsupported_builds_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    for value in [
        serde_json::json!({}),
        metadata("not-semver")?,
        metadata("01.0.0")?,
    ] {
        assert!(check(&mock(&[value])?, "0.1.0", target).is_err());
    }
    assert!(check(&mock(&[])?, "0.1.0", target).is_err());
    let transport = mock(&[metadata("1.0.0")?])?;
    assert!(check(&transport, "invalid", target).is_err());
    assert!(check(&transport, "0.1.0", || Target::for_triple("unsupported")).is_err());
    assert!(
        check(&transport, "0.1.0", || Target::for_triple(
            "aarch64-unknown-linux-gnu"
        ))
        .is_err()
    );
    for response in [
        Err("network offline".into()),
        Ok(b"not JSON".to_vec()),
        Ok(b"{}".to_vec()),
    ] {
        let mut missing_transport = mock(&[])?;
        drop(
            missing_transport
                .responses
                .insert(format!("{}?per_page=100&page=1", release::API), response),
        );
        assert!(check(&missing_transport, "0.1.0", target).is_err());
    }
    Ok(())
}

#[test]
fn artifacts_reject_foreign_urls_duplicates_missing_hashes_and_bad_sizes() -> Result<(), String> {
    for (field, value) in [
        (
            "browser_download_url",
            serde_json::json!("https://example.com/payload"),
        ),
        ("size", serde_json::json!(0_i32)),
        ("size", serde_json::json!(release::MAX_BINARY + 1)),
        ("digest", Value::Null),
        ("digest", serde_json::json!("sha256:bad")),
        ("state", serde_json::json!("new")),
    ] {
        let mut value_metadata = metadata("1.0.0")?;
        drop(
            value_metadata
                .pointer_mut("/assets/0")
                .and_then(Value::as_object_mut)
                .ok_or("Missing asset fixture")?
                .insert(field.into(), value),
        );
        assert!(
            release::select(&value_metadata, Version::new(1, 0, 0), target()?.artifact()).is_err()
        );
    }
    let mut value = metadata("1.0.0")?;
    let asset = value
        .get("assets")
        .and_then(|assets| assets.get(0))
        .ok_or("Missing asset fixture")?
        .clone();
    *value.get_mut("assets").ok_or("Missing assets fixture")? = serde_json::json!([asset, asset]);
    assert!(release::select(&value, Version::new(1, 0, 0), target()?.artifact()).is_err());
    Ok(())
}

#[test]
fn unrelated_release_assets_do_not_affect_bundle_selection() -> Result<(), String> {
    let name = target()?.artifact();
    let mut value = metadata("1.0.0")?;
    let mut assets = (*value.get("assets").ok_or("Missing fixture element")?)
        .as_array()
        .cloned()
        .unwrap_or_default();
    // Published releases also carry the project license and third-party
    // notices; they are not bundle assets and must be ignored here.
    for notice in [
        "LICENSE",
        "THIRD_PARTY_NOTICES.md",
        "THIRD_PARTY_LICENSES.txt",
    ] {
        assets.push(serde_json::json!({
            "name": notice, "state": "uploaded", "size": 4_096_i32,
            "browser_download_url": format!(
                "https://github.com/csd113/Vitrallis-Shell/releases/download/v1.0.0/{notice}")
        }));
    }
    *value
        .get_mut("assets")
        .ok_or("Missing release fixture field")? = serde_json::json!(assets);
    let selected = release::select(&value, Version::new(1, 0, 0), name.clone())?;
    assert_eq!(selected.name, name);
    Ok(())
}

#[test]
fn downloads_require_complete_verified_bytes() -> Result<(), Box<dyn std::error::Error>> {
    let scratch = crate::test_support::Scratch::new()?;
    let release = release()?;
    for (index, bytes) in [
        Ok(b"shell".to_vec()),
        Ok(b"short".to_vec()),
        Ok(b"sh".to_vec()),
        Err("connection interrupted".into()),
    ]
    .into_iter()
    .enumerate()
    {
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(scratch.0.join(index.to_string()))?;
        let transport = Mock {
            responses: BTreeMap::from([(release.binary.url.clone(), bytes)]),
            requests: RefCell::default(),
        };
        assert_eq!(
            download(&transport, &release, &mut file, &mut |_| {}).is_ok(),
            index == 0
        );
        assert_eq!(
            transport.requests.borrow().as_slice(),
            std::slice::from_ref(&release.binary.url)
        );
    }
    assert!(target()?.verify_header(b"shell").is_err());
    Ok(())
}

#[test]
fn checksum_sidecars_must_match_name_size_and_any_api_digest()
-> Result<(), Box<dyn std::error::Error>> {
    let mut release = release()?;
    let checksum = format!(
        "{}  {}\n",
        hex_digest(&Sha256::digest(b"shell")),
        release.name
    )
    .into_bytes();
    let asset = release::Asset {
        url: format!("{}.sha256", release.binary.url),
        size: u64::try_from(checksum.len())?,
        digest: None,
    };
    release.checksum = Some(asset.clone());
    let scratch = crate::test_support::Scratch::new()?;
    for (index, bytes) in [
        checksum.clone(),
        b"bad".to_vec(),
        format!("{}  {}\n", "0".repeat(64), release.name).into_bytes(),
    ]
    .into_iter()
    .enumerate()
    {
        let transport = Mock {
            responses: BTreeMap::from([
                (asset.url.clone(), Ok(bytes)),
                (release.binary.url.clone(), Ok(b"shell".to_vec())),
            ]),
            requests: RefCell::default(),
        };
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(scratch.0.join(index.to_string()))?;
        assert_eq!(
            download(&transport, &release, &mut file, &mut |_| {}).is_ok(),
            index == 0
        );
    }
    assert!(release::checksum(&checksum, "another-artifact").is_err());
    let mut bad_asset = asset;
    bad_asset.digest = Some("0".repeat(64));
    assert!(verify_bytes(&checksum, &bad_asset).is_err());
    Ok(())
}

#[test]
fn install_requires_separate_confirmation_and_never_enumerates_apps()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::{
        input::Action,
        settings::{Page, Settings},
    };
    let transport = mock(&[metadata("1.0.0")?])?;
    let mut settings = Settings::default();
    settings.show();
    settings.page(Page::Updates);
    settings.updater.state = check(&transport, "0.1.0", target)?;
    assert_eq!(settings.input(Action::SelectAndActivate(1)), None);
    assert!(settings.update_confirmation.is_some());
    assert_eq!(settings.selected, 0);
    assert_eq!(settings.input(Action::Activate), None);
    assert!(settings.update_confirmation.is_none());
    assert_eq!(settings.input(Action::SelectAndActivate(1)), None);
    assert_eq!(
        settings.input(Action::SelectAndActivate(1)),
        Some(crate::settings::Request::InstallUpdate)
    );
    assert_eq!(
        transport.requests.borrow().as_slice(),
        [format!("{}?per_page=100&page=1", release::API)]
    );
    Ok(())
}

#[test]
fn disconnected_worker_and_network_failure_are_visible_and_retryable() {
    let (sender, receiver) = mpsc::sync_channel(1);
    drop(sender);
    let mut updater = Updater {
        state: State::Checking,
        result: Some(receiver),
        ..Updater::default()
    };
    assert!(updater.poll());
    assert!(matches!(updater.state, State::Failed(_)));
    assert!(!updater.state.busy());
    assert!(!updater.poll());
}

#[test]
fn pagination_finds_newer_versions_and_never_accepts_partial_results()
-> Result<(), Box<dyn std::error::Error>> {
    let first_page = vec![metadata("1.0.0")?; 100];
    let mut transport = mock(&first_page)?;
    let second = format!("{}?per_page=100&page=2", release::API);
    drop(transport.responses.insert(
        second.clone(),
        Ok(serde_json::to_vec(&[metadata("2.0.0")?])?),
    ));
    let State::Available(release) = check(&transport, "1.0.0", target)? else {
        return Err("second-page update missing".into());
    };
    assert_eq!(release.version, Version::new(2, 0, 0));
    drop(
        transport
            .responses
            .insert(second, Err("network interrupted on page two".into())),
    );
    assert!(check(&transport, "1.0.0", target).is_err_and(|error| error.contains("page two")));
    Ok(())
}

#[test]
fn progress_counts_successful_partial_writes_only() {
    let mut output = [0_u8; 3];
    let mut samples = Vec::new();
    let mut progress = |state| samples.push(state);
    let mut sink = &mut output[..];
    let mut writer = DownloadWriter {
        output: &mut sink,
        received: 0,
        total: 5,
        progress: &mut progress,
    };
    assert!(writer.write_all(b"shell").is_err());
    assert_eq!(samples.len(), 1);
    assert!(matches!(
        samples.first(),
        Some(State::Downloading {
            received: 3,
            total: 5
        })
    ));
    assert_eq!(&output, b"she");
}

#[test]
fn polling_uses_latest_progress_and_keeps_worker_until_terminal_result()
-> Result<(), Box<dyn std::error::Error>> {
    let (sender, receiver) = mpsc::sync_channel(1);
    let mut updater = Updater {
        state: State::Checking,
        result: Some(receiver),
        ..Updater::default()
    };
    for received in [1, 2, 4] {
        *updater
            .progress
            .lock()
            .map_err(|error| format!("progress lock: {error}"))? =
            Some(State::Downloading { received, total: 5 });
    }
    assert!(updater.poll());
    assert!(matches!(
        updater.state,
        State::Downloading {
            received: 4,
            total: 5
        }
    ));
    assert!(updater.state.busy());
    assert!(!updater.poll());
    *updater
        .progress
        .lock()
        .map_err(|error| format!("progress lock: {error}"))? = Some(State::Installing);
    assert!(updater.poll());
    assert!(matches!(updater.state, State::Installing));
    sender.send(State::Failed("interrupted".into()))?;
    assert!(updater.poll());
    assert!(matches!(updater.state, State::Failed(_)));
    assert!(!updater.poll());
    Ok(())
}

#[test]
fn sizes_and_progress_use_decimal_megabytes() -> Result<(), String> {
    let mut release = release()?;
    release.binary.size = 12_500_000;
    assert!(State::Available(release).detail().contains("12.50 MB"));
    let state = State::Downloading {
        received: 2_500_000,
        total: 10_000_000,
    };
    assert_eq!(
        state.detail(),
        "Downloading shell update: 25%\n2.50 / 10.00 MB"
    );
    Ok(())
}

#[test]
fn relaunch_is_explicit_guarded_and_retryable_after_failure() {
    let mut updater = Updater::default();
    updater.request_relaunch();
    assert!(!updater.relaunch_with(
        false,
        || Ok(true),
        |_| { unreachable!("relaunch must be refused before the executable is installed") }
    ));
    updater.state = State::Installed {
        version: Version::new(1, 2, 3),
        durable: true,
        relaunch: Relaunch {
            executable: "/installed/vitrallis".into(),
            sha256: [0; 32],
        },
    };
    assert!(!updater.relaunch_with(
        false,
        || Ok(true),
        |_| { unreachable!("relaunch must be refused without an explicit request") }
    ));
    updater.request_relaunch();
    assert!(updater.relaunch_with(
        true,
        || unreachable!("blocked relaunch must leave the services running"),
        |_| { unreachable!("relaunch must be refused while an operation is in progress") }
    ));
    assert!(updater.detail().contains("Close running apps"));
    updater.request_relaunch();
    assert!(updater.relaunch_with(
        false,
        || Ok(true),
        |target| {
            assert_eq!(
                target.executable,
                std::path::Path::new("/installed/vitrallis")
            );
            Err("exec failed".into())
        }
    ));
    assert_eq!(updater.detail(), "exec failed");
    assert!(matches!(
        updater.state,
        State::Installed {
            version: _,
            durable: _,
            relaunch: _
        }
    ));
    assert!(!updater.relaunch_with(
        false,
        || Ok(true),
        |_| { unreachable!("a failed relaunch must not be attempted twice") }
    ));
    updater.request_relaunch();
    assert!(updater.relaunch_with(false, || Ok(true), |_| Ok(())));
    assert!(updater.relaunch_error.is_none());
}

#[test]
fn relaunch_waits_for_service_cleanup_and_refuses_preparation_failure() {
    let mut updater = Updater {
        state: State::Installed {
            version: Version::new(1, 2, 3),
            durable: true,
            relaunch: Relaunch {
                executable: "/installed/vitrallis".into(),
                sha256: [0; 32],
            },
        },
        ..Updater::default()
    };
    updater.request_relaunch();
    for changed in [true, false] {
        assert_eq!(
            updater.relaunch_with(
                false,
                || Ok(false),
                |_| { unreachable!("exec must wait for service children to be reaped") }
            ),
            changed
        );
        assert!(updater.relaunch_pending());
        assert!(updater.detail().contains("Finishing system operations"));
    }
    assert!(updater.relaunch_with(
        false,
        || Err("cleanup failed".into()),
        |_| unreachable!("failed preparation must refuse exec")
    ));
    assert!(!updater.relaunch_pending());
    assert_eq!(updater.detail(), "cleanup failed");
    assert!(matches!(
        updater.state,
        State::Installed {
            version: _,
            durable: _,
            relaunch: _
        }
    ));
    updater.request_relaunch();
    assert!(updater.relaunch_with(false, || Ok(true), |_| Ok(())));
    assert!(updater.relaunch_error.is_none());
    assert!(!updater.relaunch_requested);
}

#[test]
fn restore_requires_an_explicit_retryable_request() {
    let mut updater = Updater::default();
    assert!(!updater.restore_if_requested(false));
    // A blocked request reports the blocking reason and leaves the state alone.
    updater.request_restore();
    assert!(updater.restore_if_requested(true));
    assert!(updater.detail().contains("Close running apps"));
    assert!(matches!(updater.state, State::Idle));
    // Once work is in flight the live state owns the panel text instead of the
    // stale block message.
    updater.state = State::Checking;
    assert!(!updater.detail().contains("Close running apps"));
    assert!(updater.detail().contains("Checking GitHub"));
    // A failed state is not busy, so a new blocked request is still reported.
    updater.state = State::Failed("Update failed: earlier".into());
    updater.request_restore();
    assert!(updater.restore_if_requested(true));
    assert!(updater.detail().contains("Close running apps"));
    // Starting another worker clears the transient message entirely.
    updater.state = State::Current;
    updater.restore_with(|| State::Failed("Restore failed: test".into()));
    wait_for_restore(&mut updater);
    assert!(matches!(updater.state, State::Failed(_)));
    assert_eq!(updater.detail(), "Restore failed: test");
    // Terminal update states refuse the request until the shell is relaunched.
    updater.state = State::Installed {
        version: Version::new(1, 2, 3),
        durable: true,
        relaunch: Relaunch {
            executable: "/installed/vitrallis".into(),
            sha256: [0; 32],
        },
    };
    updater.request_restore();
    assert!(!updater.restore_if_requested(false));
    assert!(matches!(
        updater.state,
        State::Installed {
            version: _,
            durable: _,
            relaunch: _
        }
    ));
}

fn wait_for_restore(updater: &mut Updater) {
    let started = Instant::now();
    while matches!(updater.state, State::Restoring) && started.elapsed() < Duration::from_secs(5) {
        let _update_redraw = updater.poll();
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn restored_state_offers_the_same_guarded_relaunch_as_an_update() {
    let mut updater = Updater::default();
    updater.restore_with(|| State::Restored {
        version: None,
        durable: true,
        relaunch: Relaunch {
            executable: "/restored/vitrallis".into(),
            sha256: [7; 32],
        },
    });
    assert!(matches!(updater.state, State::Restoring));
    assert!(updater.state.busy());
    wait_for_restore(&mut updater);
    assert!(matches!(
        updater.state,
        State::Restored {
            version: None,
            durable: true,
            relaunch: _
        }
    ));
    assert!(updater.detail().contains("Relaunch required"));
    assert!(updater.detail().contains("Previous shell build restored"));
    updater.request_relaunch();
    assert!(updater.relaunch_with(
        false,
        || Ok(true),
        |target| {
            assert_eq!(
                target.executable,
                std::path::Path::new("/restored/vitrallis")
            );
            assert_eq!(target.sha256, [7; 32]);
            Ok(())
        }
    ));
    assert!(updater.relaunch_error.is_none());
    // Checking for updates waits until the restored build is running.
    updater.check();
    assert!(matches!(
        updater.state,
        State::Restored {
            version: _,
            durable: _,
            relaunch: _
        }
    ));
}

#[test]
fn failed_restore_is_visible_and_retryable() {
    let mut updater = Updater::default();
    updater.restore_with(|| State::Failed("Restore failed: integrity".into()));
    wait_for_restore(&mut updater);
    assert!(matches!(updater.state, State::Failed(_)));
    assert!(!updater.state.busy());
    assert!(updater.detail().contains("Restore failed"));
    updater.restore_with(|| State::Restored {
        version: Some(Version::new(1, 2, 3)),
        durable: true,
        relaunch: Relaunch {
            executable: "/restored/vitrallis".into(),
            sha256: [0; 32],
        },
    });
    wait_for_restore(&mut updater);
    assert!(matches!(
        updater.state,
        State::Restored {
            version: Some(_),
            durable: _,
            relaunch: _
        }
    ));
    assert_eq!(
        updater.detail(),
        "Restored Vitrallis Shell 1.2.3. Relaunch required."
    );
    // The worker seam refuses a second restore after a terminal restore state.
    updater.restore_with(|| {
        unreachable!("a restore must not start from a restored, un-relaunched state")
    });
    assert!(matches!(
        updater.state,
        State::Restored {
            version: _,
            durable: _,
            relaunch: _
        }
    ));
}
