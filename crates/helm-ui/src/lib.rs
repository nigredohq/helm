//! GPUI views: editor, tabs and splits, file tree, finder, terminal and agent panels.
//!
//! # The entry point (T-201)
//!
//! [`run`] is the one function `helm` calls. It takes [`RunOptions`], which
//! hold only std and Helm types, and opens the app's window. No GPUI type
//! appears in [`run`], [`RunOptions`] or [`RunError`], so `helm` never
//! depends on `gpui`.
//!
//! GPUI is a macOS-only dependency. Every module that names a GPUI type is
//! behind `#[cfg(target_os = "macos")]`. On every other platform [`run`]
//! returns [`RunError::NoWindowOnPlatform`] and opens nothing.
//!
//! # The window
//!
//! One window, [`DEFAULT_WINDOW_SIZE`] points in size, centred on the main
//! display. Its title for macOS is the file's name, or [`WINDOW_TITLE`] if it
//! has no file. Helm draws its title row, with macOS's window buttons on top. The editor view is in a card below it.
//!
//! # The editor view (T-204)
//!
//! [`layout`] works out which lines show and where text and selections go on
//! them. It names no GPUI type, so its tests and benchmarks run on every
//! platform. The macOS view shapes and paints what it says.
//!
//! # Line numbers (T-215)
//!
//! The view draws a number left of each visible line, and a background behind
//! each line with a cursor. The numbers' column is as wide as the last line's
//! number needs, so an edit can move the code sideways and a scroll can't.
//! GPUI's own cache keeps the numbers' layouts from one frame to the next.
//!
//! # Keyboard input (T-205)
//!
//! Every key-down becomes a `helm_editor::KeyEvent` and goes through one
//! `Dispatcher` with VS Code's or Vim's keymap. A key bound to a command stops there.
//! A key that only types goes on to macOS, and its text comes back as the
//! next section says. Losing the window's focus drops a half-typed chord.
//!
//! GPUI 0.2.2 calls the key-down handler first for a key that types text, and
//! for any key with Ctrl or Fn. Another key with no text, such as an arrow or
//! Cmd+Z, goes to macOS's input context first. So does every key while an
//! input method is composing. The input context can keep the key, and otherwise
//! the handler gets it.
//!
//! # Composed text (T-208)
//!
//! The root view is GPUI's input handler, so macOS types into Helm through
//! its input methods, dead keys, accent menu and emoji picker. While one of
//! them composes, the marked text is only in the editor view, drawn over the
//! text at every cursor. A commit is one dispatch of a key event with the
//! text, on a key no keymap binds. So it goes in at every cursor in one undo
//! step, and a mode that doesn't type drops it.
//!
//! macOS counts in UTF-16 units and knows one selection, so it gets the
//! primary one. A range it replaces moves to every other cursor, and stays on
//! that cursor's line.
//!
//! Escape, losing focus and the close button drop the marked text. GPUI 0.2.2
//! can't tell the input method, which may keep its own copy.
//!
//! # The clipboard (T-209)
//!
//! Cut, copy and paste are `helm-ui`'s own commands. A copy is a
//! `helm_editor::Request::SetClipboard`, as Vim's `"+y` is. Before each key,
//! and when the window becomes active, Helm compares `NSPasteboard`'s change
//! count with the one it saw last. It reads the clipboard only when they
//! differ, and tells the `Session`, whose `+` register is the clipboard.
//!
//! # The mouse (T-209)
//!
//! [`layout::hit_test`] turns a point into a byte, and names no GPUI type. A
//! click drops a half-typed chord and the marked text, and doesn't scroll the
//! view. A drag past the top or the bottom does, for as long as it stays there.
//!
//! # Vim and the settings file (T-211)
//!
//! [`settings::Settings`] is what the file in [`RunOptions::settings`] says.
//! `helm` finds the file and brings the function that reads its text. A worker
//! reads it at launch, each time the window becomes active, and after a save.
//! Keys do nothing until the first read is done, so none runs in the wrong
//! keymap. A file that is wrong keeps the last good settings and shows why.
//!
//! `vim_mode` picks the keymap. A switch drops a half-typed command and ends
//! the open undo group. The mode of the window's `KeyState` gives the shape of
//! the cursors, which [`layout::drawn_cursors`] places. The status row shows
//! the mode or the command line, the last error, and the keys typed so far.
//!
//! `:w path` doesn't replace another file without `!`.
//!
//! # Scrolling (T-206)
//!
//! [`layout::ScrollPosition`] holds where the view is scrolled to and where
//! it stops. The wheel and the trackpad move the view and leave the cursors.
//! After a key that changed the text or the selections, the view scrolls just
//! enough to show the primary cursor. Page Up and Page Down are `helm-ui`'s
//! own commands, because `helm-editor` doesn't know the viewport's height.
//!
//! # Colors (T-214)
//!
//! [`theme::Theme`] holds the light and the dark colors. The window follows
//! macOS's appearance. A shaped line holds its color, so a change of theme
//! shapes the visible lines again.
//!
//! # Opening, saving and closing a file (T-207)
//!
//! The window holds one buffer. It opens at once on an empty one, and
//! [`RunOptions::path`]'s text replaces that when a worker has loaded it.
//! `helm_project::file` does every load and save, on GPUI's background
//! executor. Keys do nothing while a file loads, since its text would replace
//! what they typed.
//!
//! Every save is a `helm_editor::Request::Save`, from Cmd+S or from Vim's
//! `:w`. It writes a snapshot, so typing goes on meanwhile. The buffer is
//! modified when its version isn't the one last loaded or saved. Undoing back
//! to the saved text gives a new version, so the marker stays on.
//!
//! Requests run one at a time, in the order they came, and the first that
//! fails drops the rest. Closing, or opening another file, therefore waits for
//! the saves before it, and then asks if the buffer is still modified.
//!
//! [`run`] marks the main thread with `helm_project::ui_thread::mark`, so in a
//! debug build a load or save on it panics.
//!
//! # The first-frame callback
//!
//! With [`RunOptions::exit_after_first_frame`] set, the root view uses GPUI
//! 0.2.2's `Window::on_next_frame` during its first render. Opening the
//! window builds its scene. The next frame request runs callbacks before
//! presenting the scene to Metal, so that callback schedules the quit for
//! the following request. NF-3 times process exit after this submission.
//! GPUI exposes no callback for the moment the display shows the frame.
//!
//! # Timing keys and frames (T-213)
//!
//! With the `perf-probe` feature, `perf_probe` runs a script in the real app
//! and reports how long each key or frame took. No shipped build has it.
//!
//! # How the app quits on macOS
//!
//! GPUI 0.2.2 quits by sending `terminate:` to `NSApplication`, and AppKit
//! ends the process from inside that call with exit code 0. So on macOS,
//! [`run`] does not return once the app has started: the process ends when
//! the app quits.
//!
//! macOS can also quit the app itself, from the Dock or at logout. GPUI 0.2.2
//! has no way to refuse that, so it loses unsaved changes without asking.

use std::error::Error;
use std::fmt;
use std::path::PathBuf;

use settings::SettingsSource;

pub mod layout;
pub mod settings;
pub mod theme;

#[cfg(target_os = "macos")]
mod app;

#[cfg(target_os = "macos")]
mod clipboard;

#[cfg(target_os = "macos")]
mod editor_view;

#[cfg(target_os = "macos")]
mod files;

#[cfg(target_os = "macos")]
mod ime;

#[cfg(target_os = "macos")]
mod input;

#[cfg(feature = "perf-probe")]
pub mod perf_probe;

#[cfg(target_os = "macos")]
mod mouse;

#[cfg(target_os = "macos")]
mod save_prompt;

#[cfg(target_os = "macos")]
mod vim;

#[cfg(all(target_os = "macos", feature = "test-support"))]
#[doc(hidden)]
pub mod test_support;

/// The window's title while it has no file.
pub const WINDOW_TITLE: &str = "Helm";

/// The window's default content size in points, width then height.
pub const DEFAULT_WINDOW_SIZE: (f32, f32) = (1024.0, 768.0);

/// What [`run`] does. Only std and Helm types.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    /// The file to open. A path that doesn't exist opens an empty buffer, and
    /// the first save creates the file. `None` opens an empty buffer with no
    /// file. A relative path is relative to the working directory.
    pub path: Option<PathBuf>,
    /// Quit with exit code 0 as soon as the first frame has been drawn. NF-3's
    /// startup measurement times this. See the crate docs for the exact
    /// moment.
    pub exit_after_first_frame: bool,
    /// The settings file. `None` means the defaults.
    pub settings: Option<SettingsSource>,
}

/// Why [`run`] could not run the app.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RunError {
    /// Helm has no window on this platform yet. Every platform but macOS
    /// returns this.
    NoWindowOnPlatform,
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoWindowOnPlatform => f.write_str("Helm has no window on this platform yet"),
        }
    }
}

impl Error for RunError {}

/// Runs the app with `options`.
///
/// On macOS it opens the window and runs until the app quits, and the process
/// ends when it does (see the crate docs). On every other platform it returns
/// [`RunError::NoWindowOnPlatform`] at once and never panics.
pub fn run(options: RunOptions) -> Result<(), RunError> {
    #[cfg(target_os = "macos")]
    {
        app::run(options, |_, _| {});
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = options;
        Err(RunError::NoWindowOnPlatform)
    }
}
