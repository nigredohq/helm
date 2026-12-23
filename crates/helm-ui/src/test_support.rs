//! Hooks for helm-ui's own tests under GPUI's test support.
//!
//! This module names GPUI types, so it is not part of helm-ui's public
//! interface. It exists only with the `test-support` feature, which only
//! helm-ui's dev-dependency on itself turns on.

use helm_editor::{Binding, KeyState, Selections};

use crate::RunOptions;
pub use crate::app::RootView;
pub use crate::editor_view::EditorView;
pub use crate::input::key_event;
use crate::layout::ScrollPosition;
use crate::theme::Theme;

/// Opens the app's window in `cx`, the same way [`crate::run`] does.
pub fn open_window(cx: &mut gpui::App, options: RunOptions) -> gpui::WindowHandle<RootView> {
    crate::app::open_window(cx, "", options)
}

/// Opens the app's window on a buffer holding `text`, with one cursor at its
/// start.
pub fn open_window_on(cx: &mut gpui::App, text: &str) -> gpui::WindowHandle<RootView> {
    crate::app::open_window(cx, text, RunOptions::default())
}

/// How many times GPUI has drawn the root view so far.
pub fn frames_drawn(view: &RootView) -> usize {
    view.frames
}

/// The text of the window's buffer.
pub fn text(view: &RootView) -> String {
    view.set
        .get(view.editor.buffer())
        .expect("the editor's buffer is in the set")
        .to_string()
}

/// The selections of the window's editor.
pub fn selections(view: &RootView) -> &Selections {
    view.editor.selections()
}

/// Where the window's editor view is scrolled to.
pub fn scroll(view: &RootView, cx: &gpui::App) -> ScrollPosition {
    view.view.read(cx).scroll()
}

/// The colors the window draws with.
pub fn theme(view: &RootView) -> Theme {
    view.theme
}

/// Does what the window does when macOS changes its appearance. gpui 0.2.2's
/// test window never raises that event.
pub fn set_appearance(
    view: &mut RootView,
    appearance: gpui::WindowAppearance,
    cx: &mut gpui::Context<RootView>,
) {
    view.set_appearance(appearance, cx);
}

/// The height the window's editor view last drew at, in points.
pub fn viewport_height(view: &RootView, cx: &gpui::App) -> f32 {
    view.view.read(cx).height()
}

/// The lines the window's editor view shaped since the last call.
pub fn take_shaped_lines(view: &RootView, cx: &mut gpui::App) -> Vec<usize> {
    view.view.update(cx, |view, _| view.take_shaped_lines())
}

/// The key state of the window's editor.
pub fn key_state(view: &RootView) -> &KeyState {
    &view.keys
}

/// Binds `keys` to `command` in the window's copy of the keymap. The VS Code
/// keymap has no chord, so the chord test adds one.
pub fn bind(view: &mut RootView, keys: &str, command: &str) {
    let mut keymap = view.dispatcher.keymap().clone();
    let binding = Binding::run(keys, command).expect("valid keys");
    keymap.bind(binding).expect("the binding names no mode");
    view.dispatcher.set_keymap(keymap);
}
