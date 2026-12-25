//! T-211 acceptance tests: where a cursor is drawn. No GPUI, so they run on
//! every platform.

use std::ops::Range;

use helm_editor::{Selection, Selections};
use helm_text::Buffer;
use helm_ui::layout::CursorStyle::{self, Bar, Block, Visual, VisualLine};
use helm_ui::layout::{drawn_cursor, drawn_cursors};

fn drawn(text: &str, anchor: usize, head: usize, style: CursorStyle) -> (usize, Range<usize>) {
    let cursor = drawn_cursor(&Buffer::from(text), &Selection::new(anchor, head), style);
    let cursor = cursor.expect("the head is in the text");
    (cursor.line, cursor.range)
}

#[test]
fn a_bar_is_at_the_head() {
    assert_eq!(drawn("ab\ncd", 0, 4, Bar), (1, 1..1));
    assert_eq!(drawn("ab\ncd", 5, 2, Bar), (0, 2..2));
}

#[test]
fn a_block_is_on_the_character_at_the_head() {
    let text = "a中😀e\u{301}b";
    assert_eq!(drawn(text, 0, 0, Block), (0, 0..1));
    assert_eq!(drawn(text, 1, 1, Block), (0, 1..4));
    assert_eq!(drawn(text, 4, 4, Block), (0, 4..8));
    // The accent is drawn on the e.
    assert_eq!(drawn(text, 8, 8, Block), (0, 8..11));
}

#[test]
fn a_block_at_the_end_of_a_line_is_on_its_last_character() {
    for text in ["中b", "中b\nc", "中b\r\nc"] {
        assert_eq!(drawn(text, 4, 4, Block), (0, 3..4), "{text:?}");
    }
    assert_eq!(drawn("ae\u{301}", 4, 4, Block), (0, 1..4));
}

#[test]
fn a_block_on_an_empty_line_has_no_character() {
    for style in [Block, Visual, VisualLine] {
        assert_eq!(drawn("", 0, 0, style), (0, 0..0));
        assert_eq!(drawn("a\n\nb", 2, 2, style), (1, 0..0));
        assert_eq!(drawn("a\n", 2, 2, style), (1, 0..0));
    }
}

#[test]
fn a_visual_block_is_on_the_last_character_the_selection_covers() {
    let text = "a中😀b\r\nc";
    for style in [Visual, VisualLine] {
        // Forward, the head is after that character.
        assert_eq!(drawn(text, 0, 1, style), (0, 0..1));
        assert_eq!(drawn(text, 0, 4, style), (0, 1..4));
        assert_eq!(drawn(text, 0, 8, style), (0, 4..8));
        // Backward, it is before it.
        assert_eq!(drawn(text, 9, 4, style), (0, 4..8));
        assert_eq!(drawn(text, 9, 1, style), (0, 1..4));
        // The selection covers the line break, so the head is on the next line.
        assert_eq!(drawn(text, 0, 11, style).0, 0);
        assert_eq!(drawn("\n\nb", 0, 1, style), (0, 0..0));
    }
}

#[test]
fn a_block_covers_marks_and_joined_emoji_wherever_the_head_is() {
    let family = "a👩\u{200d}👩\u{200d}👧b";
    for head in [1, 5, 8, 12, 15] {
        assert_eq!(drawn(family, head, head, Block), (0, 1..19), "{head}");
    }
    assert_eq!(drawn("cafe\u{301}", 4, 4, Block), (0, 3..6));
    assert_eq!(drawn("cafe\u{301}", 0, 6, Visual), (0, 3..6));
}

#[test]
fn no_visible_line_means_no_cursor() {
    let buffer = Buffer::from("a\nb");
    let one = Selections::new(vec![Selection::cursor(0)], 0).expect("not empty");
    assert_eq!(drawn_cursors(&buffer, &one, Block, 2..2), Ok(Vec::new()));
}

#[test]
fn only_the_cursors_on_visible_lines_are_drawn() {
    let buffer = Buffer::from("a\nb\nc\nd\n");
    let heads = [0, 2, 4, 6, 8].map(Selection::cursor).to_vec();
    let selections = Selections::new(heads, 0).expect("not empty");
    let lines = |style, visible| -> Vec<usize> {
        let drawn = drawn_cursors(&buffer, &selections, style, visible);
        let drawn = drawn.expect("the heads are in the text");
        drawn.iter().map(|cursor| cursor.line).collect()
    };
    assert_eq!(lines(Bar, 1..3), [1, 2]);
    assert_eq!(lines(Block, 1..3), [1, 2]);
    assert_eq!(lines(Bar, 3..5), [3, 4]);

    // Its head is at the start of line 3, and its block is on line 2.
    let one = Selections::new(vec![Selection::new(0, 6)], 0).expect("not empty");
    let line = |visible| {
        let drawn = drawn_cursors(&buffer, &one, Visual, visible).expect("in the text");
        drawn.first().map(|cursor| cursor.line)
    };
    assert_eq!((line(1..3), line(3..5)), (Some(2), None));
}

#[test]
fn a_head_outside_the_text_is_an_error() {
    let buffer = Buffer::from("ab");
    assert!(drawn_cursor(&buffer, &Selection::cursor(3), Block).is_err());
}
