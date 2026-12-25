//! T-215 acceptance test: the width of the line numbers, on every platform.

use helm_ui::layout::number_digits;

#[test]
#[ignore = "T-215: not implemented yet"]
fn the_column_is_as_wide_as_the_last_number_and_at_least_two_digits() {
    for (lines, digits) in [
        (1, 2),
        (9, 2),
        (10, 2),
        (99, 2),
        (100, 3),
        (9_999, 4),
        (10_000, 5),
    ] {
        assert_eq!(number_digits(lines), digits, "{lines} lines");
    }
}
