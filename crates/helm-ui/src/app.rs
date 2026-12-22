//! The macOS app and its window.

use gpui::{
    App, AppContext, Application, Bounds, Context, Entity, IntoElement, Render, Window,
    WindowBounds, WindowHandle, WindowOptions, px, size,
};
use helm_editor::{Selection, Selections};
use helm_text::{Buffer, BufferSet, Snapshot};

use crate::editor_view::EditorView;
use crate::{DEFAULT_WINDOW_SIZE, RunOptions, WINDOW_TITLE};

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
            ..WindowOptions::default()
        },
        |window, cx| {
            window.set_window_title(WINDOW_TITLE);
            let editor = cx.new(|_| editor_view(text));
            cx.new(|_| RootView {
                editor,
                exit_after_first_frame: options.exit_after_first_frame,
                #[cfg(feature = "test-support")]
                frames: 0,
            })
        },
    )
    .expect("failed to open the Helm window")
}

/// A view of a buffer holding `text`, with one cursor at its start.
fn editor_view(text: &str) -> EditorView<Snapshot> {
    let mut set = BufferSet::new();
    let id = set.add(Buffer::from(text));
    let snapshot = set.snapshot(id).expect("just added");
    let version = snapshot.version();
    EditorView::new(snapshot, version, Selections::single(Selection::cursor(0)))
}

/// The window's root: the editor view, filling it.
pub struct RootView {
    editor: Entity<EditorView<Snapshot>>,
    exit_after_first_frame: bool,
    #[cfg(feature = "test-support")]
    pub(crate) frames: usize,
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "test-support")]
        {
            self.frames += 1;
        }
        if std::mem::take(&mut self.exit_after_first_frame) {
            // GPUI builds the scene in open_window. The first frame request
            // presents it after running callbacks, so quit on the following one.
            window.on_next_frame(|window, _| window.on_next_frame(|_, cx| cx.quit()));
        }
        self.editor.clone()
    }
}
