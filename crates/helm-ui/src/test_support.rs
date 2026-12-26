//! Hooks for helm-ui's own tests under GPUI's test support.
//!
//! This module names GPUI types, so it is not part of helm-ui's public
//! interface. It exists only with the `test-support` feature, which only
//! helm-ui's dev-dependency on itself turns on.

#[cfg(feature = "perf-probe")]
use std::{cell::Cell, rc::Rc};

use std::sync::Mutex;
use std::thread::{self, ThreadId};
use std::time::Duration;

use helm_editor::{Binding, KeyState, Request, Selections};
use helm_text::FileFormat;

use crate::RunOptions;
pub use crate::app::RootView;
pub use crate::editor_view::EditorView;
pub use crate::input::key_event;
use crate::layout::{CursorStyle, DrawnCursor, ScrollPosition};
#[cfg(feature = "perf-probe")]
use crate::perf_probe::{Report, Script};
use crate::theme::Theme;

/// Opens the app's window in `cx`, the same way [`crate::run`] does.
pub fn open_window(cx: &mut gpui::App, options: RunOptions) -> gpui::WindowHandle<RootView> {
    test_window(cx, "", options)
}

/// Opens the app's window on a buffer holding `text`, with one cursor at its
/// start.
pub fn open_window_on(cx: &mut gpui::App, text: &str) -> gpui::WindowHandle<RootView> {
    test_window(cx, text, RunOptions::default())
}

fn test_window(
    cx: &mut gpui::App,
    text: &str,
    options: RunOptions,
) -> gpui::WindowHandle<RootView> {
    let window = crate::app::open_window(cx, text, options);
    window
        .update(cx, |view, _, _| view.clipboard.test_count = Some(0))
        .expect("the window is open");
    window
}

/// Puts `text` on the clipboard as another app does.
pub fn copy_elsewhere(view: &mut RootView, text: &str, cx: &mut gpui::Context<RootView>) {
    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_owned()));
    let count = view.clipboard.test_count.as_mut();
    *count.expect("a test window") += 1;
}

/// The text of the session's `+` register, as Vim's `"+p` puts it.
pub fn clipboard_register(view: &RootView) -> Option<String> {
    let register = view.session.register('+')?;
    Some(register.text(view.editor.format().newline().as_str()))
}

/// Switches the window to Vim's keymap, in normal mode.
pub fn use_vim(view: &mut RootView) {
    view.switch_keymap(true);
}

/// Reads the settings file again, as when the window becomes active.
pub fn read_settings(
    view: &mut RootView,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<RootView>,
) {
    view.read_settings(window, cx);
}

/// The shape the window's editor draws its cursors in.
pub fn cursor_style(view: &RootView, cx: &gpui::App) -> CursorStyle {
    view.view.read(cx).cursor_style()
}

/// The cursors last drawn.
pub fn cursors(view: &RootView, cx: &gpui::App) -> Vec<DrawnCursor> {
    view.view.read(cx).cursors().to_vec()
}

/// The selected byte columns last drawn, by line.
pub fn selected(view: &RootView, cx: &gpui::App) -> Vec<(usize, std::ops::Range<usize>)> {
    view.view.read(cx).selected().to_vec()
}

/// The left of the status row in Vim: the command line, or the mode.
pub fn mode_text(view: &RootView) -> Option<String> {
    view.mode_text()
}

/// The right of the status row: the keys typed of a command that needs more.
pub fn typed(view: &RootView) -> &str {
    &view.typed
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

/// The line numbers last drawn, from top to bottom, and whether each line is
/// highlighted.
pub fn line_numbers(view: &RootView, cx: &gpui::App) -> Vec<(usize, bool)> {
    view.view.read(cx).line_numbers()
}

/// Where the code starts, in points from the card's inner left edge.
pub fn code_left(view: &RootView, cx: &gpui::App) -> f32 {
    view.view.read(cx).code_left()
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
/// thread and exits with code 0 when it ends. A panic in it, or 30 seconds
/// without an end, fails the process.
pub fn run_app<F>(options: RunOptions, test: F) -> !
where
    F: AsyncFnOnce(gpui::WindowHandle<RootView>, &mut gpui::AsyncApp) + 'static,
{
    run_app_within(Duration::from_secs(30), options, test)
}

/// Does what [`run_app`] does, with `limit` in place of its 30 seconds.
pub fn run_app_within<F>(limit: Duration, options: RunOptions, test: F) -> !
where
    F: AsyncFnOnce(gpui::WindowHandle<RootView>, &mut gpui::AsyncApp) + 'static,
{
    thread::spawn(move || {
        thread::sleep(limit);
        eprintln!("the test didn't end within {limit:?}");
        std::process::exit(1);
    });
    crate::app::run(options, |window, cx| {
        cx.spawn(async move |cx| {
            test(window, cx).await;
            std::process::exit(0);
        })
        .detach();
    });
    panic!("the app quit before the test ended");
}

/// Waits, without blocking the UI thread, until `done` says so.
pub async fn wait_until(
    window: gpui::WindowHandle<RootView>,
    cx: &mut gpui::AsyncApp,
    done: impl Fn(&RootView) -> bool,
) {
    while !window
        .read_with(cx, |view, _| done(view))
        .expect("the window is open")
    {
        let tick = Duration::from_millis(5);
        cx.background_executor().timer(tick).await;
    }
}

/// Runs `script` in the window, as [`crate::perf_probe::run`] does, and
/// returns what it measured.
#[cfg(feature = "perf-probe")]
pub async fn perf_script(
    script: Script,
    window: gpui::WindowHandle<RootView>,
    cx: &mut gpui::AsyncApp,
) -> Report {
    let report = Rc::new(Cell::new(None));
    let done = report.clone();
    cx.update(|cx| {
        crate::perf_probe::start(script, window, cx, move |result| {
            done.set(Some(result.expect("the file opened")));
        });
    })
    .expect("the app is running");
    loop {
        if let Some(report) = report.take() {
            return report;
        }
        let tick = Duration::from_millis(5);
        cx.background_executor().timer(tick).await;
    }
}

static FILE_CALLS: Mutex<Vec<(&'static str, ThreadId)>> = Mutex::new(Vec::new());

/// Notes that this thread is about to run the file call `call`.
pub(crate) fn record(call: &'static str) {
    let mut calls = FILE_CALLS.lock().expect("no test panics while it holds it");
    calls.push((call, thread::current().id()));
}

/// Every load and save so far in this process, with the thread it ran on.
pub fn file_calls() -> Vec<(&'static str, ThreadId)> {
    FILE_CALLS
        .lock()
        .expect("no test panics while it holds it")
        .clone()
}

/// Has the window carry out `request`, as if a command had made it.
pub fn request(
    view: &mut RootView,
    request: Request,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<RootView>,
) {
    view.carry_out([request], window, cx);
}

/// Has the window carry out `requests`, as if one command had made them all.
pub fn requests(
    view: &mut RootView,
    requests: Vec<Request>,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<RootView>,
) {
    view.carry_out(requests, window, cx);
}

/// The title row's text.
pub fn title(view: &RootView) -> String {
    view.title()
}

/// Whether the buffer has unsaved changes.
pub fn modified(view: &RootView) -> bool {
    view.modified()
}

/// The error in the status row, if there is one.
pub fn status(view: &RootView) -> Option<&str> {
    view.status_error().map(AsRef::as_ref)
}

/// Why the file the window was opened with didn't open.
pub fn open_error(view: &RootView) -> Option<&str> {
    view.files.open_error.as_ref().map(AsRef::as_ref)
}

/// The question in the save prompt, if it is open.
pub fn question(view: &RootView) -> Option<String> {
    view.question()
}

/// The BOM and line breaks the buffer is saved with.
pub fn file_format(view: &RootView) -> FileFormat {
    view.editor.format()
}

/// The marked text, if an input method is composing.
pub fn marked(view: &RootView, cx: &gpui::App) -> Option<String> {
    let marked = view.view.read(cx).marked()?;
    Some(marked.text.clone())
}
