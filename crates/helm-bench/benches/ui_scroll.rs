//! Benchmark for `helm-ui`'s scrolling (T-206), gated by the `bench` CI job
//! against `budgets.toml`. The scroll position has no GPUI type, so it runs on
//! Linux too. T-213 measures the time of a whole frame (NF-2).

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use helm_editor::{Selection, Selections};
use helm_project::fixture::{LINES_10K, lines_10k};
use helm_text::{Buffer, TextBuffer};
use helm_ui::layout::{
    LINE_HEIGHT, ScrollPosition, TAB_WIDTH, display_column, selection_pieces, visible_lines,
};

/// A viewport of 60 lines.
const VIEWPORT_HEIGHT: f32 = 60.0 * LINE_HEIGHT;

/// How many deltas one iteration applies.
const DELTAS: usize = 1000;

/// One trackpad delta, in points. All of them together cross 62 lines.
const DELTA: f32 = 1.25;

fn ui_scroll(c: &mut Criterion) {
    let buffer = Buffer::from(lines_10k().as_str());
    let len_lines = buffer.len_lines();
    let start = ScrollPosition {
        line: LINES_10K / 2,
        offset: 0.0,
    };
    let cursor = buffer.line_to_byte(start.line).expect("line in range");
    let selections = Selections::single(Selection::cursor(cursor));

    let mut group = c.benchmark_group("ui_scroll");
    // Each delta gets the layout a frame does, over every visible line.
    group.bench_function("scroll_10k_by_pixels", |b| {
        b.iter(|| {
            let mut scroll = start;
            for _ in 0..DELTAS {
                scroll =
                    scroll.scroll_by(black_box(DELTA), LINE_HEIGHT, VIEWPORT_HEIGHT, len_lines);
                let visible = visible_lines(LINE_HEIGHT, VIEWPORT_HEIGHT, scroll, len_lines);
                for line in visible.clone() {
                    let text = buffer.line(line).expect("line in range");
                    black_box(display_column(&text, text.len(), TAB_WIDTH));
                }
                black_box(
                    selection_pieces(&buffer, &selections, visible)
                        .expect("the cursor is in the text"),
                );
            }
            scroll
        })
    });
    group.finish();
}

criterion_group!(benches, ui_scroll);
criterion_main!(benches);
