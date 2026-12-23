//! The macOS app and its window.

use std::time::Instant;

use gpui::{
    App, AppContext, Application, Bounds, Context, Entity, FocusHandle, FontWeight,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, Styled, TitlebarOptions,
    Window, WindowAppearance, WindowBounds, WindowHandle, WindowOptions, div, point, px, rgb, size,
};
use helm_editor::{Dispatcher, Editor, KeyState, Motion, Request, Resolution, Session};
use helm_text::{Buffer, BufferSet, FileFormat, LineEndings, Snapshot};

use crate::editor_view::EditorView;
use crate::input::{self, PageCommand, key_event};
use crate::layout::LINE_HEIGHT;
use crate::theme::Theme;
use crate::{DEFAULT_WINDOW_SIZE, RunOptions, WINDOW_TITLE};

// The window's layout, in points.
const TITLE_ROW_HEIGHT: f32 = 36.0;
/// Between the window's edges and what is in it.
const GAP: f32 = 12.0;
/// Centers macOS's 14 point buttons in the title row.
const WINDOW_BUTTONS_TOP: f32 = 11.0;
const TITLE_LEFT: f32 = 88.0;
const TITLE_SIZE: f32 = 12.0;
/// GPUI's name for the macOS system font.
const TITLE_FONT: &str = ".SystemUIFont";
const CARD_RADIUS: f32 = 8.0;
/// What `border_1` draws.
const CARD_BORDER: f32 = 1.0;
/// Inside the card's border, above and below the text.
const TEXT_GAP: f32 = 10.0;
/// Inside the card's border, left of the text.
const TEXT_LEFT: f32 = 16.0;
/// Room for the title row, the card's frame and one line of text.
const MIN_WINDOW_HEIGHT: f32 =
    TITLE_ROW_HEIGHT + GAP + 2.0 * (CARD_BORDER + TEXT_GAP) + LINE_HEIGHT;

pub(crate) fn run(options: RunOptions) {
    Application::new().run(move |cx| {
        open_window(cx, "", options);
        cx.on_window_closed(|cx| cx.quit()).detach();
        cx.activate(true);
    });
}

/// Opens the same window in the native app and the GPUI test platform, on a
/// buffer holding `text`. The app's is empty until T-207 loads files.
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
    session: Session,
    pub(crate) set: BufferSet,
    pub(crate) editor: Editor,
    pub(crate) keys: KeyState,
    pub(crate) view: Entity<EditorView<Snapshot>>,
    pub(crate) theme: Theme,
    focus: FocusHandle,
    /// The origin of the times the editor gets.
    started: Instant,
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
        cx.observe_window_activation(window, |root, window, _| {
            if !window.is_window_active() {
                root.keys.cancel();
            }
        })
        .detach();
        cx.observe_window_appearance(window, |root, window, cx| {
            root.set_appearance(window.appearance(), cx);
        })
        .detach();
        let theme = theme_for(window.appearance());

        Self {
            keys: dispatcher.key_state(),
            dispatcher,
            session: Session::new(),
            set,
            editor,
            view: cx.new(|cx| {
                let mut view = EditorView::new(snapshot, version, selections);
                view.set_theme(theme, cx);
                view
            }),
            theme,
            focus,
            started: cx.background_executor().now(),
            exit_after_first_frame: options.exit_after_first_frame,
            #[cfg(feature = "test-support")]
            frames: 0,
        }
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

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(event) = key_event(&event.keystroke, window.capslock().on) else {
            return;
        };
        // GPUI's event has no time of its own. The executor's clock is the
        // system's, and tests can move it.
        let now = cx.background_executor().now();
        self.editor.set_time(now.duration_since(self.started));
        let dispatched = self.dispatcher.dispatch_in(
            &mut self.keys,
            &event,
            &[],
            &mut self.editor,
            &mut self.set,
            &mut self.session,
        );
        match dispatched {
            // The platform may have a use for it.
            Ok((Resolution::Unbound, _)) => return,
            Ok((resolution, requests)) => {
                requests.into_iter().for_each(carry_out);
                if let Resolution::Run(invocation) = resolution
                    && let Some(command) = input::page_command(invocation.command.as_str())
                {
                    self.page(command, cx);
                }
            }
            Err(error) => {
                if cfg!(debug_assertions) {
                    eprintln!("helm: {error}");
                }
            }
        }
        // GPUI gives a key that goes on from here to the text input too.
        cx.stop_propagation();
        self.show_changes(cx);
    }

    /// Moves every cursor by one viewport of lines, and the view with them.
    fn page(&mut self, command: &PageCommand, cx: &mut Context<Self>) {
        let lines = self.view.read(cx).page();
        for _ in 0..lines {
            let moved = if command.select {
                self.editor.extend_selections(&self.set, command.motion)
            } else {
                self.editor.move_cursors(&self.set, command.motion)
            };
            moved.expect("the editor's buffer is in the set");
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
    fn show_changes(&self, cx: &mut Context<Self>) {
        let snapshot = self
            .set
            .snapshot(self.editor.buffer())
            .expect("the editor's buffer is in the set");
        let version = snapshot.version();
        let selections = self.editor.selections();
        if !self.view.read(cx).shows(version, selections) {
            let selections = selections.clone();
            self.view.update(cx, |view, cx| {
                view.set_buffer(snapshot, version, selections, cx);
                view.show_cursor(cx);
            });
        }
    }
}

fn theme_for(appearance: WindowAppearance) -> Theme {
    match appearance {
        WindowAppearance::Light | WindowAppearance::VibrantLight => Theme::LIGHT,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => Theme::DARK,
    }
}

/// Does what a command asked of the window. Nothing yet: T-207 does the file
/// requests and T-209 the clipboard.
fn carry_out(request: Request) {
    match request {
        Request::Save { .. }
        | Request::Close { .. }
        | Request::Open { .. }
        | Request::SetClipboard { .. } => {}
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
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(self.theme.ground))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .child(
                div()
                    .debug_selector(|| "title-row".into())
                    .flex_none()
                    .h(px(TITLE_ROW_HEIGHT))
                    .flex()
                    .items_center()
                    .pl(px(TITLE_LEFT))
                    .font_family(TITLE_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(TITLE_SIZE))
                    .text_color(rgb(self.theme.ink))
                    .child(WINDOW_TITLE),
            )
            .child(
                div()
                    .debug_selector(|| "editor-card".into())
                    .flex_1()
                    .min_h_0()
                    .mx(px(GAP))
                    .mb(px(GAP))
                    .py(px(TEXT_GAP))
                    .pl(px(TEXT_LEFT))
                    .border_1()
                    .border_color(rgb(self.theme.line))
                    .rounded(px(CARD_RADIUS))
                    .bg(rgb(self.theme.surface))
                    // The card takes the wheel, so its margins scroll too.
                    .on_scroll_wheel(move |event, _, cx| {
                        view.update(cx, |view, cx| view.scroll_wheel(event, cx));
                    })
                    .child(self.view.clone()),
            )
    }
}
