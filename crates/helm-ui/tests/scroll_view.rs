#![cfg(target_os = "macos")]
//! T-206 acceptance tests: scrolling the window with keys and the wheel,
//! under GPUI's test support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use gpui::{
    Entity, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point, px, size,
};
use helm_editor::Selection;
use helm_project::fixture::{LINES_10K, lines_10k};
use helm_text::{Buffer, TextBuffer};
use helm_ui::layout::{LINE_HEIGHT, ScrollPosition};
use helm_ui::test_support::{RootView, open_window_on, scroll, selections, text};

struct Fixture<'a> {
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

/// The window on T-202's 10,000 lines, and an empty last line after them.
fn open(cx: &mut TestAppContext) -> Fixture<'_> {
    let window = cx.update(|cx| open_window_on(cx, &lines_10k()));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    Fixture { view, cx }
}

fn at(line: usize, offset: f32) -> ScrollPosition {
    ScrollPosition { line, offset }
}

impl Fixture<'_> {
    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
    }

    /// Turns the wheel. A positive `y` moves the text down, as on macOS.
    fn wheel(&mut self, delta: ScrollDelta) {
        self.cx.simulate_event(ScrollWheelEvent {
            position: point(px(100.0), px(100.0)),
            delta,
            ..ScrollWheelEvent::default()
        });
    }

    fn wheel_pixels(&mut self, y: f32) {
        self.wheel(ScrollDelta::Pixels(point(px(0.0), px(y))));
    }

    fn scroll(&self) -> ScrollPosition {
        self.view.read_with(self.cx, scroll)
    }

    fn primary(&self) -> Selection {
        self.view
            .read_with(self.cx, |view, _| selections(view).primary())
    }

    /// The line of the primary selection's head.
    fn head_line(&self) -> usize {
        let text = self.view.read_with(self.cx, |view, _| text(view));
        Buffer::from(text.as_str())
            .byte_to_line(self.primary().head)
            .expect("the head is in the text")
    }

    fn height(&mut self) -> f32 {
        self.cx
            .update(|window, _| f32::from(window.viewport_size().height))
    }

    /// How many whole lines fit in the window.
    fn page(&mut self) -> usize {
        (self.height() / LINE_HEIGHT).floor() as usize
    }

    /// How far down the text the top of the window is, in points.
    fn top(&self) -> f64 {
        let scroll = self.scroll();
        scroll.line as f64 * f64::from(LINE_HEIGHT) + f64::from(scroll.offset)
    }
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn cmd_down_shows_the_last_line_and_cmd_up_the_first(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.press("cmd-down");
    assert_eq!(f.head_line(), LINES_10K, "the empty last line");
    let text_height = (LINES_10K + 1) as f64 * f64::from(LINE_HEIGHT);
    assert_eq!(f.top() + f64::from(f.height()), text_height);
    f.press("cmd-up");
    assert_eq!(f.scroll(), at(0, 0.0));
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn page_down_moves_the_cursor_and_the_view_and_page_up_undoes_it(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let page = f.page();
    f.press("pagedown");
    assert_eq!(f.head_line(), page);
    assert_eq!(f.scroll(), at(page, 0.0));
    assert!(f.primary().is_empty());
    f.press("pagedown");
    assert_eq!(f.head_line(), 2 * page);
    assert_eq!(f.scroll(), at(2 * page, 0.0));
    f.press("pageup pageup");
    assert_eq!(f.primary(), Selection::cursor(0));
    assert_eq!(f.scroll(), at(0, 0.0));
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn page_down_keeps_the_cursors_row_and_column(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let page = f.page();
    f.press("down down down right right right");
    f.press("pagedown");
    // Every line up to 98 has the same length and only ASCII.
    let line_len = lines_10k().find('\n').unwrap() + 1;
    assert_eq!(
        f.primary(),
        Selection::cursor((page + 3) * line_len + 3),
        "three lines and three columns in"
    );
    assert_eq!(f.scroll(), at(page, 0.0));
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn page_down_and_up_stop_at_the_ends(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.press("cmd-down");
    let end = f.scroll();
    f.press("up pagedown");
    assert_eq!(f.head_line(), LINES_10K);
    assert_eq!(f.scroll(), end);
    f.press("cmd-up down pageup");
    assert_eq!(f.head_line(), 0);
    assert_eq!(f.scroll(), at(0, 0.0));
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn shift_page_down_and_up_select(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let page = f.page();
    f.press("shift-pagedown");
    assert_eq!(f.primary().anchor, 0);
    assert_eq!(f.head_line(), page);
    assert_eq!(f.scroll(), at(page, 0.0));
    f.press("shift-pageup");
    assert_eq!(f.primary(), Selection::cursor(0));
    assert_eq!(f.scroll(), at(0, 0.0));
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn the_wheel_moves_the_view_and_not_the_cursor(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.wheel_pixels(-50.5);
    assert_eq!(f.scroll(), at(2, 10.5));
    f.wheel_pixels(-0.25);
    f.wheel_pixels(-0.25);
    assert_eq!(f.scroll(), at(2, 11.0), "parts of a pixel add up");
    f.wheel_pixels(31.0);
    assert_eq!(f.scroll(), at(1, 0.0));
    f.wheel(ScrollDelta::Lines(point(0.0, -3.0)));
    assert_eq!(f.scroll(), at(4, 0.0), "a mouse wheel counts lines");
    f.wheel_pixels(1000.0);
    assert_eq!(f.scroll(), at(0, 0.0), "stops at the top");
    assert_eq!(f.primary(), Selection::cursor(0));
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn a_change_scrolls_back_to_the_cursor(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let page = f.page();
    for (keys, what) in [
        ("right", "the cursor moved"),
        ("x", "text was typed"),
        ("delete", "text changed and the cursor didn't move"),
    ] {
        f.wheel_pixels(-5000.0);
        assert_eq!(f.scroll(), at(250, 0.0));
        f.press(keys);
        assert_eq!(f.scroll(), at(0, 0.0), "{what}");
    }
    f.wheel_pixels(-5000.0);
    f.press("escape cmd-j");
    assert_eq!(f.scroll(), at(250, 0.0), "nothing changed");
    f.press("pagedown");
    assert_eq!(f.head_line(), page);
    assert_eq!(f.scroll(), at(page - 1, 0.0), "one line below the top");
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn moving_down_scrolls_only_past_the_edge(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let page = f.page();
    f.press(&vec!["down"; page - 1].join(" "));
    assert_eq!(f.scroll(), at(0, 0.0), "the last line that fits");
    f.press("down");
    assert_eq!(f.head_line(), page);
    // The line below the cursor's ends at the bottom of the window.
    let bottom = (page + 2) as f64 * f64::from(LINE_HEIGHT);
    assert_eq!(f.top() + f64::from(f.height()), bottom);
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn a_resize_keeps_the_top_line_and_the_end_in_reach(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.wheel_pixels(-5007.0);
    f.cx.simulate_resize(size(px(800.0), px(400.0)));
    f.cx.run_until_parked();
    assert_eq!(f.scroll(), at(250, 7.0));
    f.press("cmd-down");
    assert_eq!(f.scroll(), at(LINES_10K + 1 - 20, 0.0));
    f.cx.simulate_resize(size(px(800.0), px(600.0)));
    f.cx.run_until_parked();
    assert_eq!(f.scroll(), at(LINES_10K + 1 - 30, 0.0));
}

#[gpui::test]
#[ignore = "T-206: not implemented yet"]
fn deleting_the_text_brings_the_view_back(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.press("cmd-down cmd-a backspace");
    assert_eq!(f.scroll(), at(0, 0.0));
}
