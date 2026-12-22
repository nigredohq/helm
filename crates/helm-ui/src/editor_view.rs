//! The editor view: draws the visible lines of one buffer, with its cursors
//! and selections (T-204).

use std::marker::PhantomData;

use gpui::{Context, IntoElement, Render, Window};
use helm_editor::Selections;
use helm_text::{TextBuffer, Version};

use crate::layout::ScrollPosition;

/// Draws one buffer. It reads and doesn't take input.
///
/// It keeps the shaped lines it drew last. A frame shapes only the visible
/// lines that weren't drawn last time or whose text has changed since.
pub struct EditorView<B> {
    buffer: PhantomData<B>,
}

impl<B: TextBuffer + 'static> EditorView<B> {
    /// A view of `buffer`, scrolled to the top. `version` is the version of
    /// the text `buffer` holds.
    pub fn new(buffer: B, version: Version, selections: Selections) -> Self {
        let _ = (buffer, version, selections);
        todo!("T-204")
    }

    /// Shows the buffer's text after an edit, and the selections with it.
    pub fn set_buffer(
        &mut self,
        buffer: B,
        version: Version,
        selections: Selections,
        cx: &mut Context<Self>,
    ) {
        let _ = (buffer, version, selections, cx, &self.buffer);
        todo!("T-204")
    }

    /// Scrolls to `scroll`.
    pub fn set_scroll(&mut self, scroll: ScrollPosition, cx: &mut Context<Self>) {
        let _ = (scroll, cx);
        todo!("T-204")
    }

    /// The lines shaped since the last call, in the order they were shaped.
    #[cfg(feature = "test-support")]
    pub fn take_shaped_lines(&mut self) -> Vec<usize> {
        todo!("T-204")
    }
}

impl<B: TextBuffer + 'static> Render for EditorView<B> {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        todo!("T-204");
        #[expect(unreachable_code, reason = "names the return type until T-204")]
        gpui::Empty
    }
}
