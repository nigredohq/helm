//! T-206 acceptance tests: the scroll position, on every platform.

use helm_ui::layout::ScrollPosition;

const LINE_HEIGHT: f32 = 20.0;
/// Sixty whole lines.
const VIEWPORT: f32 = 1200.0;
const LINES: usize = 10_001;
/// The top line when the last line is at the bottom of the viewport.
const LAST_TOP: usize = LINES - 60;

fn at(line: usize, offset: f32) -> ScrollPosition {
    ScrollPosition { line, offset }
}

fn by(from: ScrollPosition, delta: f32) -> ScrollPosition {
    from.scroll_by(delta, LINE_HEIGHT, VIEWPORT, LINES)
}

fn show(from: ScrollPosition, line: usize) -> ScrollPosition {
    from.show_line(line, LINE_HEIGHT, VIEWPORT, LINES)
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn deltas_move_the_line_and_the_offset() {
    assert_eq!(by(at(0, 0.0), 5.0), at(0, 5.0));
    assert_eq!(by(at(0, 5.0), 15.0), at(1, 0.0));
    assert_eq!(by(at(10, 5.0), 50.0), at(12, 15.0));
    assert_eq!(by(at(12, 15.0), -50.0), at(10, 5.0));
    assert_eq!(by(at(10, 5.0), -10.0), at(9, 15.0));
    assert_eq!(by(at(10, 5.0), 0.0), at(10, 5.0));
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn deltas_smaller_than_a_pixel_add_up() {
    let mut scroll = at(3, 0.0);
    for _ in 0..100 {
        scroll = by(scroll, 0.25);
    }
    assert_eq!(scroll, at(4, 5.0));
    for _ in 0..100 {
        scroll = by(scroll, -0.25);
    }
    assert_eq!(scroll, at(3, 0.0));
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn the_offset_stays_below_the_line_height() {
    // Too small to change an f32 offset of 20, so it must not round to one.
    let scroll = by(at(5, 0.0), -1e-9);
    assert!((0.0..LINE_HEIGHT).contains(&scroll.offset), "{scroll:?}");
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn the_first_line_stops_at_the_top() {
    assert_eq!(by(at(0, 5.0), -6.0), at(0, 0.0));
    assert_eq!(by(at(50, 0.0), -1e6), at(0, 0.0));
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn the_last_line_stops_at_the_bottom() {
    assert_eq!(by(at(LAST_TOP - 1, 15.0), 6.0), at(LAST_TOP, 0.0));
    assert_eq!(by(at(0, 0.0), 1e9), at(LAST_TOP, 0.0));
    // Half a line more viewport shows half a line more.
    let taller = at(0, 0.0).scroll_by(1e9, LINE_HEIGHT, VIEWPORT + 10.0, LINES);
    assert_eq!(taller, at(LAST_TOP - 1, 10.0));
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn a_text_no_taller_than_the_viewport_never_scrolls() {
    for lines in [1, 3, 60] {
        for delta in [-50.0, 0.5, 1e6] {
            let scroll = at(0, 0.0).scroll_by(delta, LINE_HEIGHT, VIEWPORT, lines);
            assert_eq!(scroll, at(0, 0.0), "{lines} lines by {delta}");
        }
    }
}

/// A resize applies the stops with the new height and nothing else.
#[test]
#[ignore = "T-206: not implemented yet"]
fn a_resize_keeps_the_top_line() {
    for height in [100.0, 777.0, 3000.0] {
        let scroll = at(500, 7.5).scroll_by(0.0, LINE_HEIGHT, height, LINES);
        assert_eq!(scroll, at(500, 7.5), "{height} points high");
    }
    // At the end of the text a taller viewport has to show more above.
    let end = at(LAST_TOP, 0.0).scroll_by(0.0, LINE_HEIGHT, VIEWPORT + 40.0, LINES);
    assert_eq!(end, at(LAST_TOP - 2, 0.0));
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn a_line_inside_the_viewport_does_not_scroll() {
    for line in [100, 101, 130, 158, 159] {
        assert_eq!(show(at(100, 0.0), line), at(100, 0.0), "line {line}");
    }
    assert_eq!(show(at(100, 5.0), 101), at(100, 5.0));
    assert_eq!(show(at(100, 5.0), 159), at(100, 5.0));
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn a_line_above_goes_one_line_below_the_top() {
    assert_eq!(show(at(100, 0.0), 99), at(98, 0.0));
    assert_eq!(show(at(100, 0.0), 40), at(39, 0.0));
    assert_eq!(show(at(100, 0.0), 0), at(0, 0.0), "no line above the first");
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn a_line_below_goes_one_line_above_the_bottom() {
    assert_eq!(show(at(100, 0.0), 160), at(102, 0.0));
    assert_eq!(show(at(100, 0.0), 500), at(442, 0.0));
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn a_line_cut_off_by_an_edge_counts_as_outside() {
    assert_eq!(show(at(100, 5.0), 100), at(99, 0.0));
    assert_eq!(show(at(100, 5.0), 160), at(102, 0.0));
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn the_empty_last_line_shows_at_the_bottom() {
    assert_eq!(show(at(0, 0.0), LINES - 1), at(LAST_TOP, 0.0));
    assert_eq!(show(at(LAST_TOP, 0.0), LINES - 1), at(LAST_TOP, 0.0));
}

#[test]
#[ignore = "T-206: not implemented yet"]
fn a_viewport_too_short_for_the_margin_still_shows_the_line() {
    let show = |from: ScrollPosition, height| from.show_line(50, LINE_HEIGHT, height, LINES);
    // Two lines high: ten points above the line and ten below.
    assert_eq!(show(at(0, 0.0), 40.0), at(49, 10.0));
    assert_eq!(show(at(90, 0.0), 40.0), at(49, 10.0));
    // Less than a line high: showing it again changes nothing.
    assert_eq!(show(at(0, 0.0), 15.0), at(50, 0.0));
    assert_eq!(show(at(50, 0.0), 15.0), at(50, 0.0));
}
