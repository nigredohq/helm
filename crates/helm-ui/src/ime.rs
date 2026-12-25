//! Text from macOS's input methods, dead keys and emoji picker (T-208).
//!
//! macOS sees one text: the buffer's, with the marked text in the place of
//! the primary selection. Every range it gives or gets counts UTF-16 units of
//! that text. The marked text is in the editor view until macOS commits it.

use std::ops::Range;

use gpui::{App, Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window};
use helm_editor::{Key, KeyEvent, Keystroke, Modifiers, Selection, Selections};
use helm_text::{Buffer, TextBuffer};

use crate::app::RootView;
use crate::editor_view::Marked;
use crate::layout::without_line_break;

/// The key committed text comes with. No keyboard has it, so no keymap binds
/// it, and the dispatcher types the text if the mode types.
const COMMIT_KEY: Key = Key::Char(char::REPLACEMENT_CHARACTER);

const IN_TEXT: &str = "the selections are in the buffer's text";

impl RootView {
    /// Drops the text being composed, if any. The buffer never had it, and
    /// the selections go back to what they were.
    pub(crate) fn cancel_marked(&mut self, cx: &mut Context<Self>) {
        if let Some(marked) = self.view.update(cx, |view, cx| view.set_marked(None, cx)) {
            self.editor.set_selections(marked.selections);
            self.show_changes(cx);
        }
    }

    pub(crate) fn buffer(&self) -> &Buffer {
        self.set
            .get(self.editor.buffer())
            .expect("the editor's buffer is in the set")
    }

    /// The text macOS sees. Cloning a buffer copies no text.
    fn composed(&self, cx: &App) -> Buffer {
        let mut buffer = self.buffer().clone();
        if let Some(marked) = self.view.read(cx).marked() {
            let primary = self.editor.selections().primary();
            buffer
                .delete(primary.start()..primary.end())
                .expect(IN_TEXT);
            buffer.insert(primary.start(), &marked.text).expect(IN_TEXT);
        }
        buffer
    }

    /// The bytes of [`composed`](Self::composed) that `new` text replaces
    /// when macOS gives no range: the marked text, or the primary selection.
    fn replaced(&self, cx: &App) -> Range<usize> {
        let primary = self.editor.selections().primary();
        let end = match self.view.read(cx).marked() {
            Some(marked) => primary.start() + marked.text.len(),
            None => primary.end(),
        };
        primary.start()..end
    }

    /// Whether text can go in now. If not, a key-down does nothing either.
    pub(crate) fn takes_text(&self) -> bool {
        self.files.prompt.is_none() && !self.files.blocks_keys()
    }

    /// Puts `new` in the place of `range` of the marked text. Returns all of
    /// the text that gives, and the byte in it where `new` starts, or `None`
    /// if there is no text.
    ///
    /// What `range` covers outside the marked text, or outside the primary
    /// selection when nothing is marked, every selection takes in, so the
    /// text replaces the same number of units at each.
    fn compose(
        &mut self,
        range: Option<Range<usize>>,
        new: &str,
        cx: &App,
    ) -> Option<(String, usize)> {
        let composed = self.composed(cx);
        let old = self.replaced(cx);
        let range = range.map_or(old.clone(), |range| to_bytes(&composed, range));
        let marked = self.view.read(cx).marked().is_some();
        let (mut before, mut after) = (String::new(), String::new());
        if marked {
            let slice = |range| composed.slice(range).expect("inside the marked text");
            before = slice(old.start..range.start.clamp(old.start, old.end));
            after = slice(range.end.clamp(old.start, old.end)..old.end);
        }
        let text = format!("{before}{new}{after}");
        if text.is_empty() {
            return None;
        }

        let units = |from, to| {
            let at = |byte| composed.byte_to_utf16(byte).expect(IN_TEXT) as isize;
            at(to) - at(from)
        };
        let (mut start, mut end) = (units(old.start, range.start), units(old.end, range.end));
        if marked {
            (start, end) = (start.min(0), end.max(0));
            if range.end < old.start || range.start > old.end {
                // It would take in what is between it and the marked text.
                (start, end) = (0, 0);
            }
        }
        if (start, end) != (0, 0) {
            self.grow_selections(start, end);
        }
        Some((text, before.len()))
    }

    /// Moves the start and the end of every selection by that many UTF-16
    /// units. macOS asked for the primary one's. The others stay on their
    /// lines, so none takes in a line break.
    fn grow_selections(&mut self, start: isize, end: isize) {
        let buffer = self.buffer();
        let old = self.editor.selections();
        // `byte` moved into the text of the line that `from` is on.
        let on_line = |byte: usize, from| {
            let line = buffer.byte_to_line(from).expect(IN_TEXT);
            let start = buffer.line_to_byte(line).expect(IN_TEXT);
            let text = buffer.line(line).expect(IN_TEXT);
            byte.clamp(start, start + without_line_break(&text).len())
        };
        let grown = old.as_slice().iter().enumerate().map(|(i, selection)| {
            let at = |byte: usize, by| {
                let utf16 = buffer.byte_to_utf16(byte).expect(IN_TEXT);
                utf16.saturating_add_signed(by)
            };
            let from = at(selection.start(), start);
            let to = at(selection.end(), end).max(from);
            let bytes = to_bytes(buffer, from..to);
            if i == old.primary_index() {
                return Selection::new(bytes.start, bytes.end);
            }
            let start = on_line(bytes.start, selection.start());
            Selection::new(start, on_line(bytes.end, selection.end()).max(start))
        });
        let grown =
            Selections::new(grown.collect(), old.primary_index()).expect("as many as there were");
        self.editor.set_selections(grown);
    }
}

impl EntityInputHandler for RootView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let text = self.composed(cx);
        let bytes = to_bytes(&text, range);
        *adjusted = Some(to_utf16(&text, bytes.clone()));
        text.slice(bytes).ok()
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let mut bytes = self.replaced(cx);
        let mut reversed = self.editor.selections().primary().is_reversed();
        if let Some(marked) = self.view.read(cx).marked() {
            bytes = bytes.start + marked.selected.start..bytes.start + marked.selected.end;
            reversed = false;
        }
        let range = to_utf16(&self.composed(cx), bytes);
        Some(UTF16Selection { range, reversed })
    }

    fn marked_text_range(&self, _: &mut Window, cx: &mut Context<Self>) -> Option<Range<usize>> {
        self.view.read(cx).marked()?;
        Some(to_utf16(&self.composed(cx), self.replaced(cx)))
    }

    /// Commits the marked text as it is.
    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(marked) = self.view.read(cx).marked() {
            let text = marked.text.clone();
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    /// Commits `text`.
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.takes_text() {
            return;
        }
        let Some((text, _)) = self.compose(range, text, cx) else {
            return self.cancel_marked(cx);
        };
        self.view.update(cx, |view, cx| view.set_marked(None, cx));
        let key = Keystroke::new(COMMIT_KEY, Modifiers::NONE);
        self.dispatch(&KeyEvent::with_text(key, text), window, cx);
    }

    /// Marks `text`. `selected` counts from its start.
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.takes_text() {
            return;
        }
        let selections = match self.view.read(cx).marked() {
            Some(marked) => marked.selections.clone(),
            None => self.editor.selections().clone(),
        };
        let Some((all, start)) = self.compose(range, text, cx) else {
            return self.cancel_marked(cx);
        };
        let units = Buffer::from(all.as_str());
        let selected = match selected {
            Some(selected) => {
                let before = to_utf16(&units, 0..start).end;
                to_bytes(&units, before + selected.start..before + selected.end)
            }
            None => start + text.len()..start + text.len(),
        };
        let marked = Marked {
            text: all,
            selected,
            selections,
        };
        // It takes the place of the editor, and the text has to show.
        if self.files.open_error.take().is_some() {
            cx.notify();
        }
        // The selections may have grown.
        self.show_changes(cx);
        self.view.update(cx, |view, cx| {
            view.set_marked(Some(marked), cx);
            view.show_cursor(cx);
        });
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let text = self.composed(cx);
        let bytes = to_bytes(&text, range);
        self.view.read(cx).bounds_for(&text, bytes, window).ok()
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let view = self.view.read(cx);
        if view.marked().is_some() {
            // The view finds bytes of the buffer, which hasn't got that text.
            return None;
        }
        self.buffer().byte_to_utf16(view.hit(point, window)).ok()
    }
}

/// The bytes of `text` in the UTF-16 range `range`, as far as the text goes.
/// Half of a surrogate pair takes in the whole character.
fn to_bytes(text: &Buffer, range: Range<usize>) -> Range<usize> {
    let at = |utf16: usize, inside: fn(usize) -> usize| {
        let utf16 = utf16.min(text.len_utf16());
        text.utf16_to_byte(utf16)
            .or_else(|_| text.utf16_to_byte(inside(utf16)))
            .expect("only the middle of a pair has no byte")
    };
    let start = at(range.start, |utf16| utf16 - 1);
    if range.is_empty() {
        return start..start;
    }
    start..at(range.end, |utf16| utf16 + 1)
}

/// The UTF-16 range of the bytes `range` of `text`, which start and end at
/// characters.
fn to_utf16(text: &Buffer, range: Range<usize>) -> Range<usize> {
    let at = |byte| text.byte_to_utf16(byte).expect(IN_TEXT);
    at(range.start)..at(range.end)
}
