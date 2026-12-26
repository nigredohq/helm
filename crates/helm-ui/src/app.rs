//! The macOS app and its window.

use std::time::Instant;

use gpui::{
    App, AppContext, Application, Bounds, Context, ElementInputHandler, Entity, FocusHandle,
    FontWeight, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseMoveEvent,
    MouseUpEvent, ParentElement, Render, SharedString, Styled, TitlebarOptions, Window,
    WindowAppearance, WindowBounds, WindowHandle, WindowOptions, canvas, div, point,
    prelude::FluentBuilder, px, rgb, size,
};
use helm_editor::{
    Dispatcher, Editor, Key, KeyEvent, KeyState, Keystroke, Modifiers, Motion, Resolution, Session,
    editor_commands,
};
use helm_project::ui_thread;
use helm_text::{Buffer, BufferSet, FileFormat, LineEndings, Snapshot};

use crate::clipboard::Clipboard;
use crate::editor_view::EditorView;
use crate::files::Files;
use crate::input::{self, PageCommand, key_event};
use crate::layout::LINE_HEIGHT;
use crate::mouse::Drag;
use crate::save_prompt::{Answer, save_prompt};
use crate::theme::Theme;
use crate::vim::SettingsFile;
use crate::{DEFAULT_WINDOW_SIZE, RunOptions, WINDOW_TITLE};

// The window's layout, in points.
const TITLE_ROW_HEIGHT: f32 = 36.0;
/// Between the window's edges and what is in it.
pub(crate) const GAP: f32 = 12.0;
/// Centers macOS's 14 point buttons in the title row.
const WINDOW_BUTTONS_TOP: f32 = 11.0;
const TITLE_LEFT: f32 = 88.0;
/// Text that isn't code.
pub(crate) const UI_TEXT_SIZE: f32 = 12.0;
/// GPUI's name for the macOS system font.
pub(crate) const UI_FONT: &str = ".SystemUIFont";
/// The row under the card, there only while it has something to say.
pub(crate) const STATUS_ROW_HEIGHT: f32 = 36.0;
const CARD_RADIUS: f32 = 8.0;
/// What `border_1` draws.
const CARD_BORDER: f32 = 1.0;
/// Inside the card's border, above and below the text.
pub(crate) const TEXT_GAP: f32 = 10.0;
/// Inside the card's border, left of the line numbers.
pub(crate) const TEXT_LEFT: f32 = 16.0;
/// Room for the title row, the card's frame, one line of text and the status
/// row.
const MIN_WINDOW_HEIGHT: f32 =
    TITLE_ROW_HEIGHT + 2.0 * (CARD_BORDER + TEXT_GAP) + LINE_HEIGHT + STATUS_ROW_HEIGHT;

/// Runs the app, and `opened` once its window is open.
pub(crate) fn run(
    options: RunOptions,
    opened: impl FnOnce(WindowHandle<RootView>, &mut App) + 'static,
) {
    Application::new().run(move |cx| {
        ui_thread::mark();
        let window = open_window(cx, "", options);
        cx.on_window_closed(|cx| cx.quit()).detach();
        cx.activate(true);
        opened(window, cx);
    });
}

/// Opens the same window in the native app and the GPUI test platform, on a
/// buffer holding `text`. The app's is empty, and `options.path` replaces it.
pub(crate) fn open_window(cx: &mut App, text: &str, options: RunOptions) -> WindowHandle<RootView> {
    let (width, height) = DEFAULT_WINDOW_SIZE;
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            // GPUI takes both sizes. Only the height has a minimum.
            window_min_size: Some(size(px(0.0), px(MIN_WINDOW_HEIGHT))),
            titlebar: Some(TitlebarOptions {
                appears_transparent: true,
                traffic_light_position: Some(point(px(GAP), px(WINDOW_BUTTONS_TOP))),
                ..TitlebarOptions::default()
            }),
            ..WindowOptions::default()
        },
        |window, cx| {
            window.set_window_title(WINDOW_TITLE);
            cx.new(|cx| RootView::new(text, options, window, cx))
        },
    )
    .expect("failed to open the Helm window")
}

/// The window's root: the title row, the editor and its card, and the keys
/// that go to it.
pub struct RootView {
    /// One per app, as is `session`. The app has one window.
    pub(crate) dispatcher: Dispatcher,
    pub(crate) session: Session,
    pub(crate) clipboard: Clipboard,
    pub(crate) set: BufferSet,
    pub(crate) editor: Editor,
    pub(crate) keys: KeyState,
    pub(crate) view: Entity<EditorView<Snapshot>>,
    pub(crate) theme: Theme,
    pub(crate) files: Files,
    pub(crate) settings: SettingsFile,
    /// The keys typed so far of a Vim command that needs more, as typed.
    pub(crate) typed: String,
    /// Why the last Vim command line did nothing. The next key clears it.
    pub(crate) ex_error: Option<SharedString>,
    /// The selection being made with the mouse.
    pub(crate) drag: Option<Drag>,
    focus: FocusHandle,
    /// The origin of the times the editor gets.
    pub(crate) started: Instant,
    exit_after_first_frame: bool,
    #[cfg(feature = "test-support")]
    pub(crate) frames: usize,
}

impl RootView {
    /// An editor on a buffer holding `text`, with one cursor at its start.
    fn new(text: &str, options: RunOptions, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut set = BufferSet::new();
        let id = set.add(Buffer::from(text));
        let format = FileFormat {
            bom: false,
            line_endings: LineEndings::count(text),
        };
        let editor = Editor::new(id, format);
        let snapshot = set.snapshot(id).expect("just added");
        let version = snapshot.version();
        let selections = editor.selections().clone();
        let dispatcher = input::dispatcher();

        let focus = cx.focus_handle();
        window.focus(&focus);
        cx.observe_window_activation(window, |root, window, cx| {
            if window.is_window_active() {
                root.refresh_clipboard(cx);
                root.read_settings(window, cx);
            } else {
                root.cancel_keys(cx);
                root.cancel_marked(cx);
            }
        })
        .detach();
        cx.observe_window_appearance(window, |root, window, cx| {
            root.set_appearance(window.appearance(), cx);
        })
        .detach();
        let root = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            root.update(cx, |root, cx| root.should_close(window, cx))
                .unwrap_or(true)
        });
        let theme = theme_for(window.appearance());

        let mut root = Self {
            keys: dispatcher.key_state(),
            dispatcher,
            session: Session::new(),
            clipboard: Clipboard::default(),
            set,
            editor,
            view: cx.new(|cx| {
                let mut view = EditorView::new(snapshot, version, selections);
                view.set_theme(theme, cx);
                view
            }),
            theme,
            files: Files::new(version),
            settings: SettingsFile::new(options.settings),
            typed: String::new(),
            ex_error: None,
            drag: None,
            focus,
            started: cx.background_executor().now(),
            exit_after_first_frame: options.exit_after_first_frame,
            #[cfg(feature = "test-support")]
            frames: 0,
        };
        root.read_settings(window, cx);
        if options.path.is_some() {
            root.load(options.path, true, window, cx);
        }
        root
    }

    /// Follows macOS's appearance.
    pub(crate) fn set_appearance(&mut self, appearance: WindowAppearance, cx: &mut Context<Self>) {
        let theme = theme_for(appearance);
        if theme != self.theme {
            self.theme = theme;
            self.view.update(cx, |view, cx| view.set_theme(theme, cx));
            cx.notify();
        }
    }

    fn key_down(&mut self, down: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.files.prompt.is_some() {
            match down.keystroke.key.as_str() {
                // A Return held since before the prompt opened answers nothing.
                "enter" if !down.is_held => self.answer(Answer::Save, window, cx),
                "escape" => self.answer(Answer::Cancel, window, cx),
                _ => {}
            }
            cx.stop_propagation();
            return;
        }
        if self.blocks_keys() {
            cx.stop_propagation();
            return;
        }
        if self.view.read(cx).marked().is_some() {
            // The input method has had the key already, and passed it on.
            if down.keystroke.key == "escape" {
                self.cancel_marked(cx);
                cx.stop_propagation();
            }
            return;
        }
        self.refresh_clipboard(cx);
        let Some(event) = key_event(&down.keystroke, window.capslock().on) else {
            return;
        };
        // A key that only types goes on to macOS, whose input method may
        // compose with it. The text comes back to `replace_text_in_range`.
        // `resolve` changes the state, so this asks with a copy.
        let resolution = self.dispatcher.resolve(&mut self.keys.clone(), &event, &[]);
        if matches!(resolution, Resolution::Run(run) if run.command.as_str() == editor_commands::INSERT)
        {
            return;
        }
        // GPUI gives a key that goes on from here to the text input too. It
        // has text for an unbound Tab, which types nothing in Helm.
        let command_key = event.text.is_none() && down.keystroke.key_char.is_some();
        if self.dispatch(&event, window, cx) || command_key {
            cx.stop_propagation();
        }
    }

    /// Runs what `event` is bound to, or types its text. Returns whether it
    /// did either. If not, the platform may have a use for the key.
    pub(crate) fn dispatch(
        &mut self,
        event: &KeyEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.ready_for(event, cx) {
            return true;
        }
        match self.run_key(event, cx) {
            Ok((Resolution::Unbound, _)) => return false,
            Ok((resolution, requests)) => {
                self.carry_out(requests, window, cx);
                if let Resolution::Run(invocation) = resolution {
                    let id = invocation.command.as_str();
                    if let Some(command) = input::page_command(id) {
                        self.page(command, cx);
                    } else if id == input::EMOJI_PICKER {
                        window.show_character_palette();
                    } else if id == input::PASTE || id == input::PASTE_LINES {
                        self.paste(id == input::PASTE_LINES, window, cx);
                    }
                }
            }
            Err(error) => {
                if cfg!(debug_assertions) {
                    eprintln!("helm: {error}");
                }
            }
        }
        // The first edit takes the place of the error.
        if self.files.open_error.is_some() && self.modified() {
            self.files.open_error = None;
            cx.notify();
        }
        self.show_changes(cx);
        true
    }

    /// Moves every cursor by one viewport of lines, and the view with them.
    fn page(&mut self, command: &PageCommand, cx: &mut Context<Self>) {
        let lines = self.view.read(cx).page();
        if self.is_visual() {
            // Vim's own motion, which keeps the character at the anchor
            // selected when the head goes past it.
            let motion = if command.motion == Motion::Up {
                "k"
            } else {
                "j"
            };
            for key in format!("{lines}{motion}").chars() {
                let key = Keystroke::new(Key::Char(key), Modifiers::NONE);
                self.run_key(&KeyEvent::new(key), cx)
                    .expect("a motion can't fail");
            }
        } else {
            for _ in 0..lines {
                let moved = if command.select {
                    self.editor.extend_selections(&self.set, command.motion)
                } else {
                    self.editor.move_cursors(&self.set, command.motion)
                };
                moved.expect("the editor's buffer is in the set");
            }
        }
        let down = lines as f32 * LINE_HEIGHT;
        let delta = if command.motion == Motion::Up {
            -down
        } else {
            down
        };
        self.view.update(cx, |view, cx| view.scroll_by(delta, cx));
    }

    /// If the text or the selections differ from what the view has, redraws
    /// and scrolls the primary cursor into view.
    pub(crate) fn show_changes(&self, cx: &mut Context<Self>) {
        if self.show_selections(cx) {
            self.view.update(cx, |view, cx| view.show_cursor(cx));
        }
    }

    /// If the text or the selections differ from what the view has, redraws.
    /// Returns whether they did.
    pub(crate) fn show_selections(&self, cx: &mut Context<Self>) -> bool {
        let snapshot = self
            .set
            .snapshot(self.editor.buffer())
            .expect("the editor's buffer is in the set");
        let version = snapshot.version();
        let selections = self.editor.selections();
        if self.view.read(cx).shows(version, selections) {
            return false;
        }
        let selections = selections.clone();
        self.view.update(cx, |view, cx| {
            view.set_buffer(snapshot, version, selections, cx);
        });
        true
    }
}

fn theme_for(appearance: WindowAppearance) -> Theme {
    match appearance {
        WindowAppearance::Light | WindowAppearance::VibrantLight => Theme::LIGHT,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => Theme::DARK,
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "test-support")]
        {
            self.frames += 1;
        }
        if std::mem::take(&mut self.exit_after_first_frame) {
            // GPUI builds the scene in open_window. The first frame request
            // presents it after running callbacks, so quit on the following one.
            window.on_next_frame(|window, _| window.on_next_frame(|_, cx| cx.quit()));
        }
        let view = self.view.clone();
        let status = self.status_row();
        let (root, focus) = (cx.entity(), self.focus.clone());
        let content = match self.files.open_error.clone() {
            Some(error) => div()
                .debug_selector(|| "launch-error".into())
                .ml(px(TEXT_LEFT))
                .font_family(UI_FONT)
                .text_size(px(UI_TEXT_SIZE))
                .text_color(rgb(self.theme.removed))
                .child(error)
                .into_any_element(),
            None => self.view.clone().into_any_element(),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(self.theme.ground))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            // It draws nothing. GPUI takes the input handler while painting.
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        // A drag goes on outside the card, and the window.
                        let moved = root.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if phase.bubble() {
                                moved.update(cx, |root, cx| root.mouse_move(event, window, cx));
                            }
                        });
                        let up = root.clone();
                        window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                            // GPUI gives a left button released with Ctrl held
                            // as the right one.
                            if phase.bubble() {
                                up.update(cx, |root, _| root.drag = None);
                            }
                        });
                        window.handle_input(&focus, ElementInputHandler::new(bounds, root), cx);
                    },
                )
                .absolute(),
            )
            .child(
                div()
                    .debug_selector(|| "title-row".into())
                    .flex_none()
                    .h(px(TITLE_ROW_HEIGHT))
                    .flex()
                    .items_center()
                    .pl(px(TITLE_LEFT))
                    .font_family(UI_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(UI_TEXT_SIZE))
                    .text_color(rgb(self.theme.ink))
                    .child(self.title()),
            )
            .child(
                div()
                    .debug_selector(|| "editor-card".into())
                    .flex_1()
                    .min_h_0()
                    .mx(px(GAP))
                    .when(status.is_none(), |card| card.mb(px(GAP)))
                    .py(px(TEXT_GAP))
                    .border_1()
                    .border_color(rgb(self.theme.line))
                    .rounded(px(CARD_RADIUS))
                    .bg(rgb(self.theme.surface))
                    // The card takes the wheel, so its margins scroll too.
                    .on_scroll_wheel(move |event, _, cx| {
                        view.update(cx, |view, cx| view.scroll_wheel(event, cx));
                    })
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
                    .child(content),
            )
            .when_some(status, ParentElement::child)
            .when_some(self.question(), |root, question| {
                root.child(save_prompt(question, self.theme, cx))
            })
    }
}
