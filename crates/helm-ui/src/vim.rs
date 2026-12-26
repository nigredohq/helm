//! Vim in the window (T-211): the settings file that turns it on, the switch
//! between keymaps, and what the status row shows.

use gpui::{
    AppContext, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    Styled, Task, Window, div, prelude::FluentBuilder, px, rgb,
};
use helm_editor::{CommandError, KeyEvent, KeyState, Request, Resolution, vim};
use helm_project::file::{self, FileError};

use crate::app::{GAP, RootView, STATUS_ROW_HEIGHT, UI_FONT, UI_TEXT_SIZE};
use crate::editor_view::{CURSOR_WIDTH, FONT_FAMILY, FONT_SIZE};
use crate::input;
use crate::layout::CursorStyle;
use crate::settings::{Settings, SettingsSource};

/// Between the parts of the status row.
const STATUS_GAP: f32 = 16.0;

/// The settings file, and how reading it goes.
#[derive(Default)]
pub(crate) struct SettingsFile {
    source: Option<SettingsSource>,
    /// The read that is running. A new one takes its place.
    reading: Option<Task<()>>,
    /// Whether a read has ended.
    read: bool,
    /// Why the last read failed.
    error: Option<SharedString>,
}

impl SettingsFile {
    pub(crate) fn new(source: Option<SettingsSource>) -> Self {
        Self {
            source,
            ..Self::default()
        }
    }
}

impl RootView {
    /// Reads the settings file on a worker and applies it. One that is wrong
    /// changes nothing but the status row.
    pub(crate) fn read_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(source) = self.settings.source.clone() else {
            return;
        };
        let read = cx.background_spawn(async move {
            match file::load(&source.path) {
                Ok(file) => (source.parse)(&file.text),
                Err(FileError::NotFound) => Ok(Settings::default()),
                Err(error) => Err(error.to_string()),
            }
        });
        self.settings.reading = Some(cx.spawn_in(window, async move |root, cx| {
            let settings = read.await;
            // It fails only if the window has closed.
            let _ = root.update(cx, |root, cx| {
                root.settings.read = true;
                let error = match settings {
                    Ok(settings) => {
                        root.set_vim(settings.vim_mode, cx);
                        None
                    }
                    Err(error) => Some(format!("Couldn't read settings.toml: {error}").into()),
                };
                if error != root.settings.error {
                    root.settings.error = error;
                    cx.notify();
                }
            });
        }));
    }

    /// Whether a key could still run in the wrong keymap, or edit a buffer
    /// that is about to go.
    pub(crate) fn blocks_keys(&self) -> bool {
        self.files.blocks_keys() || (self.settings.source.is_some() && !self.settings.read)
    }

    /// Whether the keymap is Vim's.
    pub(crate) fn vim(&self) -> bool {
        self.dispatcher.keymap().name() == vim::NAME
    }

    /// Switches to Vim's keymap or VS Code's, if it isn't on yet.
    fn set_vim(&mut self, on: bool, cx: &mut Context<Self>) {
        if on != self.vim() {
            self.cancel_marked(cx);
            self.switch_keymap(on);
            self.ex_error = None;
            self.show_keys(cx);
            cx.notify();
        }
    }

    pub(crate) fn switch_keymap(&mut self, vim: bool) {
        self.dispatcher.set_keymap(input::keymap(vim));
        self.editor.end_undo_group();
        self.dispatcher.sync(&mut self.keys);
        self.typed.clear();
    }

    /// Makes way for a key of one of `helm-ui`'s own commands, which would be
    /// the motion of a pending operator, or run on the buffer behind an open
    /// command line. Returns false if the key does nothing now.
    pub(crate) fn ready_for(&mut self, event: &KeyEvent, cx: &mut Context<Self>) -> bool {
        let line = self.keys.line().is_some();
        let waits = self.keys.operator().is_some() || !self.keys.pending().is_empty();
        if !self.vim() || !(line || waits) {
            return true;
        }
        let Some(id) = input::ui_command(event.keystroke) else {
            return true;
        };
        if line {
            return id != input::CUT && input::page_command(id).is_none();
        }
        self.cancel_keys(cx);
        true
    }

    /// Gives `event` to the editor, and keeps what the status row shows of it.
    pub(crate) fn run_key(
        &mut self,
        event: &KeyEvent,
        cx: &mut Context<Self>,
    ) -> Result<(Resolution, Vec<Request>), CommandError> {
        // GPUI's event has no time of its own. The executor's clock is the
        // system's, and tests can move it.
        let now = cx.background_executor().now();
        self.editor.set_time(now.duration_since(self.started));
        let dispatched = self.dispatcher.dispatch_in(
            &mut self.keys,
            event,
            &[],
            &mut self.editor,
            &mut self.set,
            &mut self.session,
        );
        if self.vim() {
            if is_pending(&self.keys) {
                self.typed += &match &event.text {
                    Some(text) => text.clone(),
                    None => event.keystroke.to_string(),
                };
            } else {
                self.typed.clear();
            }
            self.ex_error = match &dispatched {
                Err(error @ CommandError::Ex { .. }) => Some(error.to_string().into()),
                _ => None,
            };
            self.show_keys(cx);
        }
        dispatched
    }

    /// Drops a half-typed chord, count, operator or command line.
    pub(crate) fn cancel_keys(&mut self, cx: &mut Context<Self>) {
        self.keys.cancel();
        self.typed.clear();
        self.show_keys(cx);
    }

    /// Draws the cursor and the status row for the state the keys are in.
    pub(crate) fn show_keys(&mut self, cx: &mut Context<Self>) {
        let style = self.cursor_style();
        self.view
            .update(cx, |view, cx| view.set_cursor_style(style, cx));
        if self.vim() {
            cx.notify();
        }
    }

    pub(crate) fn cursor_style(&self) -> CursorStyle {
        if !self.vim() {
            return CursorStyle::Bar;
        }
        match self.keys.mode().as_str() {
            vim::INSERT | vim::COMMAND_LINE => CursorStyle::Bar,
            vim::VISUAL => CursorStyle::Visual,
            vim::VISUAL_LINE => CursorStyle::VisualLine,
            _ => CursorStyle::Block,
        }
    }

    pub(crate) fn is_visual(&self) -> bool {
        let style = self.cursor_style();
        matches!(style, CursorStyle::Visual | CursorStyle::VisualLine)
    }

    /// The left of the status row in Vim: the command line, or the mode.
    pub(crate) fn mode_text(&self) -> Option<String> {
        if !self.vim() {
            return None;
        }
        if let Some(line) = self.keys.line() {
            return Some(format!(":{line}"));
        }
        let mode = match self.keys.mode().as_str() {
            vim::INSERT => "Insert",
            vim::VISUAL => "Visual",
            vim::VISUAL_LINE => "Visual line",
            // An operator waits for its motion in a mode of its own.
            _ => "Normal",
        };
        Some(mode.to_owned())
    }

    /// The error the status row shows.
    pub(crate) fn status_error(&self) -> Option<&SharedString> {
        let error = self.ex_error.as_ref().or(self.files.status.as_ref());
        error.or(self.settings.error.as_ref())
    }

    /// The row under the card, if it has anything to say.
    pub(crate) fn status_row(&self) -> Option<impl IntoElement + use<>> {
        let (mode, error) = (self.mode_text(), self.status_error().cloned());
        if mode.is_none() && error.is_none() {
            return None;
        }
        let ink = rgb(self.theme.ink);
        let command_line = self.keys.line().is_some();
        let mode = mode.map(|mode| {
            let mode = div().flex_none().text_color(ink).child(mode);
            if !command_line {
                return mode.font_weight(FontWeight::MEDIUM);
            }
            let cursor = div().w(px(CURSOR_WIDTH)).h(px(16.0)).bg(ink);
            mode.flex()
                .items_center()
                .font_family(FONT_FAMILY)
                .text_size(px(FONT_SIZE))
                .child(cursor)
        });
        let error = error.map(|error| {
            let error = div().truncate().child(error);
            error.text_color(rgb(self.theme.removed))
        });
        let typed = (!self.typed.is_empty()).then(|| {
            let typed = div().flex_none().ml_auto().child(self.typed.clone());
            typed.font_family(FONT_FAMILY).text_color(ink)
        });
        Some(
            div()
                .debug_selector(|| "status-row".into())
                .flex_none()
                .h(px(STATUS_ROW_HEIGHT))
                .flex()
                .items_center()
                .gap(px(STATUS_GAP))
                .px(px(GAP))
                .font_family(UI_FONT)
                .text_size(px(UI_TEXT_SIZE))
                .when_some(mode, ParentElement::child)
                .when_some(error, ParentElement::child)
                .when_some(typed, ParentElement::child),
        )
    }
}

/// Whether the keys typed so far wait for more.
fn is_pending(keys: &KeyState) -> bool {
    !keys.pending().is_empty()
        || keys.operator().is_some()
        || keys.count().is_some()
        || keys.register().is_some()
}
