#![cfg(target_os = "macos")]
//! T-209 acceptance tests: clicks and drags in the window, under GPUI's test
//! support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::ops::Range;
use std::time::Duration;

use gpui::{
    Bounds, Entity, EntityInputHandler, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext,
    point, px, size,
};
use helm_editor::Selection;
use helm_project::fixture::lines_10k;
use helm_text::{Buffer, TextBuffer};
use helm_ui::layout::LINE_HEIGHT;
use helm_ui::test_support::{
    RootView, bind, key_state, marked, open_window_on, scroll, selections, text, viewport_height,
};

struct Fixture<'a> {
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

const NONE: Modifiers = Modifiers {
    control: false,
    alt: false,
    shift: false,
    platform: false,
    function: false,
};
const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..NONE
};
const OPTION: Modifiers = Modifiers { alt: true, ..NONE };

/// The window on `content`, with one cursor at its start.
fn open<'a>(cx: &'a mut TestAppContext, content: &str) -> Fixture<'a> {
    let window = cx.update(|cx| open_window_on(cx, content));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    Fixture { view, cx }
}

impl Fixture<'_> {
    /// Just right of where byte `byte` is drawn, in the middle of its line.
    fn at(&mut self, byte: usize) -> Point<Pixels> {
        let bounds = self.view.update_in(self.cx, |view, window, cx| {
            let utf16 = Buffer::from(text(view).as_str())
                .byte_to_utf16(byte)
                .expect("a character boundary");
            view.bounds_for_range(utf16..utf16, Bounds::default(), window, cx)
                .expect("in the text")
        });
        bounds.origin + point(px(1.0), px(LINE_HEIGHT / 2.0))
    }

    fn down_at(&mut self, position: Point<Pixels>, click_count: usize, modifiers: Modifiers) {
        self.cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers,
            click_count,
            first_mouse: false,
        });
    }

    fn down(&mut self, byte: usize, click_count: usize, modifiers: Modifiers) {
        let position = self.at(byte);
        self.down_at(position, click_count, modifiers);
    }

    fn drag_to(&mut self, position: Point<Pixels>) {
        self.cx.simulate_event(MouseMoveEvent {
            position,
            pressed_button: Some(MouseButton::Left),
            modifiers: NONE,
        });
    }

    fn drag(&mut self, byte: usize) {
        let position = self.at(byte);
        self.drag_to(position);
    }

    fn up(&mut self) {
        self.cx.simulate_event(MouseUpEvent {
            button: MouseButton::Left,
            ..MouseUpEvent::default()
        });
    }

    /// `count` clicks at `byte`, as macOS sends them.
    fn click(&mut self, byte: usize, count: usize, modifiers: Modifiers) {
        for count in 1..=count {
            self.down(byte, count, modifiers);
            self.up();
        }
    }

    /// Scrolls towards the end of the text by `y` points.
    fn wheel(&mut self, y: f32) {
        self.cx.simulate_event(ScrollWheelEvent {
            position: point(px(100.0), px(100.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-y))),
            ..ScrollWheelEvent::default()
        });
        self.cx.run_until_parked();
    }

    /// The first line of the viewport.
    fn top(&self) -> usize {
        self.view
            .read_with(self.cx, |view, cx| scroll(view, cx).line)
    }

    /// The line the primary cursor is on.
    fn line(&self) -> usize {
        Buffer::from(self.text().as_str())
            .byte_to_line(self.primary().head)
            .expect("in the text")
    }

    fn mark(&mut self, range: Option<Range<usize>>, text: &str) {
        self.view.update_in(self.cx, |view, window, cx| {
            view.replace_and_mark_text_in_range(range, text, None, window, cx);
        });
        self.cx.run_until_parked();
    }

    fn text(&self) -> String {
        self.view.read_with(self.cx, |view, _| text(view))
    }

    /// Each selection's anchor and head, and the primary's index.
    fn selected(&self) -> (Vec<(usize, usize)>, usize) {
        self.view.read_with(self.cx, |view, _| {
            let all = selections(view);
            let pairs = all.as_slice().iter().map(|s| (s.anchor, s.head));
            (pairs.collect(), all.primary_index())
        })
    }

    fn primary(&self) -> Selection {
        self.view
            .read_with(self.cx, |view, _| selections(view).primary())
    }
}

#[gpui::test]
fn a_click_places_the_cursor(cx: &mut TestAppContext) {
    let text = "a\tb\r\n中😀é\r\nend";
    let mut f = open(cx, text);
    let starts = text.char_indices().map(|(byte, _)| byte);
    for byte in starts.filter(|&byte| text.as_bytes()[byte] != b'\n') {
        f.click(byte, 1, NONE);
        assert_eq!(f.selected(), (vec![(byte, byte)], 0));
    }
}

#[gpui::test]
fn a_click_past_the_text_goes_to_its_end(cx: &mut TestAppContext) {
    let mut f = open(cx, "ab\r\ncd");
    let past = f.at(0) + point(px(400.0), px(0.0));
    f.down_at(past, 1, NONE);
    f.up();
    assert_eq!(f.selected().0, [(2, 2)], "before the line break");
    let below = f.at(0) + point(px(0.0), px(400.0));
    f.down_at(below, 1, NONE);
    f.up();
    assert_eq!(f.selected().0, [(6, 6)]);
}

#[gpui::test]
fn a_drag_selects_either_way(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two\nthree");
    f.down(4, 1, NONE);
    f.drag(10);
    assert_eq!(f.selected().0, [(4, 10)]);
    f.drag(1);
    assert_eq!(f.selected().0, [(4, 1)]);
    f.up();
    f.drag(6);
    assert_eq!(f.selected().0, [(4, 1)], "the button is up");
}

#[gpui::test]
fn a_shift_click_extends_the_primary_selection(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two three");
    f.click(5, 1, NONE);
    f.click(8, 1, SHIFT);
    assert_eq!(f.selected().0, [(5, 8)]);
    f.click(2, 1, SHIFT);
    assert_eq!(f.selected().0, [(5, 2)]);
    f.down(9, 1, SHIFT);
    f.drag(11);
    assert_eq!(f.selected().0, [(5, 11)], "a shift-drag");
}

#[gpui::test]
fn an_option_click_adds_a_cursor(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\ntwo\nthree");
    f.click(5, 1, OPTION);
    f.click(9, 1, OPTION);
    assert_eq!(f.selected(), (vec![(0, 0), (5, 5), (9, 9)], 2));
    f.cx.simulate_keystrokes("x");
    assert_eq!(f.text(), "xone\ntxwo\ntxhree");
}

#[gpui::test]
fn an_option_click_on_a_cursor_takes_it_away(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\ntwo");
    f.click(0, 1, OPTION);
    assert_eq!(f.selected().0, [(0, 0)], "the only one stays");
    f.click(5, 1, OPTION);
    f.click(0, 1, OPTION);
    assert_eq!(f.selected(), (vec![(5, 5)], 0));
}

#[gpui::test]
fn an_option_drag_adds_a_selection(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\ntwo\nthree");
    f.click(1, 1, NONE);
    f.down(9, 1, OPTION);
    // Over the first cursor and back, which must still be there.
    f.drag(0);
    f.drag(12);
    f.up();
    assert_eq!(f.selected(), (vec![(1, 1), (9, 12)], 1));
    f.click(5, 2, OPTION);
    assert_eq!(f.selected(), (vec![(1, 1), (4, 7), (9, 12)], 1));
}

#[gpui::test]
fn a_double_click_selects_a_word(cx: &mut TestAppContext) {
    let mut f = open(cx, "foo->  bar 中文;");
    for (byte, word) in [
        (1, (0, 3)),
        (4, (3, 5)),
        (6, (5, 7)),
        (8, (7, 10)),
        (14, (11, 17)),
    ] {
        f.click(byte, 2, NONE);
        assert_eq!(f.selected().0, [word], "at {byte}");
    }
}

#[gpui::test]
fn a_drag_after_a_double_click_goes_by_words(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two three four");
    f.click(5, 1, NONE);
    f.down(5, 2, NONE);
    f.drag(10);
    assert_eq!(f.selected().0, [(4, 13)]);
    f.drag(1);
    assert_eq!(f.selected().0, [(7, 0)], "the first word stays selected");
    f.drag(5);
    assert_eq!(f.selected().0, [(4, 7)]);
}

#[gpui::test]
fn a_triple_click_selects_a_line(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\r\ntwo\r\nlast");
    f.click(6, 3, NONE);
    assert_eq!(f.selected().0, [(5, 10)], "with its line break");
    f.click(11, 3, NONE);
    assert_eq!(f.selected().0, [(10, 14)], "the last line");
    f.down(6, 3, NONE);
    f.drag(12);
    assert_eq!(f.selected().0, [(5, 14)]);
    f.drag(1);
    assert_eq!(f.selected().0, [(10, 0)]);
}

#[gpui::test]
fn a_drag_past_an_edge_scrolls_while_it_is_held(cx: &mut TestAppContext) {
    let mut f = open(cx, &lines_10k());
    let top = |f: &Fixture<'_>| f.view.read_with(f.cx, |view, cx| scroll(view, cx).line);
    let height = f.view.read_with(f.cx, viewport_height);
    let first = f.at(0);
    let below = first + point(px(0.0), px(height + 40.0));
    f.down(0, 1, NONE);
    f.drag_to(below);
    let mut last = (top(&f), f.primary().head);
    for _ in 0..3 {
        f.cx.executor().advance_clock(Duration::from_millis(100));
        f.cx.run_until_parked();
        let now = (top(&f), f.primary().head);
        assert!(now.0 > last.0 && now.1 > last.1, "{now:?} after {last:?}");
        last = now;
    }
    assert_eq!(f.primary().anchor, 0);

    // Back inside, it stops.
    f.drag_to(first);
    let inside = top(&f);
    f.cx.executor().advance_clock(Duration::from_millis(200));
    f.cx.run_until_parked();
    assert_eq!(top(&f), inside);

    // Above, it scrolls back, and letting go stops it.
    f.drag_to(first - point(px(0.0), px(60.0)));
    f.cx.executor().advance_clock(Duration::from_millis(50));
    f.cx.run_until_parked();
    let above = top(&f);
    assert!(above < inside);
    f.up();
    f.cx.executor().advance_clock(Duration::from_millis(200));
    f.cx.run_until_parked();
    assert_eq!(top(&f), above);
}

#[gpui::test]
fn a_click_doesnt_scroll(cx: &mut TestAppContext) {
    let mut f = open(cx, &lines_10k());
    // The last line is half cut off.
    f.cx.simulate_resize(size(px(800.0), px(480.0)));
    let last = f.at(0) + point(px(0.0), px(400.0));
    f.down_at(last, 3, NONE);
    f.up();
    assert!(f.primary().head > 0);
    let at = f.view.read_with(f.cx, |view, cx| scroll(view, cx).line);
    assert_eq!(at, 0);
}

#[gpui::test]
fn an_edit_during_a_drag_ends_it(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two");
    f.down(6, 1, NONE);
    f.cx.simulate_keystrokes("cmd-a backspace");
    f.drag_to(point(px(300.0), px(60.0)));
    assert_eq!(f.selected().0, [(0, 0)]);
}

#[gpui::test]
fn a_click_drops_a_half_typed_chord(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two");
    f.view.update(f.cx, |view, _| {
        bind(view, "cmd-k cmd-x", "editor.select_all");
    });
    f.cx.simulate_keystrokes("cmd-k");
    let pending = |f: &Fixture<'_>| {
        f.view
            .read_with(f.cx, |view, _| key_state(view).pending().len())
    };
    assert_eq!(pending(&f), 1);
    f.click(3, 1, NONE);
    assert_eq!(pending(&f), 0);
}

#[gpui::test]
fn a_click_drops_the_marked_text(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two");
    f.view.update_in(f.cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "か", None, window, cx);
    });
    f.cx.run_until_parked();
    let position = point(px(300.0), px(60.0));
    f.down_at(position, 1, NONE);
    assert_eq!(f.view.read_with(f.cx, marked), None);
    assert_eq!(f.text(), "one two");
}

#[gpui::test]
fn macos_can_ask_which_character_is_at_a_point(cx: &mut TestAppContext) {
    let mut f = open(cx, "😀b");
    let position = f.at(4);
    let index = f.view.update_in(f.cx, |view, window, cx| {
        view.character_index_for_point(position, window, cx)
    });
    assert_eq!(index, Some(2), "in UTF-16 units");
}

#[gpui::test]
fn a_click_in_the_cards_margin_is_on_a_line_that_shows(cx: &mut TestAppContext) {
    let mut f = open(cx, &lines_10k());
    let first = f.at(0);
    let height = f.view.read_with(f.cx, viewport_height);
    // The last line ends where the viewport does.
    let rest = LINE_HEIGHT - height % LINE_HEIGHT;
    f.wheel(10.0 * LINE_HEIGHT);
    let above = first - point(px(0.0), px(LINE_HEIGHT / 2.0 + 5.0));
    f.down_at(above, 1, NONE);
    // A hand that shakes selects nothing and scrolls nothing.
    f.drag_to(above + point(px(1.0), px(0.0)));
    f.cx.executor().advance_clock(Duration::from_millis(100));
    f.cx.run_until_parked();
    f.up();
    assert_eq!((f.top(), f.line()), (10, 10));
    assert!(f.primary().is_empty());

    f.wheel(rest);
    let below = first + point(px(0.0), px(height - LINE_HEIGHT / 2.0 + 5.0));
    f.down_at(below, 1, NONE);
    f.up();
    assert_eq!(f.line(), 10 + (height / LINE_HEIGHT) as usize);
}

#[gpui::test]
fn marking_text_during_a_drag_ends_the_drag(cx: &mut TestAppContext) {
    let mut f = open(cx, "one two three");
    f.down(4, 1, NONE);
    f.drag(7);
    f.mark(None, "か");
    f.drag(13);
    f.up();
    f.view.update_in(f.cx, |view, window, cx| {
        view.replace_text_in_range(None, "か", window, cx);
    });
    assert_eq!(f.text(), "one か three");
}

#[gpui::test]
fn a_click_that_drops_marked_text_goes_to_the_line_under_it(cx: &mut TestAppContext) {
    let mut f = open(cx, &lines_10k());
    let tenth = f.at(0) + point(px(0.0), px(10.0 * LINE_HEIGHT));
    f.mark(Some(0..2), "か");
    f.wheel(100.0 * LINE_HEIGHT);
    f.down_at(tenth, 1, NONE);
    f.up();
    assert_eq!(f.line(), 110);
}

/// GPUI gives a left button released with Ctrl held as the right one.
#[gpui::test]
fn letting_go_with_ctrl_held_ends_the_drag(cx: &mut TestAppContext) {
    let mut f = open(cx, &lines_10k());
    let height = f.view.read_with(f.cx, viewport_height);
    let below = f.at(0) + point(px(0.0), px(height + 40.0));
    f.down(0, 1, NONE);
    f.drag_to(below);
    f.cx.simulate_event(MouseUpEvent {
        button: MouseButton::Right,
        ..MouseUpEvent::default()
    });
    let top = f.top();
    f.cx.executor().advance_clock(Duration::from_millis(500));
    f.cx.run_until_parked();
    assert_eq!(f.top(), top);
}
