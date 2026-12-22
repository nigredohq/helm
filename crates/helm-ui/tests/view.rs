#![cfg(target_os = "macos")]
//! T-204 acceptance tests: what the editor view reads and shapes, under
//! GPUI's test support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui::{Entity, TestAppContext, VisualTestContext};
use helm_editor::{Selection, Selections};
use helm_project::fixture::lines_10k;
use helm_text::{
    Buffer, BufferId, BufferSet, Edit, Point, Snapshot, TextBuffer, TextError, Transaction,
    Utf16Point, Version,
};
use helm_ui::layout::{LINE_HEIGHT, ScrollPosition};
use helm_ui::test_support::EditorView;

/// What a view read since the last [`Reads::take`].
#[derive(Clone, Default)]
struct Reads(Rc<RefCell<ReadLog>>);

#[derive(Default)]
struct ReadLog {
    /// Lines read with `line`.
    lines: Vec<usize>,
    /// Byte ranges read with `slice`.
    slices: Vec<Range<usize>>,
}

impl Reads {
    fn take(&self) -> ReadLog {
        self.0.take()
    }
}

/// A snapshot that records which text is read from it. The view knows its
/// buffer only as a `TextBuffer`, so it can't call `to_string` on it.
struct Counting {
    inner: Snapshot,
    reads: Reads,
}

impl TextBuffer for Counting {
    fn line(&self, line: usize) -> Result<String, TextError> {
        self.reads.0.borrow_mut().lines.push(line);
        self.inner.line(line)
    }
    fn slice(&self, range: Range<usize>) -> Result<String, TextError> {
        self.reads.0.borrow_mut().slices.push(range.clone());
        self.inner.slice(range)
    }
    fn chunk_at(&self, byte: usize) -> Result<(&str, usize), TextError> {
        self.inner.chunk_at(byte)
    }
    fn len_bytes(&self) -> usize {
        self.inner.len_bytes()
    }
    fn len_chars(&self) -> usize {
        self.inner.len_chars()
    }
    fn len_utf16(&self) -> usize {
        self.inner.len_utf16()
    }
    fn len_lines(&self) -> usize {
        self.inner.len_lines()
    }
    fn byte_to_char(&self, byte: usize) -> Result<usize, TextError> {
        self.inner.byte_to_char(byte)
    }
    fn char_to_byte(&self, char: usize) -> Result<usize, TextError> {
        self.inner.char_to_byte(char)
    }
    fn byte_to_utf16(&self, byte: usize) -> Result<usize, TextError> {
        self.inner.byte_to_utf16(byte)
    }
    fn utf16_to_byte(&self, utf16: usize) -> Result<usize, TextError> {
        self.inner.utf16_to_byte(utf16)
    }
    fn byte_to_line(&self, byte: usize) -> Result<usize, TextError> {
        self.inner.byte_to_line(byte)
    }
    fn line_to_byte(&self, line: usize) -> Result<usize, TextError> {
        self.inner.line_to_byte(line)
    }
    fn byte_to_point(&self, byte: usize) -> Result<Point, TextError> {
        self.inner.byte_to_point(byte)
    }
    fn point_to_byte(&self, point: Point) -> Result<usize, TextError> {
        self.inner.point_to_byte(point)
    }
    fn byte_to_utf16_point(&self, byte: usize) -> Result<Utf16Point, TextError> {
        self.inner.byte_to_utf16_point(byte)
    }
    fn utf16_point_to_byte(&self, point: Utf16Point) -> Result<usize, TextError> {
        self.inner.utf16_point_to_byte(point)
    }
}

/// The fixture in a set, with a view of it scrolled to [`TOP`].
struct Fixture<'a> {
    set: BufferSet,
    id: BufferId,
    reads: Reads,
    view: Entity<EditorView<Counting>>,
    cx: &'a mut VisualTestContext,
}

/// The first visible line in every test, in the middle of the fixture.
const TOP: usize = 5000;

fn counting(set: &BufferSet, id: BufferId, reads: &Reads) -> (Counting, Version) {
    let inner = set.snapshot(id).expect("the buffer is in the set");
    let version = inner.version();
    let reads = reads.clone();
    (Counting { inner, reads }, version)
}

/// Opens the view on the fixture with a cursor on line `TOP` and a selection
/// over the two lines after it, and forgets the reads made so far.
fn open(cx: &mut TestAppContext) -> Fixture<'_> {
    let mut set = BufferSet::new();
    let id = set.add(Buffer::from(lines_10k().as_str()));
    let reads = Reads::default();
    let (buffer, version) = counting(&set, id, &reads);
    let selections = selections(&set, id);
    let (view, cx) = cx.add_window_view(|_, _| EditorView::new(buffer, version, selections));
    cx.run_until_parked();
    reads.take();
    view.update(cx, |view, cx| {
        view.take_shaped_lines();
        view.set_scroll(scroll_to(TOP), cx);
    });
    cx.run_until_parked();
    Fixture {
        set,
        id,
        reads,
        view,
        cx,
    }
}

fn selections(set: &BufferSet, id: BufferId) -> Selections {
    let buffer = set.get(id).expect("the buffer is in the set");
    let start = |line| buffer.line_to_byte(line).expect("line in range");
    let all = vec![
        Selection::cursor(start(TOP) + 4),
        Selection::new(start(TOP + 1), start(TOP + 3)),
    ];
    Selections::new(all, 0).expect("two selections")
}

fn scroll_to(line: usize) -> ScrollPosition {
    ScrollPosition { line, offset: 0.0 }
}

impl Fixture<'_> {
    /// The visible lines when `top` is the first.
    fn visible(&mut self, top: usize) -> Range<usize> {
        let height = self.cx.update(|window, _| window.viewport_size().height);
        top..top + (f32::from(height) / LINE_HEIGHT).ceil() as usize
    }

    fn take_shaped(&mut self) -> Vec<usize> {
        let mut lines = self
            .view
            .update(self.cx, |view, _| view.take_shaped_lines());
        lines.sort_unstable();
        lines
    }
}

/// Checks that `lines` holds every line of `visible`, none twice, and at most
/// one line above and one below.
fn assert_visible_only(lines: &[usize], visible: &Range<usize>, what: &str) {
    let mut sorted = lines.to_vec();
    sorted.sort_unstable();
    let len = sorted.len();
    sorted.dedup();
    assert_eq!(sorted.len(), len, "{what} a line twice: {lines:?}");
    assert!(
        visible.clone().all(|line| sorted.contains(&line)),
        "{what} not every line of {visible:?}: {lines:?}"
    );
    assert!(
        sorted
            .iter()
            .all(|line| (visible.start - 1..visible.end + 1).contains(line)),
        "{what} a line far from {visible:?}: {lines:?}"
    );
}

#[gpui::test]
#[ignore = "T-204: not implemented yet"]
fn drawing_reads_and_shapes_only_the_visible_lines(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let visible = f.visible(TOP);
    let shaped = f.take_shaped();
    assert_visible_only(&shaped, &visible, "shaped");
    let reads = f.reads.take();
    assert_visible_only(&reads.lines, &visible, "read");
}

#[gpui::test]
#[ignore = "T-204: not implemented yet"]
fn drawing_again_with_no_change_shapes_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.take_shaped();
    f.reads.take();
    f.view.update(f.cx, |_, cx| cx.notify());
    f.cx.run_until_parked();
    assert!(f.take_shaped().is_empty());
    assert!(f.reads.take().lines.is_empty(), "read unchanged lines");
}

#[gpui::test]
#[ignore = "T-204: not implemented yet"]
fn an_edit_on_one_visible_line_shapes_that_line_only(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.take_shaped();
    let edited = TOP + 7;
    let at = f.set.get(f.id).unwrap().line_to_byte(edited).unwrap();
    let mut transaction = Transaction::new();
    transaction.push(Edit::insert(f.id, at, "x"));
    f.set.apply(transaction).expect("the edit is valid");

    let (buffer, version) = counting(&f.set, f.id, &f.reads);
    let selections = selections(&f.set, f.id);
    f.view.update(f.cx, |view, cx| {
        view.set_buffer(buffer, version, selections, cx);
    });
    f.cx.run_until_parked();
    assert_eq!(f.take_shaped(), [edited]);
}

#[gpui::test]
#[ignore = "T-204: not implemented yet"]
fn scrolling_shapes_only_lines_that_come_into_view(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.take_shaped();
    let before = f.visible(TOP);
    f.view
        .update(f.cx, |view, cx| view.set_scroll(scroll_to(TOP + 1), cx));
    f.cx.run_until_parked();
    let shaped = f.take_shaped();
    assert!(
        shaped.iter().all(|line| !before.contains(line)),
        "lines already shaped were shaped again: {shaped:?}"
    );
    assert!(shaped.len() <= 2, "one line came into view: {shaped:?}");
}

#[gpui::test]
#[ignore = "T-204: not implemented yet"]
fn drawing_never_copies_the_whole_text(cx: &mut TestAppContext) {
    let f = open(cx);
    let reads = f.reads.take();
    let len = f.set.get(f.id).unwrap().len_bytes();
    let sliced: usize = reads.slices.iter().map(|range| range.len()).sum();
    // The visible lines are under 1% of the text.
    assert!(sliced < len / 50, "sliced {sliced} of {len} bytes");
}
