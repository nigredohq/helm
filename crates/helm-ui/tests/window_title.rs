#![cfg(target_os = "macos")]
//! The window's title for macOS follows the file (T-213). `bench/compare`
//! reads it to know that a file is open.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::fs;

use gpui::{TestAppContext, VisualTestContext};
use helm_editor::Request;
use helm_ui::test_support::{open_window, request};
use helm_ui::{RunOptions, WINDOW_TITLE};

#[gpui::test]
fn the_macos_title_is_the_files_name(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("one.rs");
    fs::write(&path, "text").expect("write");
    let options = RunOptions {
        path: Some(path),
        ..RunOptions::default()
    };
    let window = cx.update(|cx| open_window(cx, options));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    assert_eq!(cx.window_title().as_deref(), Some(WINDOW_TITLE));
    cx.run_until_parked();
    assert_eq!(cx.window_title().as_deref(), Some("one.rs"));

    let save_as = Request::Save {
        path: Some(dir.path().join("two.rs")),
        force: false,
    };
    let folder = Request::Open {
        path: Some(dir.path().to_owned()),
        force: false,
    };
    // The folder doesn't open, so the window keeps its file.
    for request_to_send in [save_as, folder] {
        view.update_in(cx, |view, window, cx| {
            request(view, request_to_send, window, cx);
        });
        cx.run_until_parked();
        assert_eq!(cx.window_title().as_deref(), Some("two.rs"));
    }
}
