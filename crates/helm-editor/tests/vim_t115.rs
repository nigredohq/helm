//! T-115's tests: a bracket object with no pair around the cursor takes the
//! pair after it, as Vim 9.1 does, within T-114's 1 MiB window.
//!
//! Every row that ends in normal mode with one cursor, and every visual row
//! with one selection, was run through Vim 9.1 (`vim -u NONE -N -i NONE -n`,
//! `binary`, `noeol`, keys fed with `feedkeys(..., "xt")`), and the expected
//! text, cursor and selection are Vim's, except where a comment says
//! otherwise. Markers and key notation are as in `vim_harness`.

mod vim_harness;

use vim_harness::{Vim, table};

/// How far a bracket object reads each way from where its scan starts.
const MIB: usize = 1 << 20;

/// Checks each row: start, keys, then the visual selection Vim 9.1 leaves.
fn visual_table(rows: &[(&str, &str, &str)]) {
    for &(start, keys, expected) in rows {
        let mut v = Vim::new(start);
        v.keys(keys);
        assert_eq!(v.show(), expected, "{start:?} then {keys:?}");
    }
}

#[test]
fn a_bracket_object_takes_the_pair_after_the_cursor() {
    table(&[
        ("a |b (c) d", "di(", "a b (|) d"),
        ("a |b (c) d", "da(", "a b | d"),
        ("a |b (c) d", "dib", "a b (|) d"),
        ("a |b (c) d", "dab", "a b | d"),
        ("a |b (c) d", "ci(X<esc>", "a b (|X) d"),
        ("a |b [c] d", "di[", "a b [|] d"),
        ("a |b [c] d", "da]", "a b | d"),
        ("a |b {c} d", "di{", "a b {|} d"),
        ("a |b {c} d", "daB", "a b | d"),
        ("a |b <c> d", "di<lt>", "a b <|> d"),
        ("a |b <c> d", "da>", "a b | d"),
        // The first pair after the cursor, even when another follows.
        ("|x (a) y (b)", "da(", "x | y (b)"),
        // The outer pair of two nested ones.
        ("|a ((b) c) d", "di(", "a (|) d"),
        ("|a ((b) c) d", "da(", "a | d"),
        // A pair across lines.
        ("|a (b\nc) d", "di(", "a (|) d"),
    ]);
}

#[test]
fn the_pair_after_the_cursor_may_be_on_a_later_line() {
    table(&[
        ("|a\nb (c) d", "di(", "a\nb (|) d"),
        ("|a\n\n\nb (c) d", "da(", "a\n\n\nb | d"),
        // The block rule still holds: `i{` on a block of lines is linewise.
        ("|a {\n  x\n} b", "di{", "a {\n|} b"),
        ("|a {\n  x\n} b", "da{", "a | b"),
        ("|a\n{\n  x\n}", "di{", "a\n{\n|}"),
        ("|a\n{\n  x\n}", "ci{X<esc>", "a\n{\n|X\n}"),
    ]);
}

#[test]
fn the_look_forward_counts_from_after_the_cursors_char() {
    table(&[
        // A cursor on an unmatched `)` looks past it.
        ("a b|) (c)", "di(", "a b) (|)"),
        // A bracket of another kind doesn't count.
        ("a |b ] (c)", "di(", "a b ] (|)"),
        // A `)` after the pair doesn't matter.
        ("a |b (c))", "di(", "a b (|))"),
        ("|a (b) c) (d)", "di(", "a (|) c) (d)"),
        // A `)` first takes the count to -1, so the pair is the first `(`
        // that brings it back up to 1.
        ("| )((b)a", "di(", " )((|)a"),
    ]);
}

#[test]
fn a_bracket_object_finds_nothing_where_vim_finds_nothing() {
    table(&[
        // Pairs only before the cursor.
        ("a (b) |c d", "di(", "a (b) |c d"),
        ("a (b) |c\nd", "da(", "a (b) |c\nd"),
        // A `)` after the cursor puts the pair after it out of reach.
        ("|a b) (c) d", "di(", "|a b) (c) d"),
        ("|a\nb)\n(c)", "di(", "|a\nb)\n(c)"),
        ("(a) |b ) (c)", "di(", "(a) |b ) (c)"),
        // An unmatched `(` before the cursor: no look forward.
        ("( |a (b) c", "di(", "( |a (b) c"),
        // The first `(` after the cursor has no `)`: no later pair either.
        ("|a (b (c) d", "di(", "|a (b (c) d"),
        ("a |b ((c)", "di(", "a |b ((c)"),
        // Quotes don't hide brackets, here as around the cursor.
        ("|a \"(\" (b)", "di(", "|a \"(\" (b)"),
        ("|a \")\" (b)", "di(", "|a \")\" (b)"),
    ]);
}

#[test]
fn a_count_takes_the_first_pair_that_deep_after_the_cursor() {
    table(&[
        ("|a ((b) c) d", "d2i(", "a ((|) c) d"),
        ("|a ((b) c) d", "2di(", "a ((|) c) d"),
        ("|a ((b) c) d", "d2a(", "a (| c) d"),
        ("|a (((b))) d", "d3i(", "a (((|))) d"),
        ("|a (((b))) d", "d4i(", "|a (((b))) d"),
        ("|a (b) (c) d", "d2i(", "|a (b) (c) d"),
        // The first pair one level in, past a pair with none inside it.
        ("|a (b) ((c)) d", "d2i(", "a (b) ((|)) d"),
        ("|a (x) (y(b)) d", "d2i(", "a (x) (y(|)) d"),
        ("|a ((b) (c)) d", "d2i(", "a ((|) (c)) d"),
        ("|a ((b) c) (d) e", "d3i(", "|a ((b) c) (d) e"),
        // One pair around the cursor and a count of 2: no look forward.
        ("(|a ((b) c) d)", "d2i(", "(|a ((b) c) d)"),
        ("(x) |a ((b) c) d", "d2i(", "(x) a ((|) c) d"),
    ]);
}

#[test]
fn y_takes_the_pair_after_the_cursor() {
    table(&[
        ("a |b (c) d", "yi(P", "a b (|cc) d"),
        ("a |b (c) d", "ya(P", "a b (c|)(c) d"),
    ]);
}

#[test]
fn dot_repeats_the_look_forward_from_the_new_cursor() {
    table(&[
        ("|x (a) y (b)", "da(.", "x  y| "),
        ("|x (a) y (b) z (c)", "da(..", "x  y  z| "),
        ("|x (a) y (b)", "di(w.", "x () y (|)"),
        // The cursor is now inside `()`, which encloses it.
        ("|x (a) y (b)", "di(.", "x (|) y (b)"),
        // A count replaces the count, and `d3a(` finds nothing.
        ("|x (a) y (b)", "da(3.", "x | y (b)"),
        ("|x (a) y (b) (c)", "di(ww2.", "x () y |(b) (c)"),
    ]);
}

#[test]
fn a_visual_bracket_object_from_one_char_takes_the_pair_after_it() {
    visual_table(&[
        ("a |b (c) d", "vi(", "a b (^c|) d"),
        ("a |b (c) d", "va(", "a b ^(c)| d"),
        ("|a ((b) c) d", "v2a(", "a (^(b)| c) d"),
        ("|a ((b) c) d", "v2i(", "a ((^b|) c) d"),
        ("|a (b) c", "v2a(", "^a| (b) c"),
        ("|a b\n(c)", "vla(", "a b\n^(c)|"),
        ("|a b\n(c)", "vli(", "a b\n(^c|)"),
        // An empty inside finds nothing, so the selection stays.
        ("|a () b", "vi(", "^a| () b"),
        ("|a () b", "va(", "a ^()| b"),
    ]);
    table(&[
        ("a |b (c) d", "vi(d", "a b (|) d"),
        ("a |b (c) d", "va(d", "a b | d"),
    ]);
}

#[test]
fn a_visual_bracket_object_with_no_pair_out_takes_the_pair_after_the_start() {
    visual_table(&[
        // No pair is out from `(a(bc)d)`, so the third `a(` takes the pair
        // after its first char, inside the selection. A fourth grows again.
        ("f(a(b|c)d)e", "va(a(a(", "f(a^(bc)|d)e"),
        ("f(a(b|c)d)e", "va(a(a(a(", "f^(a(bc)d)|e"),
        // `vi(i(` leaves `a(bc)d`, and `(a(bc)d)` is out from its start,
        // so the third `i(` finds nothing out from there and stays.
        ("f(a(b|c)d)e", "vi(i(i(", "f(^a(bc)d|)e"),
        ("f(a(b|c)d)e", "va(a(a(i(", "f(^a(bc)d|)e"),
        ("|a (b) c", "vla(", "a ^(b)| c"),
        ("|a (b) c", "vli(", "a (^b|) c"),
        ("|a (b) c", "vllla(", "a ^(b)| c"),
        ("|a ((b) cc) d", "v10la(", "a ^((b) cc)| d"),
        ("|a ((b) cc) d", "vl2i(", "a ((^b|) cc) d"),
        ("a|b (c) (d)", "v3la(", "ab ^(c)| (d)"),
        // An inside past the selection's end is taken.
        ("|a (bb) c", "v3li(", "a (^bb|) c"),
        // An inside of one char is taken, even within the selection.
        ("|a (b) c", "v4li(", "a (^b|) c"),
        // An inside of more than one char within the selection: `i`
        // doesn't move out from a pair after the start, so it stays.
        ("|a (bb) c", "v4li(", "^a (bb|) c"),
        ("|a (bb) c", "v5li(", "^a (bb)| c"),
        ("|a ((b) cc) d", "v10li(", "^a ((b) cc) |d"),
        // An outer pair encloses the pair after the start here, so these
        // rows fail if `i` moves out from that pair.
        ("|a ) ((bb)) c", "v7li(", "^a ) ((bb|)) c"),
        ("|a ) ((bb)) c", "v7la(", "a ) (^(bb)|) c"),
        // No pair that deep after the start.
        ("a|b (c) (d)", "vl2a(", "a^b |(c) (d)"),
        ("|a (b) c", "vlo2a(", "|a ^(b) c"),
    ]);
    table(&[
        ("f(a(b|c)d)e", "va(a(a(d", "f(a|d)e"),
        ("f(a(b|c)d)e", "vi(i(i(d", "f(|)e"),
    ]);
}

#[test]
fn each_cursor_looks_forward_on_its_own() {
    // Vim has one cursor. Each row's cursors each do what one Vim cursor
    // at their place does.
    table(&[
        ("|x (a) |y (b)", "di(", "x (|) y (|)"),
        ("(|a) |b (c)", "di(", "(|) b (|)"),
        ("|x (a) |y (b)", "da(", "x | y| "),
    ]);
    // Two cursors before the same pair delete it once and become one.
    let mut v = Vim::new("|a |b (c) d");
    v.keys("di(");
    assert_eq!(v.show(), "a b (|) d");
}

#[test]
fn the_pair_after_the_cursor_must_end_inside_the_window() {
    // The cursor at offset 0, so the window ends at 1 MiB. `)` at the
    // window's last byte: inside.
    let text = format!("|a{}(b)", "x".repeat(MIB - 4));
    let mut v = Vim::new(&text);
    v.keys("di(");
    assert_eq!(v.text().len(), MIB - 1);
    // `)` one byte further, at the window's end: no pair, though `(` is
    // inside. Vim 9.1 reads the whole text and deletes `b` in this row and
    // the next.
    let text = format!("|a{}(b)", "x".repeat(MIB - 3));
    let mut v = Vim::new(&text);
    v.keys("di(");
    assert_eq!(v.text().len(), MIB + 1);
    // Both brackets past the window's end.
    let text = format!("|a{}(b)", "x".repeat(MIB));
    let mut v = Vim::new(&text);
    v.keys("di(");
    assert_eq!(v.text().len(), MIB + 4);
}

#[test]
fn a_count_after_the_cursor_shares_the_window() {
    // The inner pair ends on the window's last byte and the outer `)` is
    // at its end. `d2i(` takes the inner pair, which needs no outer `)`,
    // as in Vim 9.1, and `di(` finds no pair, where Vim empties the outer
    // pair and leaves `a ()`.
    let text = format!("|a ({}(b))", "x".repeat(MIB - 6));
    let mut v = Vim::new(&text);
    v.keys("di(");
    assert_eq!(v.text().len(), MIB + 1);
    v.keys("d2i(");
    assert_eq!(v.text().len(), MIB);
    // The inner `)` at the window's end: no pair for `d2i(`. Vim deletes
    // `b`.
    let text = format!("|a ({}(b))", "x".repeat(MIB - 5));
    let mut v = Vim::new(&text);
    v.keys("d2i(");
    assert_eq!(v.text().len(), MIB + 2);
}

#[test]
fn a_char_across_the_windows_end_hides_the_closing_bracket_after_it() {
    // The window ends inside `é` or `中`, and `)` comes right after it.
    // Vim 9.1 empties the pair and leaves `a()`.
    for wide in ["é", "中"] {
        let text = format!("|a({}{wide})", "x".repeat(MIB - 3));
        let mut v = Vim::new(&text);
        v.keys("di(");
        assert_eq!(v.text().len(), MIB + wide.len(), "{wide}");
    }
    // A pair that fits stays a pair.
    let text = format!("|a({}é)", "x".repeat(MIB - 5));
    let mut v = Vim::new(&text);
    v.keys("di(");
    assert_eq!(v.text(), "a()");
}

#[test]
fn an_opening_bracket_past_the_window_doesnt_stop_the_look_forward() {
    // Helm's rule where Vim differs, as `vim.rs` lists: the scan back stops
    // 1 MiB before the cursor, so Helm doesn't see the `(` at offset 0 and
    // takes `(b)`. Vim 9.1 empties the outer pair in the first row and
    // finds nothing in the second.
    for close in [")", ""] {
        let text = format!("({}|a (b){close}", "x".repeat(MIB));
        let mut v = Vim::new(&text);
        v.keys("di(");
        assert_eq!(v.text().len(), MIB + 5 + close.len(), "{close:?}");
        assert!(v.text().ends_with(&format!("a (){close}")), "{close:?}");
    }
    // The same from a visual selection's start. Vim finds no pair, keeps
    // the selection, and `d` deletes `a `.
    let text = format!("({}|a (b)", "x".repeat(MIB));
    let mut v = Vim::new(&text);
    v.keys("vla(d");
    assert_eq!(v.text().len(), MIB + 3);
}

#[test]
fn a_bracket_object_on_an_empty_pair_after_the_cursor_finds_nothing() {
    // Helm's rule where Vim differs, as `vim.rs` lists: an empty `i` finds
    // nothing, so the cursor stays and `c` types where it is. Vim 9.1 moves
    // the cursor onto `)` and leaves `a (|) b`, and `ci(X<Esc>` leaves
    // `a (|X) b`.
    // So does a pair with only a line break inside: Vim leaves the cursor
    // on `)`, and `ci(X<Esc>` leaves `"a\n(\n|X)"`.
    table(&[
        ("|a () b", "di(", "|a () b"),
        ("|a () b", "ci(X<esc>", "|Xa () b"),
        ("|a () b", "da(", "a | b"),
        ("|a\n(\n)", "di(", "|a\n(\n)"),
        ("|a\n(\n)", "ci(X<esc>", "|Xa\n(\n)"),
    ]);
}

#[test]
fn an_a_bracket_object_across_lines_stays_charwise() {
    // Helm's rule where Vim differs, as `vim.rs` lists: Vim's `:help d`
    // exception makes this `da(` linewise and leaves `"a\n|c"`.
    table(&[("|a\n (\nb\n)\nc", "da(", "a\n| \nc")]);
}

#[test]
fn dot_repeats_a_change_that_found_nothing() {
    // Helm's rule where Vim differs, as `vim.rs` lists: the `da(` that
    // found nothing is the last change, and from `b` it takes `(c)`. In
    // Vim 9.1 `.` has no change to repeat and leaves `"a) |b (c)"`.
    table(&[("|a) b (c)", "da(W.", "a) b| ")]);
}
