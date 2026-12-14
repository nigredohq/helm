#![cfg(target_os = "macos")]
//! T-201 acceptance tests: the app's window under GPUI's test support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use gpui::{TestAppContext, VisualTestContext};
use helm_ui::test_support::{frames_drawn, open_window};
use helm_ui::{DEFAULT_WINDOW_SIZE, RunOptions, WINDOW_TITLE};

#[gpui::test]
#[ignore = "T-201: not implemented yet"]
fn opening_the_window_creates_one_window(cx: &mut TestAppContext) {
    assert!(
        cx.windows().is_empty(),
        "no window before the app opens one"
    );
    cx.update(|cx| open_window(cx, RunOptions::default()));
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1, "the app opens exactly one window");
}

#[gpui::test]
#[ignore = "T-201: not implemented yet"]
fn opening_the_window_draws_one_frame(cx: &mut TestAppContext) {
    let window = cx.update(|cx| open_window(cx, RunOptions::default()));
    cx.run_until_parked();
    let frames = window
        .read_with(cx, |view, _| frames_drawn(view))
        .expect("the window is open");
    assert_eq!(
        frames, 1,
        "an idle window draws its first frame and no other"
    );
}

#[gpui::test]
#[ignore = "T-201: not implemented yet"]
fn the_window_has_the_title_and_default_size(cx: &mut TestAppContext) {
    let window = cx.update(|cx| open_window(cx, RunOptions::default()));
    cx.run_until_parked();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    assert_eq!(vcx.window_title().as_deref(), Some(WINDOW_TITLE));
    let size = vcx.update(|window, _| window.viewport_size());
    assert_eq!(
        (f32::from(size.width), f32::from(size.height)),
        DEFAULT_WINDOW_SIZE,
    );
}
