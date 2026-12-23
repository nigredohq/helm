//! Hooks for helm-ui's own tests under GPUI's test support.
//!
//! This module names GPUI types, so it is not part of helm-ui's public
//! interface. It exists only with the `test-support` feature, which only
//! helm-ui's dev-dependency on itself turns on.

use std::thread::ThreadId;

use helm_editor::{Binding, KeyState, Request, Selections};
use helm_text::FileFormat;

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

/// Runs the real app on this thread, which must be the process's main one,
/// as [`crate::run`] does. Once the window is open, runs `test` on the UI
/// thread and exits with code 0 when it ends. A panic in it, or 30 s without
/// an end, fails the process.
pub fn run_app<F>(_options: RunOptions, _test: F) -> !
where
    F: AsyncFnOnce(gpui::WindowHandle<RootView>, &mut gpui::AsyncApp) + 'static,
{
    todo!()
}

/// Waits, without blocking the UI thread, until `done` says so.
pub async fn wait_until(
    _window: gpui::WindowHandle<RootView>,
    _cx: &mut gpui::AsyncApp,
    _done: impl Fn(&RootView) -> bool,
) {
    todo!()
}

/// Every load and save so far in this process, with the thread it ran on.
pub fn file_calls() -> Vec<(&'static str, ThreadId)> {
    todo!()
}

/// Has the window carry out `request`, as if a command had made it.
pub fn request(
    _view: &mut RootView,
    _request: Request,
    _window: &mut gpui::Window,
    _cx: &mut gpui::Context<RootView>,
) {
    todo!()
}

/// The title row's text.
pub fn title(_view: &RootView) -> String {
    todo!()
}

/// Whether the buffer has unsaved changes.
pub fn modified(_view: &RootView) -> bool {
    todo!()
}

/// The status row's text, if the row is there.
pub fn status(_view: &RootView) -> Option<&str> {
    todo!()
}

/// Why the file the window was opened with didn't open.
pub fn open_error(_view: &RootView) -> Option<&str> {
    todo!()
}

/// The question in the save prompt, if it is open.
pub fn question(_view: &RootView) -> Option<String> {
    todo!()
}

/// The BOM and line breaks the buffer is saved with.
pub fn file_format(_view: &RootView) -> FileFormat {
    todo!()
}
