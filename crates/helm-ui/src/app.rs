//! The macOS app: GPUI's `Application`, the window and its empty root view.
//! Everything here names GPUI types and stays private to helm-ui.

use crate::RunOptions;

/// Starts GPUI's `Application`, opens the window and, with
/// `exit_after_first_frame`, quits after the first frame. See the crate docs.
pub(crate) fn run(options: RunOptions) {
    let _ = options;
    todo!("T-201: start the GPUI app and open the window")
}

/// Opens the app's one window in `cx`. Both [`run`] and the tests call it.
#[cfg_attr(not(feature = "test-support"), allow(dead_code))]
pub(crate) fn open_window(cx: &mut gpui::App, options: RunOptions) -> gpui::WindowHandle<RootView> {
    let _ = (cx, options);
    todo!("T-201: open the window with its title, size and background")
}

/// The window's root view. It draws only the system background.
pub struct RootView {
    /// How many times GPUI has drawn this view. The tests read it.
    #[cfg_attr(not(feature = "test-support"), allow(dead_code))]
    pub(crate) frames: usize,
}

impl gpui::Render for RootView {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let _ = (window, cx);
        todo!("T-201: count the frame and draw the system background");
        #[allow(unreachable_code)]
        gpui::Empty
    }
}
