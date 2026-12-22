//! Benchmarks for `helm-ui`'s layout, which runs on every frame, gated by
//! the `bench` CI job against `budgets.toml`. The layout has no GPUI type,
//! so they run on Linux too. T-213 measures shaping and painting (NF-2).

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use helm_editor::{Selection, Selections};
use helm_project::fixture::{LINES_10K, lines_10k};
use helm_text::{Buffer, TextBuffer};
use helm_ui::layout::{
    LINE_HEIGHT, ScrollPosition, TAB_WIDTH, display_column, selection_pieces, visible_lines,
};

/// Number of cursors spread through the text.
const CURSORS: usize = 1000;

/// A viewport of 60 lines.
const VIEWPORT_HEIGHT: f32 = 60.0 * LINE_HEIGHT;

/// The middle of the text.
const SCROLL: ScrollPosition = ScrollPosition {
    line: LINES_10K / 2,
    offset: 0.0,
};

fn ui_layout(c: &mut Criterion) {
    let buffer = Buffer::from(lines_10k().as_str());
    let visible = || {
        visible_lines(
            LINE_HEIGHT,
            VIEWPORT_HEIGHT,
            black_box(SCROLL),
            buffer.len_lines(),
        )
    };
    assert_eq!(visible().len(), 60);

    let mut group = c.benchmark_group("ui_layout");

    group.bench_function("visible_lines_10k", |b| {
        b.iter(|| {
            for line in visible() {
                let text = buffer.line(line).expect("line in range");
                black_box(display_column(&text, text.len(), TAB_WIDTH));
            }
        })
    });

    let cursors = (0..CURSORS)
        .map(|i| {
            let line = i * LINES_10K / CURSORS;
            Selection::cursor(buffer.line_to_byte(line).expect("line in range"))
        })
        .collect();
    let selections = Selections::new(cursors, 0).expect("non-empty, primary in range");
    group.bench_function("selections_1000_cursors_10k", |b| {
        b.iter(|| {
            selection_pieces(&buffer, black_box(&selections), visible())
                .expect("cursors are in the text")
        })
    });

    group.finish();
}

criterion_group!(benches, ui_layout);
criterion_main!(benches);
