#![cfg(target_os = "macos")]
//! T-207 acceptance tests: `helm <path>`, in the real window.
//!
//! macOS only. Helm has no window on ubuntu-latest, where CI also runs
//! `cargo test --workspace`.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Runs `helm` with `args` until it exits, for at most 10 s, and returns its
/// exit code.
fn helm(args: &[&OsStr]) -> Option<i32> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_helm"))
        .args(args)
        .stdin(Stdio::null())
        .spawn()
        .expect("helm starts");
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("helm can be waited on") {
            return status.code();
        }
        if start.elapsed() > Duration::from_secs(10) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("helm {args:?} still running after 10 s");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[track_caller]
fn assert_draws_a_frame(path: &Path) {
    let flag = OsStr::new("--exit-after-first-frame");
    assert_eq!(helm(&[path.as_os_str(), flag]), Some(0), "{path:?}");
}

#[test]
#[ignore = "T-207: not implemented yet"]
fn an_existing_file_opens() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    fs::write(&path, "text\n").expect("write");
    assert_draws_a_frame(&path);
    let flag = OsStr::new("--exit-after-first-frame");
    assert_eq!(helm(&[flag, path.as_os_str()]), Some(0), "the flag first");
}

#[test]
#[ignore = "T-207: not implemented yet"]
fn a_missing_file_opens_and_is_not_created() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("missing.txt");
    assert_draws_a_frame(&path);
    assert!(!path.exists());
}

#[test]
#[ignore = "T-207: not implemented yet"]
fn a_directory_opens_the_window() {
    let dir = tempfile::tempdir().expect("temp dir");
    assert_draws_a_frame(dir.path());
}

/// Nothing writes to the pipe, so its load never ends. A first frame that
/// waited for the load would never come.
#[test]
#[ignore = "T-207: not implemented yet"]
fn the_first_frame_does_not_wait_for_the_load() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("pipe");
    let made = Command::new("mkfifo").arg(&path).status().expect("mkfifo");
    assert!(made.success());
    assert_draws_a_frame(&path);
}

#[test]
#[ignore = "T-207: not implemented yet"]
fn a_second_path_is_a_usage_error() {
    assert_eq!(helm(&[OsStr::new("a"), OsStr::new("b")]), Some(2));
}
