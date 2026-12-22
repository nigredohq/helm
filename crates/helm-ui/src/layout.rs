//! The editor view's layout: which lines show, where a byte sits in a line,
//! and what each selection covers on each line (T-204).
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

use helm_editor::Selections;
use helm_text::{TextBuffer, TextError};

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
    let _ = (line_height, viewport_height, scroll, len_lines);
    todo!("T-204")
}

/// The display column where the character at byte column `byte` of `line`
/// starts.
///
/// `line` may end in a line break. A `byte` inside a character gives that
/// character's column, and one past the text gives the end of the text before
/// the line break.
pub fn display_column(line: &str, byte: usize, tab_width: usize) -> usize {
    let _ = (line, byte, tab_width);
    todo!("T-204")
}

/// The byte column of the character that covers display column `column` of
/// `line`.
///
/// A column inside a tab or a wide character gives the byte where that
/// character starts. One past the text gives the end of the text before the
/// line break.
pub fn byte_column(line: &str, column: usize, tab_width: usize) -> usize {
    let _ = (line, column, tab_width);
    todo!("T-204")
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
    let _ = (buffer, selections, visible);
    todo!("T-204")
}
