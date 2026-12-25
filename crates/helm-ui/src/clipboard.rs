//! Cut, copy and paste with macOS's clipboard (T-209).

use gpui::{ClipboardItem, Context, Window};
use helm_editor::{CommandContext, CommandError, KeyEvent, Request, Selection, Selections};
use helm_text::TextBuffer;
use objc2_app_kit::NSPasteboard;

use crate::app::RootView;
use crate::ime::commit_key;

const IN_TEXT: &str = "the selections are in the buffer's text";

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

    /// Types what is on the clipboard at every cursor, as one undo step, or its
    /// first line into Vim's command line.
    pub(crate) fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = clipboard_text(cx).filter(|text| !text.is_empty()) else {
            return;
        };
        if self.keys.line().is_some() {
            let line = text.lines().next().unwrap_or_default();
            self.dispatch(&KeyEvent::with_text(commit_key(), line), window, cx);
            return;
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

/// `ui.cut`: copies, and deletes what it copied as one undo step.
pub(crate) fn cut(cx: CommandContext<'_>) -> Result<(), CommandError> {
    let text = copied(&cx);
    let selections = cx.editor.selections();
    if selections.as_slice().iter().all(Selection::is_empty) {
        let buffer = cx.set.get(cx.editor.buffer()).expect(IN_TEXT);
        let lines = selections.as_slice().iter().map(|cursor| {
            let line = buffer.byte_to_line(cursor.head).expect(IN_TEXT);
            let start = buffer.line_to_byte(line).expect(IN_TEXT);
            let len = buffer.line(line).expect(IN_TEXT).len();
            Selection::new(start, start + len)
        });
        let lines = Selections::new(lines.collect(), selections.primary_index())
            .expect("as many as there were");
        cx.editor.set_selections(lines);
    }
    cx.editor.end_undo_group();
    // Not `delete_backward`, which also deletes a character at each cursor
    // that is there beside the selections.
    cx.editor.insert(cx.set, "")?;
    cx.editor.end_undo_group();
    cx.requests.push(Request::SetClipboard { text });
    Ok(())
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
