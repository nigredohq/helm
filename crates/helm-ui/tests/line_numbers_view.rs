#![cfg(target_os = "macos")]
//! T-215 acceptance tests: line numbers and the current line's highlight in
//! the window, under GPUI's test support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use gpui::{
    Bounds, Entity, EntityInputHandler, Modifiers, MouseButton, MouseDownEvent, Pixels, Point,
    ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point, px,
};
use helm_ui::layout::LINE_HEIGHT;
use helm_ui::test_support::{
    RootView, code_left, line_numbers, open_window_on, selections, take_shaped_lines, text,
    viewport_height,
};

/// From the card's inner left edge to the code, with numbers of two digits
/// and of three.
const TWO_DIGITS: f32 = 16.0 + 16.0 + 20.0;
const THREE_DIGITS: f32 = 16.0 + 24.0 + 20.0;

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

/// `count` lines, the last one empty.
fn lines(count: usize) -> String {
    "x\n".repeat(count - 1)
}

impl Fixture<'_> {
    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
    }

    fn numbers(&self) -> Vec<usize> {
        let drawn = self.view.read_with(self.cx, line_numbers);
        drawn.into_iter().map(|(number, _)| number).collect()
    }

    /// The numbers of the highlighted lines.
    fn highlighted(&self) -> Vec<usize> {
        let drawn = self.view.read_with(self.cx, line_numbers);
        let current = drawn.into_iter().filter(|(_, current)| *current);
        current.map(|(number, _)| number).collect()
    }

    fn code_left(&self) -> f32 {
        self.view.read_with(self.cx, code_left)
    }

    fn head(&self) -> usize {
        self.view
            .read_with(self.cx, |view, _| selections(view).primary().head)
    }

    fn wheel(&mut self, y: f32) {
        self.cx.simulate_event(ScrollWheelEvent {
            position: point(px(100.0), px(100.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-y))),
            ..ScrollWheelEvent::default()
        });
        self.cx.run_until_parked();
    }

    /// The left end of the UTF-16 offset `at`, as macOS asks for it.
    fn position(&mut self, at: usize) -> Point<Pixels> {
        let bounds = self.view.update_in(self.cx, |view, window, cx| {
            view.bounds_for_range(at..at, Bounds::default(), window, cx)
        });
        bounds.expect("in the text").origin
    }

    fn click(&mut self, position: Point<Pixels>, modifiers: Modifiers) {
        self.cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers,
            click_count: 1,
            first_mouse: false,
        });
        self.cx.run_until_parked();
    }
}

#[gpui::test]
fn an_empty_buffer_shows_one_highlighted_line(cx: &mut TestAppContext) {
    let mut f = open(cx, "");
    assert_eq!(f.numbers(), [1]);
    assert_eq!(f.highlighted(), [1]);
    assert_eq!(f.code_left(), TWO_DIGITS);
    // Clicks and the input method measure from the same place.
    let card = f.cx.debug_bounds("editor-card").expect("it is drawn");
    let code = card.left() + px(1.0 + TWO_DIGITS);
    assert_eq!(f.position(0).x, code);
}

#[gpui::test]
fn an_empty_last_line_has_a_number(cx: &mut TestAppContext) {
    for (text, last) in [("a\nb", 2), ("a\nb\n", 3), ("a\r\nb\r\n", 3)] {
        let f = open(cx, text);
        assert_eq!(f.numbers().last(), Some(&last), "{text:?}");
    }
}

#[gpui::test]
fn the_numbers_scroll_with_the_text(cx: &mut TestAppContext) {
    let mut f = open(cx, &lines(500));
    let height = f.view.read_with(f.cx, viewport_height);
    // Whole lines from the top, and one that is cut off if there is room.
    let shown = (height / LINE_HEIGHT).ceil() as usize;
    assert_eq!(f.numbers(), (1..=shown).collect::<Vec<_>>());

    f.wheel(1.5 * LINE_HEIGHT);
    assert_eq!(f.numbers()[0], 2, "the second line is half in view");
    assert_eq!(f.highlighted(), [0usize; 0], "the cursor is out of view");

    f.wheel(1e6);
    assert_eq!(f.numbers().last(), Some(&500));
}

#[gpui::test]
fn the_code_moves_when_the_numbers_get_wider(cx: &mut TestAppContext) {
    let mut f = open(cx, &lines(99));
    assert_eq!(f.code_left(), TWO_DIGITS);
    let before = f.position(0);

    f.press("enter");
    assert_eq!(f.code_left(), THREE_DIGITS);
    // The input method's window goes with the code.
    let moved = f.position(0).x - before.x;
    assert_eq!(moved, px(THREE_DIGITS - TWO_DIGITS));

    f.press("cmd-z");
    assert_eq!(f.code_left(), TWO_DIGITS);
    assert_eq!(f.position(0), before);
}

#[gpui::test]
fn scrolling_does_not_change_the_width(cx: &mut TestAppContext) {
    let mut f = open(cx, &lines(1_000));
    let left = f.code_left();
    f.wheel(1e6);
    assert_eq!(f.numbers().last(), Some(&1_000));
    assert_eq!(f.code_left(), left);
}

#[gpui::test]
fn each_line_with_a_cursor_is_highlighted_once(cx: &mut TestAppContext) {
    let mut f = open(cx, "abc\ndef\nghi");
    let option = Modifiers {
        alt: true,
        ..Modifiers::default()
    };
    // Two on the first line, and one on the third.
    for byte in [2, 8] {
        let position = f.position(byte) + point(px(1.0), px(1.0));
        f.click(position, option);
    }
    let cursors = f
        .view
        .read_with(f.cx, |view, _| selections(view).as_slice().len());
    assert_eq!(cursors, 3);
    assert_eq!(f.highlighted(), [1, 3]);
}

#[gpui::test]
fn a_selection_highlights_the_line_of_its_cursor(cx: &mut TestAppContext) {
    let mut f = open(cx, "abc\ndef\nghi");
    f.press("shift-down shift-down");
    assert_eq!(f.highlighted(), [3], "made forwards");
    f.press("right shift-up shift-up");
    assert_eq!(f.highlighted(), [1], "made backwards");
}

#[gpui::test]
fn the_lines_of_marked_text_are_highlighted(cx: &mut TestAppContext) {
    let mut f = open(cx, "abc\ndef\nghi");
    let below = f.position(4) + point(px(1.0), px(1.0));
    let option = Modifiers {
        alt: true,
        ..Modifiers::default()
    };
    f.click(below, option);
    f.view.update_in(f.cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "に", None, window, cx);
    });
    f.cx.run_until_parked();
    assert_eq!(f.highlighted(), [1, 2]);
}

#[gpui::test]
fn marked_text_highlights_the_start_of_a_selection(cx: &mut TestAppContext) {
    let mut f = open(cx, "abc\ndef\nghi");
    f.press("shift-down shift-down");
    f.view.update_in(f.cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "に", None, window, cx);
    });
    f.cx.run_until_parked();
    assert_eq!(f.highlighted(), [1]);
}

#[gpui::test]
fn a_click_on_a_number_goes_to_the_lines_start(cx: &mut TestAppContext) {
    let mut f = open(cx, "abc\ndef\nghi");
    let start = f.position(4) + point(px(0.0), px(LINE_HEIGHT / 2.0));
    for left in [1.0, 25.0, TWO_DIGITS - 1.0] {
        f.press("cmd-down");
        f.click(start - point(px(left), px(0.0)), Modifiers::default());
        assert_eq!(f.head(), 4, "{left} points left of the code");
    }
    let letter = f.position(6) + point(px(1.0), px(LINE_HEIGHT / 2.0));
    f.click(letter, Modifiers::default());
    assert_eq!(f.head(), 6);
}

#[gpui::test]
fn the_numbers_are_not_lines_of_text(cx: &mut TestAppContext) {
    let mut f = open(cx, "abc\ndef");
    f.view.update(f.cx, |view, cx| take_shaped_lines(view, cx));
    f.press("down");
    let shaped = f.view.update(f.cx, |view, cx| take_shaped_lines(view, cx));
    assert_eq!(shaped, [0usize; 0], "only the highlight moved");
    assert_eq!(f.highlighted(), [2]);
    assert_eq!(f.view.read_with(f.cx, |view, _| text(view)), "abc\ndef");
}
