#![cfg(target_os = "macos")]
//! T-209 acceptance tests: cut, copy and paste, under GPUI's test support
//! with its test clipboard.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use gpui::{ClipboardItem, Entity, TestAppContext, VisualTestContext};
use helm_editor::{Request, Selection};
use helm_ui::test_support::{
    RootView, clipboard_register, copy_elsewhere, open_window_on, request, selections, text,
    use_vim,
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

impl Fixture<'_> {
    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
    }

    fn text(&self) -> String {
        self.view.read_with(self.cx, |view, _| text(view))
    }

    fn selections(&self) -> Vec<Selection> {
        self.view
            .read_with(self.cx, |view, _| selections(view).as_slice().to_vec())
    }

    fn clipboard(&self) -> Option<String> {
        self.cx.read_from_clipboard()?.text()
    }

    /// The text of the session's `+` register.
    fn register(&self) -> Option<String> {
        self.view
            .read_with(self.cx, |view, _| clipboard_register(view))
    }

    fn copy_elsewhere(&mut self, text: &str) {
        self.view
            .update(self.cx, |view, cx| copy_elsewhere(view, text, cx));
    }
}

/// At least 1 MB with every kind of line break, characters of every width in
/// UTF-8, and a BOM character.
fn one_megabyte() -> String {
    "\u{feff}ascii\té 中 😀\nlf\r\ncrlf\rlone cr \0 e\u{301}\n".repeat(25_000)
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn a_megabyte_round_trips_byte_for_byte(cx: &mut TestAppContext) {
    let content = one_megabyte();
    assert!(content.len() > 1_000_000);
    let mut f = open(cx, &content);
    f.press("cmd-a cmd-c");
    assert!(f.clipboard().as_ref() == Some(&content), "copied");
    f.press("backspace");
    assert_eq!(f.text(), "");
    f.press("cmd-v");
    assert!(f.text() == content, "pasted");
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn several_selections_are_joined_with_the_files_newline(cx: &mut TestAppContext) {
    for newline in ["\n", "\r\n"] {
        let mut f = open(cx, &format!("ab{newline}cd{newline}"));
        f.press("cmd-alt-down shift-right cmd-c");
        assert_eq!(f.clipboard(), Some(format!("a{newline}c")));
        assert_eq!(f.register(), f.clipboard());
    }
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn a_copy_with_only_cursors_takes_whole_lines(cx: &mut TestAppContext) {
    for newline in ["\n", "\r\n"] {
        let mut f = open(cx, &format!("one{newline}two{newline}three"));
        f.press("right cmd-c");
        assert_eq!(f.clipboard(), Some(format!("one{newline}")));
        f.press("cmd-alt-down cmd-c");
        assert_eq!(f.clipboard(), Some(format!("one{newline}two{newline}")));
        // The last line gets the line break it hasn't got.
        f.press("escape cmd-down cmd-c");
        assert_eq!(f.clipboard(), Some(format!("three{newline}")));
    }
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn a_cut_undoes_in_one_step_with_its_selections(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab\ncd\n");
    f.press("x backspace cmd-alt-down shift-right");
    let before = f.selections();
    assert_eq!(before.len(), 2);
    f.press("cmd-x");
    assert_eq!(f.text(), "b\nd\n");
    assert_eq!(f.clipboard().as_deref(), Some("a\nc"));
    f.press("z cmd-z");
    assert_eq!(f.text(), "b\nd\n", "typing after it is its own step");
    f.press("cmd-z");
    assert_eq!(f.text(), "ab\ncd\n");
    assert_eq!(f.selections(), before);
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn a_cut_with_only_cursors_takes_whole_lines(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\r\ntwo\r\nthree");
    f.press("right cmd-alt-down cmd-x");
    assert_eq!(f.text(), "three");
    assert_eq!(f.clipboard().as_deref(), Some("one\r\ntwo\r\n"));
    f.press("cmd-z");
    assert_eq!(f.text(), "one\r\ntwo\r\nthree");
    let lines = [Selection::new(0, 5), Selection::new(5, 10)];
    assert_eq!(f.selections(), lines);
}

/// Shift+Right does nothing at the end of the text, so one cursor stays.
#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn cursors_beside_a_selection_copy_and_cut_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx, "abcd\n");
    f.press("cmd-alt-down shift-right cmd-x");
    assert_eq!(f.clipboard().as_deref(), Some("a"));
    assert_eq!(f.text(), "bcd\n");
    assert_eq!(f.selections(), [Selection::cursor(0), Selection::cursor(4)]);
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn a_paste_goes_in_at_every_cursor_in_one_step(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab\ncd\n");
    f.copy_elsewhere("1\r\n2");
    f.press("q cmd-alt-down shift-left cmd-v");
    assert_eq!(
        f.text(),
        "1\r\n2ab\n1\r\n2d\n",
        "it takes the selections' place"
    );
    f.press("z cmd-z");
    assert_eq!(
        f.text(),
        "1\r\n2ab\n1\r\n2d\n",
        "typing after it is its own step"
    );
    f.press("cmd-z");
    assert_eq!(f.text(), "qab\ncd\n");
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn an_empty_clipboard_pastes_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab");
    f.press("shift-right cmd-v");
    f.copy_elsewhere("");
    f.press("cmd-v");
    assert_eq!(f.text(), "ab");
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn a_request_sets_the_clipboard_and_the_register(cx: &mut TestAppContext) {
    let f = open(cx, "ab");
    let to_set = Request::SetClipboard {
        text: "yanked\n".into(),
    };
    f.view.update_in(f.cx, |view, window, cx| {
        request(view, to_set, window, cx);
    });
    assert_eq!(f.clipboard().as_deref(), Some("yanked\n"));
    assert_eq!(f.register().as_deref(), Some("yanked\n"));
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn a_copy_in_another_app_is_seen_before_the_next_key(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab");
    f.press("cmd-c");
    f.copy_elsewhere("theirs");
    f.press("right");
    assert_eq!(f.register().as_deref(), Some("theirs"));

    f.view.update(f.cx, |view, _| use_vim(view));
    f.copy_elsewhere("newer ");
    f.press("0 \" + shift-p");
    assert_eq!(f.text(), "newer ab");
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn the_clipboard_is_read_only_when_its_count_changes(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab");
    f.copy_elsewhere("first");
    f.press("right");
    // No count goes with this one, so nothing should notice it.
    f.cx.write_to_clipboard(ClipboardItem::new_string("unseen".into()));
    f.press("left");
    assert_eq!(f.register().as_deref(), Some("first"));
}

#[gpui::test]
#[ignore = "T-209: not implemented yet"]
fn a_window_that_becomes_active_looks_at_the_clipboard(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab");
    f.cx.deactivate_window();
    f.copy_elsewhere("theirs");
    f.cx.run_until_parked();
    assert_ne!(f.register().as_deref(), Some("theirs"));
    f.cx.update(|window, _| window.activate_window());
    f.cx.run_until_parked();
    assert_eq!(f.register().as_deref(), Some("theirs"));
}
