//! The editor view's layout: which lines show, where a byte sits in a line,
//! and what each selection covers on each line (T-204), and how far the view
//! scrolls (T-206), and which byte and word the mouse is on (T-209).
//!
//! Nothing here names a GPUI type, so it builds and tests on every platform,
//! and `helm-bench` measures it. Every function works on the visible lines
//! or on one line. None reads the whole text.
//!
//! # Columns
//!
//! A byte column counts bytes from the start of a line. A display column
//! counts character cells: a tab runs to the next multiple of the tab width,
//! an East Asian wide character or an emoji takes two cells, a combining mark
//! takes none, and any other character takes one. Widths are per `char`, so
//! an emoji made of several joined together counts each of them. A line break
//! takes no cells.

use std::ops::Range;

use helm_editor::{Selection, Selections};
use helm_text::{TextBuffer, TextError};
use unicode_width::UnicodeWidthChar;

/// Height of one line in points, until settings bring fonts (ST-1).
pub const LINE_HEIGHT: f32 = 20.0;

/// Display columns between tab stops, until settings bring it (ST-1).
pub const TAB_WIDTH: usize = 4;

/// Where the view is scrolled to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollPosition {
    /// The line at the top of the viewport, from zero.
    pub line: usize,
    /// How many points of that line are above the viewport. At least zero
    /// and less than the line height.
    pub offset: f32,
}

impl ScrollPosition {
    /// This position moved `delta` points towards the end of the text, or
    /// towards its start when `delta` is negative (T-206).
    ///
    /// It stops with the first line at the top of the viewport and the last
    /// line at the bottom. A text shorter than the viewport stays at the top.
    /// Fractions of a point are kept, so small deltas add up. A `delta` of
    /// zero only applies the stops, as a resize or an edit needs.
    #[must_use]
    pub fn scroll_by(
        self,
        delta: f32,
        line_height: f32,
        viewport_height: f32,
        len_lines: usize,
    ) -> Self {
        // Distances from the start of the text are f64, which holds a fraction
        // of a point at any line.
        let height = f64::from(line_height);
        let end = len_lines as f64 * height - f64::from(viewport_height);
        let top = self.line as f64 * height + f64::from(self.offset) + f64::from(delta);
        let top = top.min(end).max(0.0);
        let offset = top % height;
        Self {
            line: ((top - offset) / height).round() as usize,
            // An offset just under the line height must not round up to it.
            offset: (offset as f32).min(line_height.next_down()),
        }
    }

    /// This position moved as little as puts `line` one line inside the edge
    /// it is past (T-206).
    ///
    /// A line that is all inside the viewport moves nothing. One an edge cuts
    /// off counts as outside. It stops where [`scroll_by`](Self::scroll_by)
    /// does. In a viewport with no room for a line on each side, `line` goes
    /// in the middle, and in one shorter than a line, at the top.
    #[must_use]
    pub fn show_line(
        self,
        line: usize,
        line_height: f32,
        viewport_height: f32,
        len_lines: usize,
    ) -> Self {
        // Where the line's top is in the viewport, and the lowest it can be
        // with all of the line showing.
        let y = (line as f64 - self.line as f64) as f32 * line_height - self.offset;
        let lowest = viewport_height - line_height;
        let margin = line_height.min(lowest / 2.0).max(0.0);
        let y = if y < 0.0 || lowest < 0.0 {
            margin
        } else if y > lowest {
            lowest - margin
        } else {
            return self;
        };
        let top = Self { line, offset: 0.0 };
        top.scroll_by(-y, line_height, viewport_height, len_lines)
    }
}

/// The part of one selection that is on one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionPiece {
    /// The line, from zero.
    pub line: usize,
    /// The selected byte columns of that line. The range takes in the line
    /// break when the selection runs past it. It never holds half a CRLF: an
    /// end between the CR and the LF counts as before the CR.
    pub range: Range<usize>,
    /// The cursor's byte column, if the selection's head is on this line.
    pub cursor: Option<usize>,
}

/// The lines with any part inside the viewport, for a text of `len_lines`
/// lines. Empty when the viewport has no height or `scroll` is past the text.
pub fn visible_lines(
    line_height: f32,
    viewport_height: f32,
    scroll: ScrollPosition,
    len_lines: usize,
) -> Range<usize> {
    let rows = if viewport_height > 0.0 {
        ((scroll.offset + viewport_height) / line_height).ceil() as usize
    } else {
        0
    };
    let first = scroll.line.min(len_lines);
    first..(first + rows).min(len_lines)
}

/// The display column where the character at byte column `byte` of `line`
/// starts.
///
/// `line` may end in a line break. A `byte` inside a character gives that
/// character's column, and one past the text gives the end of the text before
/// the line break.
pub fn display_column(line: &str, byte: usize, tab_width: usize) -> usize {
    let mut column = 0;
    for (start, char) in without_line_break(line).char_indices() {
        if start + char.len_utf8() > byte {
            break;
        }
        column += char_width(char, column, tab_width);
    }
    column
}

/// The byte column of the character that covers display column `column` of
/// `line`.
///
/// A column inside a tab or a wide character gives the byte where that
/// character starts. One past the text gives the end of the text before the
/// line break.
pub fn byte_column(line: &str, column: usize, tab_width: usize) -> usize {
    let text = without_line_break(line);
    let mut end = 0;
    for (start, char) in text.char_indices() {
        end += char_width(char, end, tab_width);
        if end > column {
            return start;
        }
    }
    text.len()
}

/// How many digits wide the column of line numbers is: as many as the last
/// line's number has, and at least two.
pub fn number_digits(len_lines: usize) -> usize {
    let last = len_lines.max(1);
    (last.ilog10() as usize + 1).max(2)
}

/// How the cursors and the selections are drawn (T-211).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorStyle {
    /// A bar at the head, for VS Code's keys and wherever Vim types.
    #[default]
    Bar,
    /// A block on the head's character, for Vim's normal mode.
    Block,
    /// A block on the character at the head's end of the selection. A Vim
    /// visual selection covers that character.
    Visual,
    /// The same block, and each selection as whole lines.
    VisualLine,
}

/// Where one cursor is drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawnCursor {
    pub line: usize,
    /// The byte columns of the character a block is on. Empty for a bar, and
    /// for a block on an empty line or a line break.
    pub range: Range<usize>,
}

/// Where the cursor of `selection` is drawn.
///
/// A normal-mode cursor at the end of a line's text, where a click can put
/// it, is drawn on the last character. Vim's next command moves it there.
///
/// Errors as [`TextBuffer::byte_to_line`] does if the head isn't in the text.
pub fn drawn_cursor(
    buffer: &impl TextBuffer,
    selection: &Selection,
    style: CursorStyle,
) -> Result<DrawnCursor, TextError> {
    let head = selection.head;
    let mut line = buffer.byte_to_line(head)?;
    let mut start = buffer.line_to_byte(line)?;
    if style == CursorStyle::Bar {
        let column = head - start;
        return Ok(DrawnCursor {
            line,
            range: column..column,
        });
    }
    let forward = style != CursorStyle::Block && selection.anchor < head;
    if forward && head == start {
        // The last character is the line break before the head.
        line -= 1;
        start = buffer.line_to_byte(line)?;
    }
    let text = buffer.line(line)?;
    let text = without_line_break(&text);
    let column = head - start;
    let before = if forward {
        column <= text.len()
    } else {
        style == CursorStyle::Block && column >= text.len()
    };
    Ok(DrawnCursor {
        line,
        range: block_range(text, column, before),
    })
}

/// The byte columns of the character a block is on: the one at byte column
/// `column` of `text`, or the one before it.
///
/// Not generic, so that `char_width` stays private to the crate. rustc exports
/// what a public generic function calls, and on Linux [`display_column`] then
/// calls it through a pointer, once for each character.
fn block_range(text: &str, column: usize, before: bool) -> Range<usize> {
    // A mark, such as an accent, is drawn on the character before it, and what
    // follows a zero-width joiner is drawn with what comes before it.
    let joined = |at: usize| {
        let next = text[at..].chars().next();
        let zero_width = |char| char_width(char, 0, TAB_WIDTH) == 0;
        at > 0 && (next.is_some_and(zero_width) || text[..at].ends_with('\u{200d}'))
    };
    let previous = |at: usize| {
        let char = text[..at].chars().next_back();
        at - char.map_or(0, char::len_utf8)
    };
    let next = |at: usize| {
        let char = text[at..].chars().next();
        at + char.map_or(0, char::len_utf8)
    };
    let mut at = column.min(text.len());
    if before {
        at = previous(at);
    }
    while at < text.len() && joined(at) {
        at = previous(at);
    }
    let mut end = next(at);
    while end < text.len() && joined(end) {
        end = next(end);
    }
    at..end
}

/// The cursors drawn on the lines in `visible`. One elsewhere costs no text
/// lookup.
///
/// Errors as [`drawn_cursor`] does.
pub fn drawn_cursors(
    buffer: &impl TextBuffer,
    selections: &Selections,
    style: CursorStyle,
    visible: Range<usize>,
) -> Result<Vec<DrawnCursor>, TextError> {
    if visible.is_empty() {
        // Its start can be past the last line.
        return Ok(Vec::new());
    }
    let start = buffer.line_to_byte(visible.start)?;
    // The start of the next line can be the head of a cursor on the last one.
    let end = if visible.end < buffer.len_lines() {
        buffer.line_to_byte(visible.end)?
    } else {
        buffer.len_bytes()
    };
    let mut cursors = Vec::new();
    for selection in selections.as_slice() {
        if (start..=end).contains(&selection.head) {
            let cursor = drawn_cursor(buffer, selection, style)?;
            if visible.contains(&cursor.line) {
                cursors.push(cursor);
            }
        }
    }
    Ok(cursors)
}

/// The pieces of `selections` on the lines in `visible`, by selection and
/// then by line.
///
/// A selection has a piece on every visible line from its start to its end,
/// the end's line included. So a cursor has one piece with an empty range,
/// and a selection that ends at the start of a line has an empty piece there.
/// A selection outside `visible` has none and costs no text lookup.
///
/// Errors as [`TextBuffer::byte_to_line`] does if a selection it looks up
/// isn't in the text.
pub fn selection_pieces(
    buffer: &impl TextBuffer,
    selections: &Selections,
    visible: Range<usize>,
) -> Result<Vec<SelectionPiece>, TextError> {
    let len_lines = buffer.len_lines();
    let visible = visible.start..visible.end.min(len_lines);
    if visible.is_empty() {
        return Ok(Vec::new());
    }
    // Where `line` ends, its line break included. The last line has no end,
    // so a selection past the text is looked up and gives an error.
    let line_end = |line| match line + 1 {
        next if next < len_lines => buffer.line_to_byte(next),
        _ => Ok(usize::MAX),
    };

    // Selections are sorted and don't overlap, so their ends are sorted too.
    let first_byte = buffer.line_to_byte(visible.start)?;
    let end_byte = line_end(visible.end - 1)?;
    let all = selections.as_slice();
    let from = all.partition_point(|selection| selection.end() < first_byte);
    let to = all.partition_point(|selection| selection.start() < end_byte);

    let mut pieces = Vec::new();
    for selection in &all[from..to] {
        let start = before_crlf(buffer, selection.start())?;
        let end = before_crlf(buffer, selection.end())?;
        let (first, last) = (buffer.byte_to_line(start)?, buffer.byte_to_line(end)?);
        let (head, head_line) = if selection.is_reversed() {
            (start, first)
        } else {
            (end, last)
        };
        for line in first.max(visible.start)..(last + 1).min(visible.end) {
            let line_start = buffer.line_to_byte(line)?;
            pieces.push(SelectionPiece {
                line,
                range: start.max(line_start) - line_start..end.min(line_end(line)?) - line_start,
                cursor: (line == head_line).then(|| head - line_start),
            });
        }
    }
    Ok(pieces)
}

/// The byte the mouse is on (T-209), `x` points right of the start of the
/// code and `y` points below the top of the viewport.
///
/// That is the byte before the character under the mouse, or the one after it
/// from the middle of the character on. Characters that share one shape, such
/// as a letter and its combining mark, count as one. Past a line's end it is
/// the end of the line's text, above the first line the start of the text, and
/// below the last line the end of the text.
///
/// `measure` gets the text of the line, with its line break, and gives how
/// many points right of the line's start each byte column is drawn.
pub fn hit_test<M: Fn(usize) -> f32>(
    buffer: &impl TextBuffer,
    (x, y): (f32, f32),
    line_height: f32,
    scroll: ScrollPosition,
    measure: impl FnOnce(&str) -> M,
) -> Result<usize, TextError> {
    let row = scroll.line as f64 + f64::from((y + scroll.offset) / line_height).floor();
    if row < 0.0 {
        return Ok(0);
    }
    let line = row as usize;
    if line >= buffer.len_lines() {
        return Ok(buffer.len_bytes());
    }
    let text = buffer.line(line)?;
    let at = measure(&text);
    let text = without_line_break(&text);
    let ends = text.char_indices().map(|(at, char)| at + char.len_utf8());
    let bytes: Vec<usize> = [0].into_iter().chain(ends).collect();
    // The last of the byte columns drawn at `x` or left of it.
    let last_by = |x: f32| {
        let after = bytes.partition_point(|&byte| at(byte) <= x);
        bytes[after.saturating_sub(1)]
    };
    let before = last_by(x);
    let next = bytes.partition_point(|&byte| byte <= before);
    let column = match bytes.get(next) {
        Some(&next) if x >= (at(before) + at(next)) / 2.0 => last_by(at(next)),
        _ => before,
    };
    Ok(buffer.line_to_byte(line)? + column)
}

/// How a double-click sorts characters.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Word,
    Blank,
    Punctuation,
}

/// The characters VS Code's `editor.wordSeparators` has by default.
const PUNCTUATION: &str = "`~!@#$%^&*()-=+[{]}\\|;:'\",.<>/?";

fn class(char: char) -> Class {
    if PUNCTUATION.contains(char) {
        Class::Punctuation
    } else if char.is_whitespace() {
        Class::Blank
    } else {
        Class::Word
    }
}

/// The classes of the characters before and after byte column `byte`.
fn classes(line: &str, byte: usize) -> (Option<Class>, Option<Class>) {
    let (before, after) = line.split_at(byte);
    (
        before.chars().next_back().map(class),
        after.chars().next().map(class),
    )
}

/// The characters of class `of` on both sides of byte column `byte`.
fn run(line: &str, byte: usize, of: Class) -> Range<usize> {
    let (before, after) = line.split_at(byte);
    let start = before.trim_end_matches(|char| class(char) == of).len();
    let rest = after.trim_start_matches(|char| class(char) == of).len();
    start..line.len() - rest
}

/// The byte columns a double-click at `byte` selects in `line`, which has no
/// line break (T-209).
///
/// That is a word, a run of punctuation or a run of blanks. Between two of
/// them a word wins, and otherwise the one after `byte`, as in VS Code. After
/// punctuation that ends the line it is nothing.
pub fn word_at(line: &str, byte: usize) -> Range<usize> {
    match classes(line, byte) {
        (Some(Class::Word), _) => run(line, byte, Class::Word),
        (_, Some(after)) => run(line, byte, after),
        (Some(Class::Blank), None) => run(line, byte, Class::Blank),
        _ => byte..byte,
    }
}

/// The byte columns that dragging a double-click to `byte` takes in: the word
/// if `byte` is inside one, and otherwise only up to `byte`, as in VS Code.
pub fn dragged_word(line: &str, byte: usize) -> Range<usize> {
    match classes(line, byte) {
        (Some(Class::Word), Some(Class::Word)) => run(line, byte, Class::Word),
        _ => byte..byte,
    }
}

/// `line` without the line break it may end in. A line holds no other break.
pub(crate) fn without_line_break(line: &str) -> &str {
    line.trim_end_matches(['\r', '\n'])
}

/// How many display columns `char` takes when it starts at `column`.
pub(crate) fn char_width(char: char, column: usize, tab_width: usize) -> usize {
    match char {
        '\t' => tab_width - column % tab_width,
        // Control characters have no width of their own. They take one.
        _ => char.width().unwrap_or(1),
    }
}

/// `byte`, or the byte before it if `byte` is between a CR and its LF.
fn before_crlf(buffer: &impl TextBuffer, byte: usize) -> Result<usize, TextError> {
    let is = |at: usize, want: u8| {
        let (chunk, start) = buffer.chunk_at(at)?;
        Ok(chunk.as_bytes().get(at - start) == Some(&want))
    };
    let splits = byte > 0 && is(byte, b'\n')? && is(byte - 1, b'\r')?;
    Ok(if splits { byte - 1 } else { byte })
}
