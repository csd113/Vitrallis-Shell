use super::{
    browser::Browser,
    document::{Document, MAX_BYTES},
    files,
};
use std::{
    fs, io,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> io::Result<Self> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "vitrallis-native-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path)?;
        Ok(Self(path.canonicalize()?))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("Cannot remove test directory {}: {error}", self.0.display());
        }
    }
}
#[test]
fn insertion_deletion_and_unicode_boundaries() -> io::Result<()> {
    let mut doc = Document::default();
    doc.insert("aé中🙂")?;
    assert_eq!(doc.column(), 4);
    doc.horizontal(false, false);
    doc.backspace()?;
    assert_eq!(doc.text(), "aé🙂");
    doc.edge(false, false);
    doc.delete()?;
    assert_eq!(doc.text(), "é🙂");
    assert!(doc.replace(1..2, "bad").is_err());
    assert_eq!(doc.text(), "é🙂");
    doc.select_all();
    doc.insert("replacement")?;
    assert_eq!(doc.text(), "replacement");
    assert!(doc.dirty);
    Ok(())
}
#[test]
fn line_index_tracks_edits_without_rebuilding_text() -> io::Result<()> {
    let mut doc = Document::default();
    doc.insert("one\ntwo\nthree\n")?;
    doc.place(1, 2);
    doc.newline()?;
    assert_eq!(doc.text(), "one\ntw\no\nthree\n");
    assert_eq!(doc.lines(), 5);
    doc.replace(2..8, "X\nY")?;
    assert_eq!(doc.text(), "onX\nY\nthree\n");
    assert_eq!(doc.lines(), 4);
    for (row, text) in ["onX", "Y", "three", ""].iter().enumerate() {
        assert_eq!(doc.line(row), *text);
    }
    doc.place(2, 99);
    assert_eq!(doc.column(), 5);
    doc.vertical(-1, false);
    assert_eq!(doc.column(), 1);
    Ok(())
}
#[test]
fn crlf_empty_and_no_final_newline_roundtrip() -> io::Result<()> {
    let dir = Scratch::new()?;
    for (i, content) in ["", "one", "one\ntwo\n", "one\r\ntwo", "é🙂\r\n\r\n"]
        .iter()
        .enumerate()
    {
        let path = dir.0.join(format!("{i}.txt"));
        fs::write(&path, content)?;
        let mut doc = Document::open(&path)?;
        assert!(!doc.dirty);
        doc.save(&path, false)?;
        assert_eq!(fs::read_to_string(path)?, *content);
    }
    let path = dir.0.join("crlf");
    fs::write(&path, "a\r\nb")?;
    let mut doc = Document::open(&path)?;
    doc.place(1, 0);
    doc.backspace()?;
    assert_eq!(doc.text(), "ab");
    doc.newline()?;
    assert_eq!(doc.text(), "a\r\nb");
    Ok(())
}
#[test]
fn atomic_save_replaces_inode_and_preserves_permissions() -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let dir = Scratch::new()?;
    let path = dir.0.join("note with spaces");
    fs::write(&path, "before")?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640))?;
    let before = fs::metadata(&path)?;
    let mut doc = Document::open(&path)?;
    doc.select_all();
    doc.insert("after")?;
    doc.save(&path, false)?;
    assert_eq!(fs::read_to_string(&path)?, "after");
    assert_ne!(before.ino(), fs::metadata(&path)?.ino());
    assert_eq!(fs::metadata(&path)?.mode() & 0o777, 0o640);
    assert!(!doc.dirty);
    assert_eq!(fs::read_dir(&dir.0)?.count(), 1);
    Ok(())
}
#[test]
fn failed_save_and_external_changes_keep_existing_bytes() -> io::Result<()> {
    let dir = Scratch::new()?;
    let path = dir.0.join("note");
    fs::write(&path, "original")?;
    let mut doc = Document::open(&path)?;
    doc.insert("edit")?;
    fs::write(&path, "external")?;
    assert!(doc.save(&path, false).is_err());
    assert_eq!(fs::read_to_string(&path)?, "external");
    assert!(doc.dirty);
    assert!(doc.save(&dir.0.join("missing/note"), false).is_err());
    assert!(doc.dirty);
    let new = dir.0.join("copy");
    doc.save(&new, false)?;
    assert_eq!(fs::read_to_string(new)?, "editoriginal");
    assert!(!doc.dirty);
    Ok(())
}
#[test]
fn save_as_requires_replacement_and_rejects_links() -> io::Result<()> {
    let dir = Scratch::new()?;
    let path = dir.0.join("existing");
    fs::write(&path, "keep")?;
    let mut doc = Document::default();
    doc.insert("new")?;
    assert!(doc.save(&path, false).is_err());
    assert_eq!(fs::read(&path)?, b"keep");
    let link = dir.0.join("link");
    std::os::unix::fs::symlink(&path, &link)?;
    assert!(doc.save(&link, true).is_err());
    assert!(Document::open(&link).is_err());
    let hard = dir.0.join("hard");
    fs::hard_link(&path, &hard)?;
    assert!(doc.save(&path, true).is_err());
    fs::remove_file(hard)?;
    doc.save(&path, true)?;
    assert_eq!(fs::read(&path)?, b"new");
    Ok(())
}
#[test]
fn document_size_guard_and_invalid_utf8() -> io::Result<()> {
    let dir = Scratch::new()?;
    let path = dir.0.join("large");
    let oversized = u64::try_from(MAX_BYTES)
        .map_err(io::Error::other)?
        .checked_add(1)
        .ok_or_else(|| io::Error::other("test file size overflow"))?;
    fs::File::create(&path)?.set_len(oversized)?;
    assert!(Document::open(&path).is_err());
    fs::write(&path, [0xff, 0x00])?;
    assert!(Document::open(&path).is_err());
    let mut doc = Document::default();
    doc.insert(&"x".repeat(MAX_BYTES))?;
    assert!(doc.insert("x").is_err());
    assert_eq!(doc.text().len(), MAX_BYTES);
    doc.edge(false, false);
    doc.delete()?;
    doc.insert("y")?;
    Ok(())
}
#[test]
fn directories_sort_filter_and_parent_navigation() -> io::Result<()> {
    let dir = Scratch::new()?;
    fs::create_dir(dir.0.join("z-directory"))?;
    fs::write(dir.0.join("Beta"), "")?;
    fs::write(dir.0.join("alpha"), "")?;
    fs::write(dir.0.join(".hidden"), "")?;
    let mut b = Browser::new(&dir.0)?;
    assert_eq!(
        b.entries
            .iter()
            .map(|e| e.label.as_str())
            .collect::<Vec<_>>(),
        ["z-directory", "alpha", "Beta"]
    );
    b.hidden = true;
    b.refresh()?;
    assert_eq!(b.entries.len(), 4);
    b.selected = 1;
    assert!(!b.activate()?);
    assert!(b.path.ends_with("z-directory"));
    b.parent()?;
    assert_eq!(b.path, dir.0);
    Ok(())
}
#[test]
fn failed_directory_navigation_keeps_old_listing() -> io::Result<()> {
    let dir = Scratch::new()?;
    fs::write(dir.0.join("file"), "")?;
    let mut b = Browser::new(&dir.0)?;
    assert!(b.enter(&dir.0.join("absent")).is_err());
    assert_eq!(b.path, dir.0);
    assert_eq!(b.entries.len(), 1);
    Ok(())
}
#[test]
fn folder_rename_move_and_collision_guards() -> io::Result<()> {
    let dir = Scratch::new()?;
    files::create_folder(&dir.0, "folder")?;
    assert!(files::create_folder(&dir.0, "folder").is_err());
    for name in [".", "..", "a/b", "a\\b", ""] {
        assert!(files::create_folder(&dir.0, name).is_err());
    }
    let source = dir.0.join("folder");
    let target = dir.0.join("renamed");
    files::move_entry(&source, &target)?;
    assert!(files::move_entry(&target, &target.join("inside")).is_err());
    fs::write(&source, "occupied")?;
    assert!(files::move_entry(&target, &source).is_err());
    assert_eq!(fs::read(&source)?, b"occupied");
    std::os::unix::fs::symlink(dir.0.join("missing"), dir.0.join("dangling"))?;
    assert!(files::move_entry(&source, &dir.0.join("dangling")).is_err());
    Ok(())
}
#[test]
fn stream_copy_large_file_and_never_overwrite() -> io::Result<()> {
    use std::io::Write;
    let dir = Scratch::new()?;
    let source = dir.0.join("source");
    let target = dir.0.join("target");
    let mut file = fs::File::create(&source)?;
    for _ in 0_i32..512_i32 {
        file.write_all(&[42; 8192])?;
    }
    drop(file);
    let mut calls = 0_i32;
    let mut bytes = 0;
    let buffer_size = u64::try_from(files::COPY_BUFFER).map_err(io::Error::other)?;
    files::copy_entry(&source, &target, &mut |n| {
        assert!(n >= bytes);
        assert!(n.abs_diff(bytes) <= buffer_size);
        bytes = n;
        calls = calls.saturating_add(1);
    })?;
    assert!(calls > 1_i32);
    assert_eq!(bytes, 4 * 1024 * 1024);
    assert_eq!(fs::read(&source)?, fs::read(&target)?);
    assert!(files::copy_entry(&source, &target, &mut |_| {}).is_err());
    assert!(files::copy_entry(&source, &source, &mut |_| {}).is_err());
    Ok(())
}
#[test]
fn directory_copy_failure_rolls_back_private_tree() -> io::Result<()> {
    let dir = Scratch::new()?;
    let source = dir.0.join("source");
    fs::create_dir(&source)?;
    fs::write(source.join("note"), "text")?;
    std::os::unix::fs::symlink(dir.0.join("elsewhere"), source.join("link"))?;
    let target = dir.0.join("target");
    assert!(files::copy_entry(&source, &target, &mut |_| {}).is_err());
    assert!(!target.exists());
    assert_eq!(fs::read_dir(&dir.0)?.count(), 1);
    fs::remove_file(source.join("link"))?;
    files::copy_entry(&source, &target, &mut |_| {})?;
    assert_eq!(fs::read(target.join("note"))?, b"text");
    Ok(())
}
#[test]
fn delete_requires_confirmation_and_does_not_follow_symlinks() -> io::Result<()> {
    let dir = Scratch::new()?;
    let file = dir.0.join("keep");
    fs::write(&file, "keep")?;
    assert!(files::delete(&file, false).is_err());
    assert!(file.exists());
    assert!(files::delete(&dir.0.join(".."), true).is_err());
    assert!(files::delete(&dir.0.join("."), true).is_err());
    let link = dir.0.join("link");
    std::os::unix::fs::symlink(&file, &link)?;
    files::delete(&link, true)?;
    assert!(file.exists());
    assert!(files::delete(&dir.0, true).is_err());
    files::delete(&file, true)?;
    assert!(!file.exists());
    Ok(())
}
#[test]
fn content_dispatch_is_bounded_and_does_not_execute() -> io::Result<()> {
    let dir = Scratch::new()?;
    let text = dir.0.join("no-extension");
    fs::write(&text, "Hello é🙂\n")?;
    assert_eq!(files::handler(&text)?, files::Handler::Text);
    let binary = dir.0.join("pretend.txt");
    fs::write(&binary, b"hello\0world")?;
    assert_eq!(files::handler(&binary)?, files::Handler::Properties);
    std::os::unix::fs::symlink(&text, dir.0.join("link"))?;
    assert_eq!(
        files::handler(&dir.0.join("link"))?,
        files::Handler::Properties
    );
    Ok(())
}
#[test]
fn listing_thousands_is_a_single_bounded_sorted_model() -> io::Result<()> {
    let dir = Scratch::new()?;
    for i in (0_i32..3_000_i32).rev() {
        fs::write(dir.0.join(format!("entry-{i:04}")), "")?;
    }
    let mut browser = Browser::new(&dir.0)?;
    assert_eq!(browser.entries.len(), 3000);
    assert_eq!(
        browser
            .entries
            .first()
            .ok_or_else(|| io::Error::other("empty listing"))?
            .label,
        "entry-0000"
    );
    browser.move_by(2999, 10);
    assert_eq!(browser.offset, 2990);
    browser.move_by(-2999, 10);
    assert_eq!(browser.offset, 0);
    Ok(())
}

#[test]
fn growing_copy_fails_without_publishing_and_non_utf8_paths_are_preserved() -> io::Result<()> {
    use std::{io::Write, os::unix::ffi::OsStringExt};
    let dir = Scratch::new()?;
    // Linux preserves arbitrary non-NUL filename bytes; APFS requires Unicode.
    let name = if cfg!(target_os = "linux") {
        std::ffi::OsString::from_vec(b"name-\xff".to_vec())
    } else {
        std::ffi::OsString::from("name-é")
    };
    let source = dir.0.join(name);
    fs::write(&source, vec![b'x'; files::COPY_BUFFER * 2])?;
    let target = dir.0.join("copy");
    let mut append = fs::OpenOptions::new().append(true).open(&source)?;
    let mut failure = None;
    let result = files::copy_entry(&source, &target, &mut |_| {
        if let Err(error) = append.write_all(&[b'y'; 1024]) {
            failure = Some(error);
        }
    });
    if let Some(error) = failure {
        return Err(error);
    }
    assert!(result.is_err());
    assert!(!target.exists());
    assert_eq!(fs::read_dir(&dir.0)?.count(), 1);
    let mut doc = Document::open(&source)?;
    doc.insert("UTF-8 content, OS-byte path\n")?;
    doc.save(&source, false)?;
    assert_eq!(doc.path, Some(source));
    Ok(())
}

#[test]
fn permission_errors_keep_source_and_document_unchanged() -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let dir = Scratch::new()?;
    // Root bypasses discretionary permissions; the host/unprivileged CI run covers this case.
    if fs::metadata(&dir.0)?.uid() == 0 {
        return Ok(());
    }
    let source = dir.0.join("source");
    fs::write(&source, "keep")?;
    let mut doc = Document::open(&source)?;
    doc.insert("edit")?;
    fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o500))?;
    let save = doc.save(&source, false);
    let copy = files::copy_entry(&source, &dir.0.join("copy"), &mut |_| {});
    let create = files::create_folder(&dir.0, "new");
    fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o700))?;
    assert!(save.is_err() && copy.is_err() && create.is_err());
    assert!(doc.dirty);
    assert_eq!(fs::read_to_string(source)?, "keep");
    assert_eq!(fs::read_dir(&dir.0)?.count(), 1);
    Ok(())
}

#[test]
fn cancelling_file_and_tree_copies_leaves_no_destination_or_staging()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = Scratch::new()?;
    let source = dir.0.join("source");
    fs::create_dir(&source)?;
    let file = source.join("sample");
    fs::write(&file, vec![23_u8; files::COPY_BUFFER * 2])?;
    for original in [&file, &source] {
        let destination = dir.0.join("copy");
        let control = files::TransferControl::default();
        let result = files::copy_entry_controlled(original, &destination, &control, &mut |_| {
            let _accepted = control.cancel();
        });
        assert_eq!(
            result.err().ok_or("copy unexpectedly completed")?.kind(),
            std::io::ErrorKind::Interrupted
        );
        assert!(!destination.exists());
        assert_eq!(
            fs::metadata(&file)?.len(),
            u64::try_from(files::COPY_BUFFER * 2)?
        );
        assert_eq!(fs::read_dir(&dir.0)?.count(), 1);
    }
    Ok(())
}

#[test]
fn cross_drive_file_move_verifies_bytes_and_keeps_the_original_on_cancel_or_change()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = Scratch::new()?;
    let source = dir.0.join("original");
    let destination = dir.0.join("destination");
    let bytes = vec![41_u8; files::COPY_BUFFER * 2];
    fs::write(&source, &bytes)?;
    let original = fs::symlink_metadata(&source)?;
    let target_directory = files::directory_snapshot(&destination)?;
    let canceled = files::TransferControl::default();
    let canceled_result = files::finish_cross_move(
        &source,
        &destination,
        &original,
        &target_directory,
        &canceled,
        &mut |_| {
            let _accepted = canceled.cancel();
        },
    );
    assert!(canceled_result.is_err());
    assert_eq!(fs::read(&source)?, bytes);
    assert!(!destination.exists());
    let alternative = dir.0.join("changed");
    fs::write(&alternative, b"replacement")?;
    let changed_control = files::TransferControl::default();
    let mut renamed = None;
    let changed_result = files::finish_cross_move(
        &source,
        &destination,
        &original,
        &target_directory,
        &changed_control,
        &mut |_| {
            if renamed.is_none() {
                renamed = Some(fs::rename(&alternative, &source));
            }
        },
    );
    renamed.ok_or("did not exercise source replacement")??;
    assert!(changed_result.is_err());
    assert_eq!(fs::read(&source)?, b"replacement");
    assert!(!destination.exists());
    assert_eq!(fs::read_dir(&dir.0)?.count(), 1);
    let control = files::TransferControl::default();
    fs::write(&source, &bytes)?;
    files::finish_cross_move(
        &source,
        &destination,
        &fs::symlink_metadata(&source)?,
        &target_directory,
        &control,
        &mut |_| {},
    )?;
    assert_eq!(fs::read(&destination)?, bytes);
    assert!(!source.exists());
    assert!(control.committing());
    assert!(!control.cancel());
    Ok(())
}

#[test]
#[ignore = "requires a disposable directory on a different filesystem (VITRALLIS_TEST_EXDEV_DIR)"]
fn cross_device_entrypoint_uses_exclusive_rename_and_preserves_both_at_failure()
-> Result<(), Box<dyn std::error::Error>> {
    let local = Scratch::new()?;
    let cross = std::path::PathBuf::from(
        std::env::var_os("VITRALLIS_TEST_EXDEV_DIR")
            .ok_or("Missing separate filesystem fixture")?,
    )
    .canonicalize()?;
    let other = cross.join(format!("vitrallis-exdev-{}", std::process::id()));
    fs::create_dir(&other)?;
    let run = || -> Result<(), Box<dyn std::error::Error>> {
        let bytes = vec![51_u8; files::COPY_BUFFER * 2];
        let source = local.0.join("file");
        let destination = other.join("file");
        fs::write(&source, &bytes)?;
        let raw = files::move_entry(&source, &destination)
            .err()
            .ok_or("fixture did not return EXDEV")?;
        assert_eq!(raw.kind(), std::io::ErrorKind::CrossesDevices);

        let folder = local.0.join("folder");
        fs::create_dir(&folder)?;
        fs::write(folder.join("keep"), &bytes)?;
        assert!(files::begin_move(&folder, &other.join("folder")).is_err());
        assert_eq!(fs::read(folder.join("keep"))?, bytes);

        #[cfg(unix)]
        {
            let link = local.0.join("link");
            std::os::unix::fs::symlink(&source, &link)?;
            assert!(files::begin_move(&link, &other.join("link")).is_err());
            assert!(link.is_symlink());
        }

        let collision_plan =
            files::begin_move(&source, &destination)?.ok_or("missing EXDEV collision_plan")?;
        fs::write(&destination, b"collision")?;
        assert!(
            collision_plan
                .finish(&files::TransferControl::default(), &mut |_| {})
                .is_err()
        );
        assert_eq!(fs::read(&source)?, bytes);
        assert_eq!(fs::read(&destination)?, b"collision");
        fs::remove_file(&destination)?;

        let cancel_plan =
            files::begin_move(&source, &destination)?.ok_or("missing EXDEV cancel_plan")?;
        let cancel = files::TransferControl::default();
        let stopped = cancel_plan.finish(&cancel, &mut |_| {
            let _cancelled = cancel.cancel();
        });
        assert_eq!(
            stopped.err().ok_or("cancel unexpectedly completed")?.kind(),
            std::io::ErrorKind::Interrupted
        );
        assert_eq!(fs::read(&source)?, bytes);
        assert!(!destination.exists());

        let replacement = other.join("replace");
        let moved_aside = other.join("old");
        fs::create_dir(&replacement)?;
        let blocked_target = replacement.join("file");
        let replaced_folder_plan = files::begin_move(&source, &blocked_target)?
            .ok_or("missing EXDEV directory identity plan")?;
        fs::rename(&replacement, &moved_aside)?;
        fs::create_dir(&replacement)?;
        assert!(
            replaced_folder_plan
                .finish(&files::TransferControl::default(), &mut |_| {})
                .is_err()
        );
        assert_eq!(fs::read(&source)?, bytes);
        assert!(!blocked_target.exists());
        fs::remove_dir(&replacement)?;
        fs::remove_dir(&moved_aside)?;

        let outbound_plan =
            files::begin_move(&source, &destination)?.ok_or("missing EXDEV outbound_plan")?;
        outbound_plan.finish(&files::TransferControl::default(), &mut |_| {})?;
        assert_eq!(fs::read(&destination)?, bytes);
        assert!(!source.exists());

        // Exercise a USB source too, including rename identity across directories.
        let inbound_plan =
            files::begin_move(&destination, &source)?.ok_or("missing EXDEV inbound_plan")?;
        inbound_plan.finish(&files::TransferControl::default(), &mut |_| {})?;
        assert_eq!(fs::read(&source)?, bytes);
        assert!(!destination.exists());
        assert_eq!(fs::read_dir(&other)?.count(), 0);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let locked_plan =
                files::begin_move(&source, &destination)?.ok_or("missing EXDEV locked_plan")?;
            fs::set_permissions(&local.0, fs::Permissions::from_mode(0o500))?;
            let moved = locked_plan.finish(&files::TransferControl::default(), &mut |_| {});
            fs::set_permissions(&local.0, fs::Permissions::from_mode(0o700))?;
            // This branch requires an unprivileged host. Container root may bypass mode bits.
            if let Err(error) = moved {
                assert!(error.to_string().contains("Verified copy published"));
                assert_eq!(fs::read(&source)?, bytes);
                assert_eq!(fs::read(&destination)?, bytes);
            }
        }
        Ok(())
    };
    let result = run();
    fs::remove_dir_all(other)?;
    result
}
