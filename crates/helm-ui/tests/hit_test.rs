//! T-209 acceptance tests: which byte and which word the mouse is on. They
//! run on every platform.
//!
//! Every column is 10 points wide here and a line 20 high.

use std::ops::Range;

use helm_text::{Buffer, TextBuffer};
use helm_ui::layout::{ScrollPosition, TAB_WIDTH, display_column, dragged_word, hit_test, word_at};

const COLUMN: f32 = 10.0;
const LINE: f32 = 20.0;

fn hit_scrolled(text: &str, x: f32, y: f32, scroll: ScrollPosition) -> usize {
    hit_test(&Buffer::from(text), (x, y), LINE, scroll, |line| {
        let line = line.to_owned();
        move |byte| display_column(&line, byte, TAB_WIDTH) as f32 * COLUMN
    })
    .expect("the point is on the text or past it")
}

/// The byte at `x` on the first line of `text`.
fn hit(text: &str, x: f32) -> usize {
    hit_scrolled(text, x, 5.0, ScrollPosition::default())
}

#[test]
#[ignore = "T-209: not implemented yet"]
fn a_click_goes_to_the_nearer_side_of_the_character() {
    for (x, byte) in [
        (-50.0, 0),
        (0.0, 0),
        (4.9, 0),
        (5.0, 1),
        (14.9, 1),
        (15.0, 2),
    ] {
        assert_eq!(hit("abc", x), byte, "at {x}");
    }
}

#[test]
#[ignore = "T-209: not implemented yet"]
fn wide_and_long_characters_split_in_their_middle() {
    // The character, how many columns it takes, and its bytes.
    for (char, columns) in [("é", 1.0), ("中", 2.0), ("😀", 2.0)] {
        let text = format!("a{char}b");
        let middle = COLUMN + columns * COLUMN / 2.0;
        assert_eq!(hit(&text, middle - 0.1), 1, "the left half of {char}");
        assert_eq!(
            hit(&text, middle),
            1 + char.len(),
            "the right half of {char}"
        );
    }
}

#[test]
#[ignore = "T-209: not implemented yet"]
fn a_tab_splits_in_its_middle_at_each_stop() {
    for before in 0..=4 {
        let text = format!("{}\tb", "a".repeat(before));
        let start = before as f32 * COLUMN;
        let end = (before / TAB_WIDTH + 1) as f32 * TAB_WIDTH as f32 * COLUMN;
        let middle = (start + end) / 2.0;
        assert_eq!(hit(&text, middle - 0.1), before, "after {before} columns");
        assert_eq!(hit(&text, middle), before + 1, "after {before} columns");
    }
}

#[test]
#[ignore = "T-209: not implemented yet"]
fn a_combining_mark_stays_with_its_letter() {
    let text = "e\u{301}x";
    assert_eq!(hit(text, 4.0), 0);
    assert_eq!(hit(text, 6.0), 3);
    assert_eq!(hit(text, 12.0), 3);
    assert_eq!(hit("e\u{301}", 6.0), 3);
}

#[test]
#[ignore = "T-209: not implemented yet"]
fn past_the_end_of_a_line_is_before_its_line_break() {
    for text in ["ab\ncd", "ab\r\ncd", "ab\rcd", "ab"] {
        assert_eq!(hit(text, 500.0), 2, "{text:?}");
    }
    assert_eq!(hit("\r\nab", 500.0), 0);
    assert_eq!(hit("", 500.0), 0);
}

#[test]
#[ignore = "T-209: not implemented yet"]
fn above_the_text_is_its_start_and_below_it_its_end() {
    let text = "ab\r\ncd\r\n中";
    let at = |x, y| hit_scrolled(text, x, y, ScrollPosition::default());
    assert_eq!(at(15.0, -0.1), 0);
    assert_eq!(at(15.0, 20.0), 6, "the second line");
    assert_eq!(at(0.0, 59.9), 8, "the last line");
    assert_eq!(at(0.0, 60.0), text.len());
    assert_eq!(at(0.0, 1e9), text.len());
}

#[test]
#[ignore = "T-209: not implemented yet"]
fn a_scrolled_view_moves_the_lines() {
    let text: String = (0..100).map(|line| format!("{line:02}\n")).collect();
    let scroll = ScrollPosition {
        line: 10,
        offset: 15.0,
    };
    let line = |y| {
        let byte = hit_scrolled(&text, 0.0, y, scroll);
        Buffer::from(text.as_str())
            .byte_to_line(byte)
            .expect("in the text")
    };
    assert_eq!(line(0.0), 10);
    assert_eq!(line(4.9), 10);
    assert_eq!(line(5.0), 11);
    assert_eq!(line(-15.1), 9, "a drag above the viewport");
    assert_eq!(line(-1000.0), 0);
}

#[test]
#[ignore = "T-209: not implemented yet"]
fn a_double_click_takes_the_word_the_blanks_or_the_punctuation() {
    let cases: [(&str, usize, Range<usize>); 14] = [
        ("foo_1 bar", 2, 0..5),
        ("foo bar", 0, 0..3),
        // Between two runs, a word wins.
        ("foo bar", 3, 0..3),
        ("foo(bar)", 3, 0..3),
        ("foo(bar)", 4, 4..7),
        ("a -> b", 3, 2..4),
        ("a -> b", 2, 2..4),
        ("a    b", 3, 1..5),
        ("    ab", 2, 0..4),
        ("ab    ", 4, 2..6),
        ("ab    ", 6, 2..6),
        ("x 中文 y", 5, 2..8),
        // VS Code selects nothing after punctuation that ends a line.
        ("ab;", 3, 3..3),
        ("", 0, 0..0),
    ];
    for (line, byte, word) in cases {
        assert_eq!(word_at(line, byte), word, "{line:?} at {byte}");
    }
}

#[test]
#[ignore = "T-209: not implemented yet"]
fn a_drag_by_words_takes_a_word_only_from_inside_it() {
    assert_eq!(dragged_word("foo bar", 5), 4..7);
    for byte in [3, 4, 7] {
        assert_eq!(dragged_word("foo bar", byte), byte..byte);
    }
}
