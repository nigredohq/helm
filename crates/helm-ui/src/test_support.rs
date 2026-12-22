//! Hooks for helm-ui's own tests under GPUI's test support.
//!
//! This module names GPUI types, so it is not part of helm-ui's public
//! interface. It exists only with the `test-support` feature, which only
//! helm-ui's dev-dependency on itself turns on.

use crate::RunOptions;
pub use crate::app::RootView;
pub use crate::editor_view::EditorView;

/// Opens the app's window in `cx`, the same way [`crate::run`] does.
pub fn open_window(cx: &mut gpui::App, options: RunOptions) -> gpui::WindowHandle<RootView> {
    crate::app::open_window(cx, options)
}

/// How many times GPUI has drawn the root view so far.
pub fn frames_drawn(view: &RootView) -> usize {
    view.frames
}
