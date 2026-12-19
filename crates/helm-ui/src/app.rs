//! The macOS app and its empty window.

use gpui::{
    App, AppContext, Application, Bounds, Context, Empty, IntoElement, Render, Window,
    WindowBounds, WindowHandle, WindowOptions, px, size,
};

use crate::{DEFAULT_WINDOW_SIZE, RunOptions, WINDOW_TITLE};

pub(crate) fn run(options: RunOptions) {
    Application::new().run(move |cx| {
        open_window(cx, options);
        cx.on_window_closed(|cx| cx.quit()).detach();
        cx.activate(true);
    });
}

/// Opens the same window in the native app and the GPUI test platform.
pub(crate) fn open_window(cx: &mut App, options: RunOptions) -> WindowHandle<RootView> {
    let (width, height) = DEFAULT_WINDOW_SIZE;
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..WindowOptions::default()
        },
        |window, cx| {
            window.set_window_title(WINDOW_TITLE);
            cx.new(|_| RootView {
                exit_after_first_frame: options.exit_after_first_frame,
                #[cfg(feature = "test-support")]
                frames: 0,
            })
        },
    )
    .expect("failed to open the Helm window")
}

/// The empty root leaves the platform window background visible.
pub struct RootView {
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
        Empty
    }
}
