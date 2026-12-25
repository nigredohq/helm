#![cfg(target_os = "macos")]
//! T-211 acceptance tests: what the window draws in Vim's modes, under GPUI's
//! test support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::ops::Range;

use gpui::{
    Bounds, Entity, EntityInputHandler, Modifiers, TestAppContext, VisualTestContext, point, px,
};
use helm_editor::Selection;
use helm_ui::layout::CursorStyle::{self, Bar, Block, Visual, VisualLine};
use helm_ui::layout::LINE_HEIGHT;
use helm_ui::test_support::{
    RootView, cursor_style, cursors, line_numbers, mode_text, open_window_on, selected, selections,
    status, text, typed, use_vim,
};

struct Fixture<'a> {
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

/// The window on `content` in Vim's normal mode, with one cursor at its start.
fn open<'a>(cx: &'a mut TestAppContext, content: &str) -> Fixture<'a> {
    let window = cx.update(|cx| open_window_on(cx, content));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    view.update(cx, |view, cx| {
        use_vim(view);
        cx.notify();
    });
    cx.run_until_parked();
    let mut f = Fixture { view, cx };
    // The first key gives the view the style of the mode.
    f.press("h");
    f
}

impl Fixture<'_> {
    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    fn style(&self) -> CursorStyle {
        self.view.read_with(self.cx, cursor_style)
    }

    fn cursors(&self) -> Vec<(usize, Range<usize>)> {
        let drawn = self.view.read_with(self.cx, cursors);
        drawn.into_iter().map(|c| (c.line, c.range)).collect()
    }

    fn selected(&self) -> Vec<(usize, Range<usize>)> {
        self.view.read_with(self.cx, selected)
    }

    fn read<T>(&self, read: impl FnOnce(&RootView) -> T) -> T {
        self.view.read_with(self.cx, |view, _| read(view))
    }

    fn mode(&self) -> String {
        self.read(mode_text).expect("Vim is on")
    }

    fn typed(&self) -> String {
        self.read(|view| typed(view).to_owned())
    }

    /// Clicks `right` points right of where UTF-16 offset `at` is drawn.
    fn click(&mut self, at: usize, right: f32) {
        let bounds = self.view.update_in(self.cx, |view, window, cx| {
            view.bounds_for_range(at..at, Bounds::default(), window, cx)
                .expect("in the text")
        });
        let position = bounds.origin + point(px(right), px(LINE_HEIGHT / 2.0));
        self.cx.simulate_click(position, Modifiers::default());
        self.cx.run_until_parked();
    }
}

#[gpui::test]
fn each_mode_has_its_shape_and_its_name(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two\n");
    for (keys, style, mode) in [
        ("h", Block, "Normal"),
        ("i", Bar, "Insert"),
        ("escape", Block, "Normal"),
        ("v", Visual, "Visual"),
        ("shift-v", VisualLine, "Visual line"),
        ("escape", Block, "Normal"),
        ("d", Block, "Normal"),
        ("escape", Block, "Normal"),
        (":", Bar, ":"),
        ("escape", Block, "Normal"),
    ] {
        f.press(keys);
        assert_eq!((f.style(), f.mode().as_str()), (style, mode), "{keys}");
    }
}

#[gpui::test]
fn the_block_is_on_the_character(cx: &mut TestAppContext) {
    let mut f = open(cx, "a中😀\n\n");
    let mut seen = vec![f.cursors()];
    for keys in ["l", "l", "j", "j"] {
        f.press(keys);
        seen.push(f.cursors());
    }
    assert_eq!(seen[0], [(0, 0..1)]);
    assert_eq!(seen[1], [(0, 1..4)]);
    assert_eq!(seen[2], [(0, 4..8)]);
    assert_eq!(seen[3], [(1, 0..0)]);
}

#[gpui::test]
fn a_visual_block_is_at_the_heads_end(cx: &mut TestAppContext) {
    let mut f = open(cx, "a中😀b\n");
    f.press("l v l");
    assert_eq!(f.cursors(), [(0, 4..8)]);
    assert_eq!(f.selected(), [(0, 1..8)]);
    f.press("h h");
    assert_eq!(f.cursors(), [(0, 0..1)]);
    assert_eq!(f.selected(), [(0, 0..4)]);
}

#[gpui::test]
fn visual_line_mode_draws_whole_lines(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\r\ntwo\r\nthree\r\nfour");
    f.press("l shift-v");
    assert_eq!(f.selected(), [(0, 0..5)]);
    assert_eq!(f.cursors(), [(0, 1..2)]);
    // What is stored stays the characters.
    let stored = f.read(|view| selections(view).primary());
    assert_eq!((stored.start(), stored.end()), (1, 2));
    f.press("j j");
    assert_eq!(f.selected(), [(0, 0..5), (1, 0..5), (2, 0..7)]);
    f.press("j");
    assert_eq!(f.selected().last(), Some(&(3, 0..4)));
}

#[gpui::test]
fn the_line_of_the_drawn_cursor_is_highlighted(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab\ncd\n");
    // `$` in visual mode takes the line break too, so the head is on line 1.
    f.press("v $");
    let drawn = f.cursors()[0].0;
    let highlighted = f.view.read_with(f.cx, line_numbers);
    let highlighted: Vec<_> = highlighted.iter().filter(|line| line.1).collect();
    assert_eq!((drawn, highlighted), (0, vec![&(1, true)]));
}

#[gpui::test]
fn the_keys_typed_so_far_show(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two\n");
    for keys in ["2 d", "\" a", "\" a 2 y", "g"] {
        f.press(keys);
        assert_eq!(f.typed(), keys.replace(' ', ""));
        assert_eq!(f.mode(), "Normal");
        f.press("escape");
        assert_eq!(f.typed(), "");
    }
    f.press("2 l");
    assert_eq!(f.typed(), "");
}

#[gpui::test]
fn losing_focus_drops_the_keys_typed_so_far(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two\n");
    f.cx.update(|window, _| window.activate_window());
    f.press("2 d");
    f.cx.deactivate_window();
    f.cx.run_until_parked();
    assert_eq!((f.typed(), f.mode()), (String::new(), "Normal".into()));
}

#[gpui::test]
fn the_command_line_and_its_error_show(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\n");
    f.press(": n o p e");
    assert_eq!(f.mode(), ":nope");
    f.press("enter");
    assert_eq!(f.mode(), "Normal");
    let error = f.read(|view| status(view).map(str::to_owned));
    assert!(error.expect("an error").contains("nope"));
    f.press("l");
    assert_eq!(f.read(|view| status(view).map(str::to_owned)), None);
}

#[gpui::test]
fn the_status_row_is_there_only_in_vim(cx: &mut TestAppContext) {
    let window = cx.update(|cx| open_window_on(cx, ""));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    assert!(cx.debug_bounds("status-row").is_none());
    view.update(cx, |view, cx| {
        use_vim(view);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("status-row").is_some());
}

#[gpui::test]
fn text_from_an_input_method_does_nothing_in_normal_mode(cx: &mut TestAppContext) {
    let mut f = open(cx, "one");
    let commit = |f: &mut Fixture| {
        f.view.update_in(f.cx, |view, window, cx| {
            view.replace_text_in_range(None, "中", window, cx);
        });
        f.cx.run_until_parked();
    };
    commit(&mut f);
    assert_eq!(f.read(text), "one");
    f.press("i");
    commit(&mut f);
    assert_eq!(f.read(text), "中one");
}

#[gpui::test]
fn a_click_past_the_end_draws_on_the_last_character(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\ntwo\n");
    f.click(7, 50.0);
    assert_eq!(f.cursors(), [(1, 2..3)]);
    f.press("x");
    assert_eq!(f.read(text), "one\ntw\n");
}

#[gpui::test]
fn a_click_ends_visual_mode_and_a_half_typed_command(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\ntwo\n");
    for keys in ["v l", "shift-v", "2 d", ": w"] {
        f.press(keys);
        f.click(5, 1.0);
        assert_eq!((f.mode(), f.typed()), ("Normal".into(), String::new()));
        assert_eq!(f.cursors(), [(1, 1..2)], "{keys}");
        let stored = f.read(|view| selections(view).primary());
        assert_eq!(stored, Selection::cursor(5), "{keys}");
    }
}

#[gpui::test]
fn page_keys_extend_a_visual_selection(cx: &mut TestAppContext) {
    let mut f = open(cx, &"abc\n".repeat(200));
    f.press("l v pagedown");
    let down = f.read(|view| selections(view).primary());
    assert_eq!(down.start(), 1);
    assert!(down.end() > 40, "{down:?}");
    // Going above the anchor keeps its character selected.
    f.press("escape g g 5 0 j v pageup");
    let up = f.read(|view| selections(view).primary());
    assert!(up.head < 200 - 40, "{up:?}");
    assert_eq!(up.end(), 50 * 4 + 1);
}

#[gpui::test]
fn cut_and_paste_end_visual_mode(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two\n");
    f.press("v l cmd-x");
    assert_eq!(
        (f.read(text).as_str(), f.mode().as_str()),
        ("e two\n", "Normal")
    );
    f.press("v cmd-v");
    assert_eq!(
        (f.read(text).as_str(), f.mode().as_str()),
        ("on two\n", "Normal")
    );
}

#[gpui::test]
fn paste_goes_into_an_open_command_line(cx: &mut TestAppContext) {
    let mut f = open(cx, "a/b\nc\n");
    f.press("v $ cmd-c escape : e space cmd-v");
    assert_eq!(f.mode(), ":e a/b");
    assert_eq!(f.read(text), "a/b\nc\n");
}
