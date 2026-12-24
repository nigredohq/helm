#![cfg(target_os = "macos")]
//! T-208 acceptance tests: composed text, dead keys and the emoji picker,
//! under GPUI's test support. They call the input handler as macOS does.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::ops::Range;

use gpui::{
    Bounds, Entity, EntityInputHandler, KeyDownEvent, Keystroke, Pixels, TestAppContext,
    VisualTestContext, px,
};
use helm_editor::{Request, Selection};
use helm_text::{Buffer, TextBuffer};
use helm_ui::layout::LINE_HEIGHT;
use helm_ui::test_support::{
    RootView, marked, open_window_on, question, request, selections, text, title,
};

struct Fixture<'a> {
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

/// The window on `content`, with one cursor at its start.
fn open<'a>(cx: &'a mut TestAppContext, content: &str) -> Fixture<'a> {
    let window = cx.update(|cx| open_window_on(cx, content));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    Fixture { view, cx }
}

/// The UTF-16 range of the bytes `range` of `text`, as `helm-text` counts.
fn utf16(text: &str, range: Range<usize>) -> Range<usize> {
    let buffer = Buffer::from(text);
    let at = |byte| buffer.byte_to_utf16(byte).expect("a character boundary");
    at(range.start)..at(range.end)
}

impl Fixture<'_> {
    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
    }

    /// The input method shows `text` as marked, with its caret at the end.
    fn mark(&mut self, range: Option<Range<usize>>, text: &str) {
        self.view.update_in(self.cx, |view, window, cx| {
            view.replace_and_mark_text_in_range(range, text, None, window, cx);
        });
        self.cx.run_until_parked();
    }

    /// The input method commits `text`.
    fn commit(&mut self, range: Option<Range<usize>>, text: &str) {
        self.view.update_in(self.cx, |view, window, cx| {
            view.replace_text_in_range(range, text, window, cx);
        });
        self.cx.run_until_parked();
    }

    fn text(&self) -> String {
        self.view.read_with(self.cx, |view, _| text(view))
    }

    fn marked(&self) -> Option<String> {
        self.view.read_with(self.cx, marked)
    }

    fn marked_range(&mut self) -> Option<Range<usize>> {
        self.view.update_in(self.cx, |view, window, cx| {
            view.marked_text_range(window, cx)
        })
    }

    fn selected_range(&mut self) -> Range<usize> {
        self.view.update_in(self.cx, |view, window, cx| {
            let selected = view.selected_text_range(false, window, cx);
            selected.expect("there is always a selection").range
        })
    }

    /// The text in `range`, and the range it is adjusted to.
    fn text_in(&mut self, range: Range<usize>) -> (String, Range<usize>) {
        self.view.update_in(self.cx, |view, window, cx| {
            let mut adjusted = None;
            let text = view
                .text_for_range(range.clone(), &mut adjusted, window, cx)
                .expect("there is text");
            (text, adjusted.unwrap_or(range))
        })
    }

    fn bounds(&mut self, range: Range<usize>) -> Bounds<Pixels> {
        self.view
            .update_in(self.cx, |view, window, cx| {
                view.bounds_for_range(range, Bounds::default(), window, cx)
            })
            .expect("the range is in the text")
    }

    /// Sends the window a key-down, with no input method to pass it on to.
    fn key_down(&mut self, key: &str) {
        let keystroke = Keystroke::parse(key).expect("valid GPUI notation");
        self.cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.with_simulated_ime(),
            is_held: false,
        });
    }

    fn selections(&self) -> Vec<Selection> {
        self.view
            .read_with(self.cx, |view, _| selections(view).as_slice().to_vec())
    }
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn composing_changes_the_buffer_only_on_commit(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab");
    f.press("right");
    for text in ["n", "に", "にh", "にほ", "にほn", "にほん"] {
        f.mark(None, text);
        assert_eq!(f.marked().as_deref(), Some(text));
        assert_eq!(f.text(), "ab");
        let shown = format!("a{text}b");
        let range = utf16(&shown, 1..1 + text.len());
        assert_eq!(f.marked_range(), Some(range.clone()));
        assert_eq!(f.selected_range(), range.end..range.end);
        assert_eq!(f.text_in(range).0, text, "macOS sees the marked text");
    }
    f.commit(None, "日本");
    assert_eq!(f.marked(), None);
    assert_eq!(f.marked_range(), None);
    assert_eq!(f.text(), "a日本b");
    let end = utf16("a日本b", 0..7).end;
    assert_eq!(f.selected_range(), end..end);
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn part_of_the_marked_text_can_be_replaced(cx: &mut TestAppContext) {
    let mut f = open(cx, "😀 ");
    f.press("end");
    f.mark(None, "かんじ");
    let shown = "😀 かんじ";
    // The last two characters. The range counts from the start of the text.
    f.mark(Some(utf16(shown, 8..14)), "字");
    assert_eq!(f.marked().as_deref(), Some("か字"));
    assert_eq!(f.marked_range(), Some(utf16("😀 か字", 5..11)));
    f.commit(Some(utf16("😀 か字", 5..8)), "漢");
    assert_eq!(f.marked(), None);
    assert_eq!(f.text(), "😀 漢字");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn the_caret_goes_where_the_input_method_puts_it(cx: &mut TestAppContext) {
    let mut f = open(cx, "😀");
    f.press("end");
    f.view.update_in(f.cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "にほん", Some(1..2), window, cx);
    });
    // It counts from the start of the new text, and the emoji takes two.
    assert_eq!(f.selected_range(), 3..4);
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn a_dead_key_composes_an_accent(cx: &mut TestAppContext) {
    let mut f = open(cx, "caf");
    f.press("end");
    f.mark(None, "´");
    assert_eq!(f.text(), "caf");
    f.commit(None, "é");
    assert_eq!(f.text(), "café");
    f.press("cmd-z");
    assert_eq!(f.text(), "caf");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn text_replaces_a_range_at_every_cursor(cx: &mut TestAppContext) {
    let mut f = open(cx, "😀:s\n😀:s");
    f.press("end alt-cmd-down");
    // The two characters before the primary cursor.
    let cursor = f.selected_range().start;
    f.commit(Some(cursor - 2..cursor), "🙂");
    assert_eq!(f.text(), "😀🙂\n😀🙂");
    assert_eq!(
        f.selections(),
        [Selection::cursor(8), Selection::cursor(17)]
    );
    f.press("cmd-z");
    assert_eq!(f.text(), "😀:s\n😀:s");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn ranges_are_in_utf16(cx: &mut TestAppContext) {
    let content = "a😀b\r\nc";
    let mut f = open(cx, content);
    for bytes in [0..1, 1..5, 0..6, 5..6, 5..7, 7..8, 6..8, 7..9, 9..9] {
        let range = utf16(content, bytes.clone());
        let expected = (content[bytes].to_owned(), range.clone());
        assert_eq!(f.text_in(range), expected);
    }
    // Half of the emoji gives all of it, and says so.
    let emoji = utf16(content, 1..5);
    for half in [1..2, 2..3] {
        assert_eq!(f.text_in(half), ("😀".to_owned(), emoji.clone()));
    }
    // Past the end stops at the end.
    let len = utf16(content, 0..content.len()).end;
    assert_eq!(f.text_in(len - 1..len + 9), ("c".to_owned(), len - 1..len));

    f.press("right");
    assert_eq!(f.selected_range(), 1..1);
    f.press("shift-right");
    assert_eq!(f.selected_range(), emoji);
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn escape_cancels(cx: &mut TestAppContext) {
    let mut f = open(cx, "");
    f.press("a");
    f.mark(None, "にほ");
    f.press("escape");
    assert_eq!(f.marked(), None);
    assert_eq!(f.text(), "a");
    f.press("cmd-z");
    assert_eq!(f.text(), "", "one step, the typed a");
    f.press("cmd-shift-z cmd-shift-z");
    assert_eq!(f.text(), "a");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn losing_focus_cancels(cx: &mut TestAppContext) {
    let mut f = open(cx, "text");
    // GPUI's test platform opens a window without activating it.
    f.cx.update(|window, _| window.activate_window());
    f.cx.run_until_parked();
    f.mark(None, "にほ");
    f.cx.deactivate_window();
    assert_eq!(f.marked(), None);
    assert_eq!(f.text(), "text");
    assert_eq!(f.view.read_with(f.cx, |view, _| title(view)), "Helm");
    f.press("cmd-z");
    assert_eq!(f.text(), "text");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn a_commit_goes_to_every_cursor_in_one_undo_step(cx: &mut TestAppContext) {
    let mut f = open(cx, "a\nb\nc");
    f.press("alt-cmd-down alt-cmd-down");
    assert_eq!(f.selections().len(), 3);
    f.mark(None, "にほん");
    assert_eq!(f.text(), "a\nb\nc");
    f.commit(None, "日本");
    assert_eq!(f.text(), "日本a\n日本b\n日本c");
    f.press("cmd-z");
    assert_eq!(f.text(), "a\nb\nc");
    f.press("cmd-z");
    assert_eq!(f.text(), "a\nb\nc", "there was one step");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn a_commit_replaces_the_selection(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two");
    f.press("shift-alt-right");
    f.mark(None, "いち");
    assert_eq!(f.text(), "one two");
    assert_eq!(f.marked_range(), Some(0..2));
    assert_eq!(f.text_in(0..9).0, "いち two");
    f.commit(None, "一");
    assert_eq!(f.text(), "一 two");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn ending_the_marking_keeps_the_text(cx: &mut TestAppContext) {
    let mut f = open(cx, "");
    f.mark(None, "にほ");
    f.view
        .update_in(f.cx, |view, window, cx| view.unmark_text(window, cx));
    assert_eq!(f.marked(), None);
    assert_eq!(f.text(), "にほ");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn while_text_is_marked_keys_go_to_the_input_method(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab");
    f.press("right");
    f.mark(None, "にほ");
    for key in ["enter", "backspace", "left", "x", "cmd-z"] {
        f.key_down(key);
    }
    assert_eq!(f.marked().as_deref(), Some("にほ"));
    assert_eq!(f.text(), "ab");
    assert_eq!(f.selections(), [Selection::cursor(1)]);
}

/// An input method starts composing with a key that would type, so it has to
/// get that key first. A key with a binding never reaches it.
#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn a_key_that_types_goes_to_the_input_method(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab");
    f.key_down("n");
    assert_eq!(f.text(), "ab", "the key-down alone types nothing");
    f.key_down("right");
    assert_eq!(f.selections(), [Selection::cursor(1)]);
    // GPUI's test window hands on the text of a key the window didn't take.
    f.press("n");
    assert_eq!(f.text(), "anb");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn the_candidate_window_goes_under_the_text(cx: &mut TestAppContext) {
    let content = "a日b\n".repeat(200);
    let mut f = open(cx, &content);
    let start = f.bounds(0..0);
    assert_eq!(start.size.height, px(LINE_HEIGHT));
    // Line 2 is 4 UTF-16 units further on, and x grows along the line.
    let below = f.bounds(8..8);
    assert_eq!(below.left(), start.left());
    assert_eq!(below.top(), start.top() + px(2.0 * LINE_HEIGHT));
    let wide = f.bounds(1..2);
    assert!(wide.left() > start.left() && wide.size.width > px(0.0));

    f.press("right");
    f.mark(None, "にほ");
    let marked = f.bounds(1..3);
    assert_eq!(marked.left(), wide.left());
    assert!(marked.size.width > wide.size.width);

    // Composing brings the cursor back into view, and the window follows.
    f.press("escape cmd-down");
    f.mark(None, "に");
    let range = f.marked_range().expect("text is marked");
    let last = f.bounds(range);
    assert!(
        last.top() > start.top() && last.top() < px(768.0),
        "{last:?}"
    );
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn the_save_prompt_takes_no_text(cx: &mut TestAppContext) {
    let mut f = open(cx, "");
    f.press("a");
    f.mark(None, "に");
    assert!(!f.cx.simulate_close());
    assert!(f.view.read_with(f.cx, |view, _| question(view)).is_some());
    assert_eq!(f.marked(), None, "the prompt ends the composition");
    f.mark(None, "に");
    f.commit(None, "に");
    assert_eq!(f.marked(), None);
    assert_eq!(f.text(), "a");
}

#[gpui::test]
#[ignore = "T-208: not implemented yet"]
fn a_file_that_is_loading_takes_no_text(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    std::fs::write(&path, "text").expect("write");
    let f = open(cx, "");
    f.view.update_in(f.cx, |view, window, cx| {
        let open = Request::Open {
            path: Some(path),
            force: false,
        };
        request(view, open, window, cx);
        view.replace_and_mark_text_in_range(None, "に", None, window, cx);
        view.replace_text_in_range(None, "に", window, cx);
    });
    f.cx.run_until_parked();
    assert_eq!(f.marked(), None);
    assert_eq!(f.text(), "text");
}

/// GPUI's test window has no picker and panics when asked for one, which
/// shows that the key gets that far.
#[gpui::test]
#[ignore = "T-208: not implemented yet"]
#[should_panic(expected = "not implemented")]
fn ctrl_cmd_space_opens_the_emoji_picker(cx: &mut TestAppContext) {
    let f = open(cx, "");
    f.cx.simulate_keystrokes("ctrl-cmd-space");
}
