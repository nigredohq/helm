//! T-204 acceptance tests: the editor view's layout, on every platform.

use helm_editor::{Selection, Selections};
use helm_project::fixture::{LINES_10K, lines_10k};
use helm_text::{Buffer, TextBuffer};
use helm_ui::layout::{
    ScrollPosition, SelectionPiece, byte_column, display_column, selection_pieces, visible_lines,
};

const LINE_HEIGHT: f32 = 20.0;
/// Sixty whole lines.
const VIEWPORT: f32 = 1200.0;
const TAB: usize = 4;

fn at(line: usize, offset: f32) -> ScrollPosition {
    ScrollPosition { line, offset }
}

fn selections(pairs: &[(usize, usize)]) -> Selections {
    let all = pairs.iter().map(|&(a, h)| Selection::new(a, h)).collect();
    Selections::new(all, 0).expect("at least one selection")
}

fn pieces(
    text: &str,
    pairs: &[(usize, usize)],
    visible: std::ops::Range<usize>,
) -> Vec<SelectionPiece> {
    selection_pieces(&Buffer::from(text), &selections(pairs), visible).expect("offsets are valid")
}

fn piece(line: usize, range: std::ops::Range<usize>, cursor: Option<usize>) -> SelectionPiece {
    SelectionPiece {
        line,
        range,
        cursor,
    }
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn visible_lines_at_the_top_middle_and_end_of_the_fixture() {
    let lines = Buffer::from(lines_10k().as_str()).len_lines();
    // The text ends in LF, so it has an empty last line.
    assert_eq!(lines, LINES_10K + 1);
    let visible = |scroll| visible_lines(LINE_HEIGHT, VIEWPORT, scroll, lines);
    assert_eq!(visible(at(0, 0.0)), 0..60);
    assert_eq!(visible(at(5000, 0.0)), 5000..5060);
    assert_eq!(visible(at(lines - 60, 0.0)), lines - 60..lines);
    assert_eq!(visible(at(lines - 10, 0.0)), lines - 10..lines);
    assert!(visible(at(lines, 0.0)).is_empty());
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn a_viewport_taller_than_the_text_shows_every_line() {
    assert_eq!(visible_lines(LINE_HEIGHT, VIEWPORT, at(0, 0.0), 3), 0..3);
    assert_eq!(visible_lines(LINE_HEIGHT, VIEWPORT, at(0, 0.0), 1), 0..1);
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn a_partly_visible_row_counts_as_visible() {
    let visible = |height, scroll| visible_lines(LINE_HEIGHT, height, scroll, 1000);
    assert_eq!(visible(VIEWPORT + 1.0, at(0, 0.0)), 0..61);
    // Half of line 10 is above the viewport and half of line 70 is below it.
    assert_eq!(visible(VIEWPORT, at(10, 10.0)), 10..71);
    // The bottom edge falls exactly between two lines.
    assert_eq!(visible(VIEWPORT - 10.0, at(10, 10.0)), 10..70);
    assert!(visible(0.0, at(10, 0.0)).is_empty());
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn display_columns_of_plain_and_wide_characters() {
    assert_eq!(display_column("abc", 0, TAB), 0);
    assert_eq!(display_column("abc", 2, TAB), 2);
    assert_eq!(display_column("abc", 3, TAB), 3);
    for (text, width) in [("é", 1), ("中", 2), ("😀", 2)] {
        let line = format!("{text}x\n");
        assert_eq!(display_column(&line, 0, TAB), 0, "{text}");
        assert_eq!(display_column(&line, text.len(), TAB), width, "{text}");
        assert_eq!(
            display_column(&line, text.len() + 1, TAB),
            width + 1,
            "{text}"
        );
        // Inside the character counts as its start.
        assert_eq!(display_column(&line, 1, TAB), 0, "{text}");
    }
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn a_tab_runs_to_the_next_stop() {
    for (before, stop) in [("", 4), ("a", 4), ("ab", 4), ("abc", 4), ("abcd", 8)] {
        let line = format!("{before}\tx");
        assert_eq!(
            display_column(&line, before.len() + 1, TAB),
            stop,
            "tab after {before:?}"
        );
    }
    assert_eq!(display_column("中\tx", "中\t".len(), TAB), 4);
    assert_eq!(display_column("\t\tx", 2, TAB), 8);
    assert_eq!(display_column("a\tx", 2, 8), 8, "the tab width is used");
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn a_display_column_inside_a_wide_character_or_tab_gives_the_byte_before_it() {
    // Columns: a 0, 中 1 and 2, b 3, 😀 4 and 5, c 6.
    let line = "a中b😀c";
    for (column, byte) in [(0, 0), (1, 1), (2, 1), (3, 4), (4, 5), (5, 5), (6, 9)] {
        assert_eq!(byte_column(line, column, TAB), byte, "column {column}");
    }
    // Columns: a 0, tab 1 to 3, b 4.
    for (column, byte) in [(1, 1), (2, 1), (3, 1), (4, 2)] {
        assert_eq!(byte_column("a\tb", column, TAB), byte, "column {column}");
    }
    assert_eq!(byte_column("éx", 1, TAB), "é".len());
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn columns_stop_before_the_line_break() {
    for line in ["ab", "ab\n", "ab\r\n", "ab\r"] {
        assert_eq!(display_column(line, line.len(), TAB), 2, "{line:?}");
        assert_eq!(byte_column(line, 2, TAB), 2, "{line:?}");
        assert_eq!(byte_column(line, 99, TAB), 2, "{line:?}");
    }
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn a_selection_across_lf_lines_has_a_piece_on_each() {
    assert_eq!(
        pieces("one\ntwo\nthree", &[(1, 9)], 0..3),
        [
            piece(0, 1..4, None),
            piece(1, 0..4, None),
            piece(2, 0..1, Some(1)),
        ]
    );
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn a_selection_never_holds_half_a_crlf() {
    let text = "ab\r\ncd\r\n";
    // The whole CRLF.
    assert_eq!(
        pieces(text, &[(1, 5)], 0..3),
        [piece(0, 1..4, None), piece(1, 0..1, Some(1))]
    );
    // Ends before the CR, then between the CR and the LF.
    assert_eq!(pieces(text, &[(0, 2)], 0..3), [piece(0, 0..2, Some(2))]);
    assert_eq!(pieces(text, &[(0, 3)], 0..3), [piece(0, 0..2, Some(2))]);
    // Starts between the CR and the LF.
    assert_eq!(
        pieces(text, &[(3, 5)], 0..3),
        [piece(0, 2..4, None), piece(1, 0..1, Some(1))]
    );
    // A cursor between them.
    assert_eq!(pieces(text, &[(3, 3)], 0..3), [piece(0, 2..2, Some(2))]);
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn a_selection_can_end_on_the_empty_last_line() {
    assert_eq!(
        pieces("ab\ncd\n", &[(3, 6)], 0..3),
        [piece(1, 0..3, None), piece(2, 0..0, Some(0))]
    );
    assert_eq!(pieces("ab\n", &[(3, 3)], 0..2), [piece(1, 0..0, Some(0))]);
    assert_eq!(pieces("", &[(0, 0)], 0..1), [piece(0, 0..0, Some(0))]);
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn a_backwards_selection_has_its_cursor_at_its_start() {
    assert_eq!(
        pieces("one\ntwo\nthree", &[(9, 1)], 0..3),
        [
            piece(0, 1..4, Some(1)),
            piece(1, 0..4, None),
            piece(2, 0..1, None),
        ]
    );
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn several_selections_on_one_line_and_over_several() {
    assert_eq!(
        pieces("one two three", &[(0, 3), (4, 7), (13, 8)], 0..1),
        [
            piece(0, 0..3, Some(3)),
            piece(0, 4..7, Some(7)),
            piece(0, 8..13, Some(8)),
        ]
    );
    assert_eq!(
        pieces("one\ntwo\nthree", &[(0, 1), (2, 5), (6, 6), (7, 10)], 0..3),
        [
            piece(0, 0..1, Some(1)),
            piece(0, 2..4, None),
            piece(1, 0..1, Some(1)),
            piece(1, 2..2, Some(2)),
            piece(1, 3..4, None),
            piece(2, 0..2, Some(2)),
        ]
    );
}

#[test]
#[ignore = "T-204: not implemented yet"]
fn only_the_visible_part_of_a_selection_has_pieces() {
    let text = "one\ntwo\nthree\nfour";
    // Wholly above, wholly below, and both.
    assert_eq!(pieces(text, &[(0, 2)], 1..3), []);
    assert_eq!(pieces(text, &[(15, 17)], 1..3), []);
    assert_eq!(pieces(text, &[(0, 2), (15, 17)], 1..3), []);
    // Starts above and ends below.
    assert_eq!(
        pieces(text, &[(0, 17)], 1..3),
        [piece(1, 0..4, None), piece(2, 0..6, None)]
    );
    // An end at the start of the first visible line, and a cursor at the
    // start of the first line below.
    assert_eq!(pieces(text, &[(0, 4)], 1..3), [piece(1, 0..0, Some(0))]);
    assert_eq!(pieces(text, &[(14, 14)], 1..3), []);
    assert_eq!(pieces(text, &[(4, 5)], 2..2), []);
}
