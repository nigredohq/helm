//! T-202 acceptance tests: each way `load` and `save` can fail returns its
//! documented `FileError` variant, and a failed save leaves the target
//! untouched with no temp file left behind (NF-8). On Unix, a save keeps
//! the file's permission bits and writes through a symlink.

use std::fs;
use std::path::Path;

use helm_project::file::{self, FileError};
use helm_text::{ByteOrder, DecodeError, FileFormat};

/// The names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("read dir")
        .map(|entry| {
            entry
                .expect("dir entry")
                .file_name()
                .into_string()
                .expect("UTF-8 name")
        })
        .collect();
    names.sort();
    names
}

/// Writes `bytes` to a file in a new temp directory and loads it.
fn load_bytes(bytes: &[u8]) -> Result<file::Loaded, FileError> {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    fs::write(&path, bytes).expect("write fixture");
    file::load(&path)
}

#[track_caller]
fn assert_decode_error(bytes: &[u8], expected: DecodeError) {
    match load_bytes(bytes) {
        Err(FileError::Decode(error)) => assert_eq!(error, expected),
        other => panic!("expected FileError::Decode({expected:?}), got {other:?}"),
    }
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn load_a_missing_path() {
    let dir = tempfile::tempdir().expect("temp dir");
    let result = file::load(&dir.path().join("missing.txt"));
    assert!(matches!(result, Err(FileError::NotFound)), "got {result:?}");
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn load_a_directory() {
    let dir = tempfile::tempdir().expect("temp dir");
    let result = file::load(dir.path());
    assert!(
        matches!(result, Err(FileError::IsDirectory)),
        "got {result:?}"
    );
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn load_utf16_with_a_bom() {
    assert_decode_error(
        b"\xFF\xFEa\0b\0",
        DecodeError::Utf16 {
            byte_order: ByteOrder::LittleEndian,
            bom: true,
        },
    );
    assert_decode_error(
        b"\xFE\xFF\0a\0b",
        DecodeError::Utf16 {
            byte_order: ByteOrder::BigEndian,
            bom: true,
        },
    );
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn load_utf16_without_a_bom() {
    assert_decode_error(
        b"h\0i\0\n\0",
        DecodeError::Utf16 {
            byte_order: ByteOrder::LittleEndian,
            bom: false,
        },
    );
    assert_decode_error(
        b"\0h\0i\0\n",
        DecodeError::Utf16 {
            byte_order: ByteOrder::BigEndian,
            bom: false,
        },
    );
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn load_invalid_utf8() {
    assert_decode_error(b"ok \xFF bad", DecodeError::InvalidUtf8 { offset: 3 });
    // The offset counts the BOM.
    assert_decode_error(
        b"\xEF\xBB\xBFab\xC3",
        DecodeError::InvalidUtf8 { offset: 5 },
    );
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn save_into_a_missing_directory() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("missing").join("file.txt");
    let result = file::save(&path, "x", FileFormat::default());
    assert!(matches!(result, Err(FileError::NotFound)), "got {result:?}");
    assert_eq!(names(dir.path()), Vec::<String>::new());
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn save_to_a_directory() {
    let dir = tempfile::tempdir().expect("temp dir");
    let target = dir.path().join("sub");
    fs::create_dir(&target).expect("create sub dir");
    let result = file::save(&target, "x", FileFormat::default());
    assert!(
        matches!(result, Err(FileError::IsDirectory)),
        "got {result:?}"
    );
    assert!(target.is_dir(), "the directory is still there");
    assert_eq!(names(dir.path()), vec!["sub".to_owned()]);
    assert_eq!(names(&target), Vec::<String>::new());
}

#[cfg(unix)]
mod unix {
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::thread;
    use std::time::Duration;

    use helm_project::file::{self, FileError};
    use helm_text::FileFormat;

    use super::names;

    /// Sets the permission bits of `path`.
    fn chmod(path: &std::path::Path, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod");
    }

    /// The permission bits of `path`, without the file type.
    fn mode(path: &std::path::Path) -> u32 {
        fs::metadata(path).expect("metadata").permissions().mode() & 0o7777
    }

    #[test]
    #[ignore = "T-202: not implemented yet"]
    fn a_failed_save_leaves_the_original_and_no_temp_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("file.txt");
        fs::write(&path, b"original\r\n").expect("write fixture");
        let before = fs::metadata(&path)
            .expect("metadata")
            .modified()
            .expect("mtime");
        // Make sure a write would move the modification time.
        thread::sleep(Duration::from_millis(20));

        chmod(dir.path(), 0o555);
        // Root ignores directory permissions, so the save would succeed.
        // Skip rather than report a false failure.
        let probe = dir.path().join(".probe");
        if fs::write(&probe, b"").is_ok() {
            let _ = fs::remove_file(&probe);
            chmod(dir.path(), 0o755);
            eprintln!("skipped: this user can write to a read-only directory");
            return;
        }

        let result = file::save(&path, "replaced\n", FileFormat::default());
        let after_names = names(dir.path());
        chmod(dir.path(), 0o755);

        assert!(
            matches!(result, Err(FileError::PermissionDenied)),
            "got {result:?}"
        );
        assert_eq!(fs::read(&path).expect("read original"), b"original\r\n");
        let after = fs::metadata(&path)
            .expect("metadata")
            .modified()
            .expect("mtime");
        assert_eq!(after, before, "modification time");
        assert_eq!(
            after_names,
            vec!["file.txt".to_owned()],
            "no temp file left"
        );
    }

    #[test]
    #[ignore = "T-202: not implemented yet"]
    fn load_an_unreadable_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("file.txt");
        fs::write(&path, b"secret\n").expect("write fixture");
        chmod(&path, 0o000);
        // Root reads any file. Skip rather than report a false failure.
        if fs::read(&path).is_ok() {
            chmod(&path, 0o644);
            eprintln!("skipped: this user can read a mode 000 file");
            return;
        }
        let result = file::load(&path);
        chmod(&path, 0o644);
        assert!(
            matches!(result, Err(FileError::PermissionDenied)),
            "got {result:?}"
        );
    }

    #[test]
    #[ignore = "T-202: not implemented yet"]
    fn a_save_keeps_the_permission_bits() {
        let dir = tempfile::tempdir().expect("temp dir");
        for bits in [0o600, 0o640, 0o755, 0o700] {
            let path = dir.path().join(format!("file-{bits:o}"));
            fs::write(&path, b"before\n").expect("write fixture");
            chmod(&path, bits);
            file::save(&path, "after\n", FileFormat::default()).expect("save");
            assert_eq!(mode(&path), bits, "mode after saving a {bits:o} file");
            assert_eq!(fs::read(&path).expect("read back"), b"after\n");
        }
    }

    #[test]
    #[ignore = "T-202: not implemented yet"]
    fn a_save_through_a_symlink_writes_the_target_and_keeps_the_link() {
        let dir = tempfile::tempdir().expect("temp dir");
        let target = dir.path().join("target.txt");
        let link = dir.path().join("link.txt");
        fs::write(&target, b"before\n").expect("write target");
        chmod(&target, 0o640);
        symlink("target.txt", &link).expect("symlink");

        let loaded = file::load(&link).expect("load through the link");
        assert_eq!(loaded.text, "before\n");
        file::save(&link, "after\n", loaded.format).expect("save through the link");

        let link_meta = fs::symlink_metadata(&link).expect("link metadata");
        assert!(
            link_meta.file_type().is_symlink(),
            "the link is still a link"
        );
        assert_eq!(
            fs::read_link(&link).expect("read link"),
            std::path::Path::new("target.txt"),
            "the link still points at the same target"
        );
        assert_eq!(fs::read(&target).expect("read target"), b"after\n");
        assert_eq!(mode(&target), 0o640, "the target keeps its mode");
        assert_eq!(
            names(dir.path()),
            vec!["link.txt".to_owned(), "target.txt".to_owned()],
            "no temp file left"
        );
    }

    #[test]
    #[ignore = "T-202: not implemented yet"]
    fn a_save_through_a_symlink_to_another_directory() {
        // The temp file goes next to the target, not next to the link.
        let link_dir = tempfile::tempdir().expect("link dir");
        let target_dir = tempfile::tempdir().expect("target dir");
        let target = target_dir.path().join("target.txt");
        let link = link_dir.path().join("link.txt");
        fs::write(&target, b"before\n").expect("write target");
        symlink(&target, &link).expect("symlink");

        // A read-only link directory still lets the save through, because
        // the save only writes in the target's directory.
        chmod(link_dir.path(), 0o555);
        let result = file::save(&link, "after\n", FileFormat::default());
        chmod(link_dir.path(), 0o755);
        result.expect("save through the link");

        assert!(
            fs::symlink_metadata(&link)
                .expect("link metadata")
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read(&target).expect("read target"), b"after\n");
        assert_eq!(names(link_dir.path()), vec!["link.txt".to_owned()]);
        assert_eq!(names(target_dir.path()), vec!["target.txt".to_owned()]);
    }
}
