#![cfg(target_os = "macos")]
//! T-208: composing over a range, cancelling it, and composing out of view,
//! under GPUI's test support. The council's first round found these.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::ops::Range;

use gpui::{Bounds, Entity, EntityInputHandler, TestAppContext, VisualTestContext, px};
use helm_editor::{Request, Selection};
use helm_ui::RunOptions;
use helm_ui::test_support::{
    RootView, marked, open_error, open_window, open_window_on, request, scroll, selections, text,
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

    fn mark(&mut self, range: Option<Range<usize>>, text: &str) {
        self.view.update_in(self.cx, |view, window, cx| {
            view.replace_and_mark_text_in_range(range, text, None, window, cx);
        });
        self.cx.run_until_parked();
    }

    fn commit(&mut self, range: Option<Range<usize>>, text: &str) {
        self.view.update_in(self.cx, |view, window, cx| {
            view.replace_text_in_range(range, text, window, cx);
        });
        self.cx.run_until_parked();
    }

    fn text(&self) -> String {
        self.view.read_with(self.cx, |view, _| text(view))
    }

    fn selections(&self) -> Vec<Selection> {
        self.view
            .read_with(self.cx, |view, _| selections(view).as_slice().to_vec())
    }
}

#[gpui::test]
fn a_cancel_puts_the_selections_back(cx: &mut TestAppContext) {
    let mut f = open(cx, "cafe");
    f.press("end");
    // Marked twice, because a composition changes as it goes.
    for cancel in ["escape", "empty"] {
        f.mark(Some(3..4), "e");
        f.mark(None, "é");
        match cancel {
            "escape" => f.press("escape"),
            _ => f.mark(None, ""),
        }
        assert_eq!(f.selections(), [Selection::cursor(4)], "{cancel}");
    }
    f.press("s");
    assert_eq!(f.text(), "cafes");
}

#[gpui::test]
fn a_commit_replaces_the_range_that_was_marked(cx: &mut TestAppContext) {
    let mut f = open(cx, "cafe");
    f.press("end");
    f.mark(Some(3..4), "e");
    f.commit(None, "é");
    assert_eq!(f.text(), "café");
}

#[gpui::test]
fn a_range_can_run_past_the_marked_text(cx: &mut TestAppContext) {
    let mut f = open(cx, "abc");
    f.press("right right");
    f.mark(None, "x");
    // macOS sees "abxc", and this is all but the "a".
    f.commit(Some(1..4), "é");
    assert_eq!(f.text(), "aé");
}

#[gpui::test]
fn a_range_away_from_the_marked_text_deletes_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx, "hello world");
    f.press("end");
    f.mark(None, "x");
    f.commit(Some(0..1), "H");
    assert!(f.text().starts_with("hello world"), "{}", f.text());
}

#[gpui::test]
fn a_range_takes_no_line_break_at_another_cursor(cx: &mut TestAppContext) {
    let mut f = open(cx, "x\r\n\r\nab");
    // One cursor on the empty line, and the primary before the "a".
    f.press("down alt-cmd-down");
    assert_eq!(f.selections(), [Selection::cursor(3), Selection::cursor(5)]);
    f.commit(Some(5..6), "é");
    assert_eq!(f.text(), "x\r\né\r\néb");
}

#[gpui::test]
fn composing_over_a_long_selection_shows_its_start(cx: &mut TestAppContext) {
    let mut f = open(cx, &"line\n".repeat(200));
    // The view shows the end of the text, where the selection's head is.
    f.press("cmd-down shift-left cmd-a shift-right");
    assert!(f.view.read_with(f.cx, scroll).line > 100);
    f.mark(None, "に");
    assert_eq!(f.view.read_with(f.cx, scroll).line, 0);
    let bounds = f.view.update_in(f.cx, |view, window, cx| {
        view.bounds_for_range(0..1, Bounds::default(), window, cx)
    });
    let top = bounds.expect("it is in the text").top();
    assert!(top >= px(0.0) && top < px(768.0), "{top:?}");
}

#[gpui::test]
fn nothing_is_marked_while_a_file_loads(cx: &mut TestAppContext) {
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
        assert_eq!(marked(view, cx), None);
        view.replace_text_in_range(None, "に", window, cx);
        assert_eq!(text(view), "");
    });
}

#[gpui::test]
fn marked_text_takes_the_place_of_the_launch_error(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("temp dir");
    let options = RunOptions {
        path: Some(dir.path().to_owned()),
        ..RunOptions::default()
    };
    let window = cx.update(|cx| open_window(cx, options));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    let mut f = Fixture { view, cx };
    assert!(f.view.read_with(f.cx, |view, _| open_error(view).is_some()));
    f.mark(None, "に");
    assert!(f.view.read_with(f.cx, |view, _| open_error(view).is_none()));
}
