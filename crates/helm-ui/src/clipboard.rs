//! Cut, copy and paste with macOS's clipboard (T-209).

use gpui::{ClipboardItem, Context, Window};
use helm_editor::{
    CommandContext, CommandError, KeyEvent, Request, Selection, Selections, UndoGrouping, vim,
};
use helm_text::{Buffer, TextBuffer};
use objc2_app_kit::NSPasteboard;

use crate::app::RootView;
use crate::ime::commit_key;
use crate::layout::without_line_break;

const IN_TEXT: &str = "the selections are in the buffer's text";
const SAME_NUMBER: &str = "as many as there were";

/// What the window knows of macOS's clipboard.
#[derive(Default)]
pub(crate) struct Clipboard {
    /// The clipboard's change count when the session was last told what is
    /// on it, or `None` before the first time.
    seen: Option<isize>,
    /// The change count of the test platform's clipboard, which has none.
    #[cfg(feature = "test-support")]
    pub(crate) test_count: Option<isize>,
}

impl Clipboard {
    /// A number that is another one after every copy in any app. Asking for
    /// it doesn't read the clipboard.
    fn change_count(&self) -> isize {
        #[cfg(feature = "test-support")]
        if let Some(count) = self.test_count {
            return count;
        }
        NSPasteboard::generalPasteboard().changeCount()
    }
}

impl RootView {
    /// Tells the session what is on the clipboard, if that has changed.
    pub(crate) fn refresh_clipboard(&mut self, cx: &mut Context<Self>) {
        let count = Some(self.clipboard.change_count());
        if count != self.clipboard.seen {
            self.clipboard.seen = count;
            self.session.set_clipboard(clipboard_text(cx));
        }
    }

    /// Carries out [`Request::SetClipboard`].
    pub(crate) fn set_clipboard(&mut self, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        self.clipboard.seen = Some(self.clipboard.change_count());
        self.session.set_clipboard(Some(text));
    }

    /// Types what is on the clipboard at every cursor, or its first line into
    /// Vim's command line. It is one undo step, or part of Vim's insert.
    /// With `lines`, it goes in the place of every line with a selection.
    pub(crate) fn paste(&mut self, lines: bool, window: &mut Window, cx: &mut Context<Self>) {
        let text = clipboard_text(cx).unwrap_or_default();
        if self.keys.line().is_some() {
            let line = text.lines().next().unwrap_or_default();
            self.dispatch(&KeyEvent::with_text(commit_key(), line), window, cx);
            return;
        }
        if self.keys.mode().as_str() == vim::INSERT {
            self.dispatch(&KeyEvent::with_text(commit_key(), text), window, cx);
            return;
        }
        if text.is_empty() {
            if self.vim() {
                // Visual mode has ended, so its selection has to go too.
                let old = self.editor.selections();
                let starts = old.as_slice().iter().map(Selection::start);
                let cursors = starts.map(Selection::cursor).collect();
                let cursors = Selections::new(cursors, old.primary_index());
                self.editor.set_selections(cursors.expect(SAME_NUMBER));
            }
            return;
        }
        if lines {
            let line_breaks = text.ends_with(['\r', '\n']);
            let lines = whole_lines(self.buffer(), self.editor.selections(), line_breaks);
            self.editor.set_selections(lines);
        }
        self.editor.end_undo_group();
        self.editor
            .insert(&mut self.set, &text)
            .expect("the editor's buffer is in the set");
        self.editor.end_undo_group();
    }
}

fn clipboard_text(cx: &Context<RootView>) -> Option<String> {
    cx.read_from_clipboard()?.text()
}

/// `ui.copy`: the selected text, or with only cursors, their whole lines.
pub(crate) fn copy(cx: CommandContext<'_>) -> Result<(), CommandError> {
    let text = copied(&cx);
    cx.requests.push(Request::SetClipboard { text });
    Ok(())
}

/// `ui.copy_lines`: every line with a selection, for Vim's visual-line mode.
pub(crate) fn copy_lines(cx: CommandContext<'_>) -> Result<(), CommandError> {
    let buffer = cx.set.get(cx.editor.buffer()).expect(IN_TEXT);
    let lines = whole_lines(buffer, cx.editor.selections(), true);
    let text = lines_text(&cx, &lines);
    cx.requests.push(Request::SetClipboard { text });
    Ok(())
}

/// `ui.cut`: copies, and deletes what it copied as one undo step.
pub(crate) fn cut(cx: CommandContext<'_>) -> Result<(), CommandError> {
    let text = copied(&cx);
    let selections = cx.editor.selections();
    if selections.as_slice().iter().all(Selection::is_empty) {
        let buffer = cx.set.get(cx.editor.buffer()).expect(IN_TEXT);
        let lines = whole_lines(buffer, selections, true);
        cx.editor.set_selections(lines);
    }
    delete(cx, text)
}

/// `ui.cut_lines`: as `ui.copy_lines` copies.
pub(crate) fn cut_lines(cx: CommandContext<'_>) -> Result<(), CommandError> {
    let buffer = cx.set.get(cx.editor.buffer()).expect(IN_TEXT);
    let lines = whole_lines(buffer, cx.editor.selections(), true);
    let text = lines_text(&cx, &lines);
    cx.editor.set_selections(lines);
    delete(cx, text)
}

/// Deletes the selections, and puts `text` on the clipboard.
fn delete(cx: CommandContext<'_>, text: String) -> Result<(), CommandError> {
    // Vim's insert is one undo step, and this is part of it.
    let inserting =
        cx.editor.undo_grouping() == UndoGrouping::Explicit && cx.editor.in_undo_group();
    if !inserting {
        cx.editor.end_undo_group();
    }
    // Not `delete_backward`, which also deletes a character at each cursor
    // that is there beside the selections.
    cx.editor.insert(cx.set, "")?;
    if !inserting {
        cx.editor.end_undo_group();
    }
    cx.requests.push(Request::SetClipboard { text });
    Ok(())
}

/// `selections` made as wide as the lines they cover, with the last one's line
/// break if `line_breaks`. A cursor covers the line it is on.
fn whole_lines(buffer: &Buffer, selections: &Selections, line_breaks: bool) -> Selections {
    let lines = selections.as_slice().iter().map(|selection| {
        let first = buffer.byte_to_line(selection.start()).expect(IN_TEXT);
        let mut last = buffer.byte_to_line(selection.end()).expect(IN_TEXT);
        if last > first && buffer.line_to_byte(last).expect(IN_TEXT) == selection.end() {
            // It ends with the line break before that line.
            last -= 1;
        }
        let text = buffer.line(last).expect(IN_TEXT);
        let len = if line_breaks {
            text.len()
        } else {
            without_line_break(&text).len()
        };
        let start = buffer.line_to_byte(first).expect(IN_TEXT);
        let end = buffer.line_to_byte(last).expect(IN_TEXT) + len;
        Selection::new(start, end)
    });
    Selections::new(lines.collect(), selections.primary_index()).expect(SAME_NUMBER)
}

/// The text of `lines`, which cover whole lines, each with a line break.
fn lines_text(cx: &CommandContext<'_>, lines: &Selections) -> String {
    let buffer = cx.set.get(cx.editor.buffer()).expect(IN_TEXT);
    let mut text = String::new();
    for lines in lines.as_slice() {
        text += &buffer.slice(lines.range()).expect(IN_TEXT);
        if !text.ends_with(['\r', '\n']) {
            text += cx.editor.format().newline().as_str();
        }
    }
    text
}

/// What copying puts on the clipboard.
fn copied(cx: &CommandContext<'_>) -> String {
    let buffer = cx.set.get(cx.editor.buffer()).expect(IN_TEXT);
    let newline = cx.editor.format().newline().as_str();
    let selections = cx.editor.selections().as_slice();
    if selections.iter().any(|selection| !selection.is_empty()) {
        let selected = selections.iter().filter(|selection| !selection.is_empty());
        let texts: Vec<String> = selected
            .map(|selection| buffer.slice(selection.range()).expect(IN_TEXT))
            .collect();
        return texts.join(newline);
    }
    let mut lines: Vec<usize> = selections
        .iter()
        .map(|cursor| buffer.byte_to_line(cursor.head).expect(IN_TEXT))
        .collect();
    lines.dedup();
    let mut text = String::new();
    for line in lines {
        let line = buffer.line(line).expect(IN_TEXT);
        text += &line;
        if !line.ends_with(['\r', '\n']) {
            // The last line has no line break, and pastes as a line too.
            text += newline;
        }
    }
    text
}
