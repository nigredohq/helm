//! The editor view: draws the visible lines of one buffer, with its cursors
//! and selections (T-204), scrolls (T-206), and shows marked text (T-208) and
//! line numbers (T-215), and Vim's cursors (T-211).

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use gpui::{
    App, Bounds, ContentMask, Context, IntoElement, ParentElement, Pixels, Point, Render,
    ScrollWheelEvent, ShapedLine, Styled, TextRun, UnderlineStyle, Window, canvas, div, fill, font,
    point, px, rgb, size,
};
use helm_editor::{Selection, Selections};
use helm_text::{TextBuffer, TextError, Version};

use crate::app::{TEXT_GAP, TEXT_LEFT};
#[cfg(feature = "test-support")]
use crate::layout::DrawnCursor;
use crate::layout::{
    CursorStyle, LINE_HEIGHT, ScrollPosition, TAB_WIDTH, char_width, drawn_cursor, drawn_cursors,
    hit_test, number_digits, selection_pieces, visible_lines, without_line_break,
};
use crate::theme::Theme;

// Fixed until settings bring them (ST-1).
pub(crate) const FONT_FAMILY: &str = "Menlo";
pub(crate) const FONT_SIZE: f32 = 13.0;
pub(crate) const CURSOR_WIDTH: f32 = 2.0;
/// Between the line numbers and the code.
const NUMBERS_GAP: f32 = 20.0;
/// How far a selection that takes in a line break runs past the text.
const LINE_BREAK_WIDTH: f32 = 8.0;

/// Draws one buffer on what is behind it. It takes no input of its own.
///
/// It keeps the shaped lines it drew last. A frame shapes only the visible
/// lines that weren't drawn last time or whose text has changed since.
pub struct EditorView<B> {
    buffer: B,
    version: Version,
    selections: Selections,
    cursor_style: CursorStyle,
    scroll: ScrollPosition,
    theme: Theme,
    /// What an input method is composing, drawn where each selection starts.
    marked: Option<Marked>,
    /// Where the first visible line's code started in the window when the view
    /// was last drawn, if it wasn't scrolled by part of a line.
    origin: Point<Pixels>,
    /// The viewport's height in points when the view was last drawn.
    height: f32,
    /// The lines of the last frame, by line index.
    lines: HashMap<usize, Line>,
    /// The version `lines` was last checked against.
    lines_version: Version,
    #[cfg(feature = "test-support")]
    shaped: Vec<usize>,
    #[cfg(feature = "test-support")]
    numbers: Vec<(usize, bool)>,
    #[cfg(feature = "test-support")]
    code_left: f32,
    #[cfg(feature = "test-support")]
    cursors: Vec<DrawnCursor>,
    #[cfg(feature = "test-support")]
    selected: Vec<(usize, Range<usize>)>,
}

/// Text an input method is composing (T-208). The buffer doesn't have it.
pub(crate) struct Marked {
    pub(crate) text: String,
    /// The bytes of `text` the input method selects. The cursor is at the end.
    pub(crate) selected: Range<usize>,
    /// The editor's selections before the composition, for a cancel.
    pub(crate) selections: Selections,
}

/// One line, shaped.
struct Line {
    /// The line's text as it is in the buffer, line break included.
    text: String,
    /// The same text with its tabs expanded and no line break.
    shaped: ShapedLine,
}

impl<B: TextBuffer + 'static> EditorView<B> {
    /// A view of `buffer`, scrolled to the top. `version` is the version of
    /// the text `buffer` holds, and `selections` are in that text.
    pub fn new(buffer: B, version: Version, selections: Selections) -> Self {
        Self {
            buffer,
            version,
            selections,
            cursor_style: CursorStyle::default(),
            scroll: ScrollPosition::default(),
            theme: Theme::LIGHT,
            marked: None,
            origin: Point::default(),
            height: 0.0,
            lines: HashMap::new(),
            lines_version: version,
            #[cfg(feature = "test-support")]
            shaped: Vec::new(),
            #[cfg(feature = "test-support")]
            numbers: Vec::new(),
            #[cfg(feature = "test-support")]
            code_left: 0.0,
            #[cfg(feature = "test-support")]
            cursors: Vec::new(),
            #[cfg(feature = "test-support")]
            selected: Vec::new(),
        }
    }

    /// Shows the buffer's text after an edit, and the selections with it.
    /// Another buffer needs a new view, because versions are per buffer.
    pub fn set_buffer(
        &mut self,
        buffer: B,
        version: Version,
        selections: Selections,
        cx: &mut Context<Self>,
    ) {
        self.buffer = buffer;
        self.version = version;
        self.selections = selections;
        cx.notify();
    }

    /// Draws with `theme` from the next frame on.
    pub(crate) fn set_theme(&mut self, theme: Theme, cx: &mut Context<Self>) {
        self.theme = theme;
        // A shaped line holds its color.
        self.lines.clear();
        cx.notify();
    }

    /// Draws the cursors and selections as `style` says.
    pub(crate) fn set_cursor_style(&mut self, style: CursorStyle, cx: &mut Context<Self>) {
        if style != self.cursor_style {
            self.cursor_style = style;
            cx.notify();
        }
    }

    #[cfg(feature = "test-support")]
    pub(crate) fn cursor_style(&self) -> CursorStyle {
        self.cursor_style
    }

    /// The cursors last drawn.
    #[cfg(feature = "test-support")]
    pub(crate) fn cursors(&self) -> &[DrawnCursor] {
        &self.cursors
    }

    /// The selected byte columns last drawn, by line.
    #[cfg(feature = "test-support")]
    pub(crate) fn selected(&self) -> &[(usize, Range<usize>)] {
        &self.selected
    }

    /// The text being composed, if any.
    pub(crate) fn marked(&self) -> Option<&Marked> {
        self.marked.as_ref()
    }

    /// Shows `marked` as the text being composed, and returns what was.
    pub(crate) fn set_marked(
        &mut self,
        marked: Option<Marked>,
        cx: &mut Context<Self>,
    ) -> Option<Marked> {
        if self.marked.is_some() || marked.is_some() {
            cx.notify();
        }
        std::mem::replace(&mut self.marked, marked)
    }

    /// Where the bytes `range` of `text` are in the window, as far as its
    /// first line. `text` is the view's, with the marked text in it.
    pub(crate) fn bounds_for(
        &self,
        text: &impl TextBuffer,
        range: Range<usize>,
        window: &Window,
    ) -> Result<Bounds<Pixels>, TextError> {
        let index = text.byte_to_line(range.start)?;
        let start = text.line_to_byte(index)?;
        // The last frame's lines may be older than `text`.
        let line = Line::shape(text.line(index)?, self.theme.ink, window);
        let (left, right) = (line.x(range.start - start), line.x(range.end - start));
        let rows = index as f32 - self.scroll.line as f32;
        let top = px(rows * LINE_HEIGHT - self.scroll.offset);
        Ok(Bounds::new(
            self.origin + point(left, top),
            size(right - left, px(LINE_HEIGHT)),
        ))
    }

    /// The byte at `position` in the window, by the scroll of the last frame.
    /// The card's margins above and below the viewport are on its first and
    /// last lines, so a click there is on a line that shows.
    pub(crate) fn hit(&self, position: Point<Pixels>, window: &Window) -> usize {
        let at = position - self.origin;
        let mut y = f32::from(at.y);
        if self.outside(position) == 0.0 {
            y = y.clamp(0.0, (self.height - 1.0).max(0.0));
        }
        let at = (f32::from(at.x), y);
        hit_test(&self.buffer, at, LINE_HEIGHT, self.scroll, |text| {
            let line = Line::shape(text.to_owned(), self.theme.ink, window);
            move |byte| f32::from(line.x(byte))
        })
        .expect("the lines are in the buffer's text")
    }

    /// How far `position` is below the card's text and margins, or above them
    /// if less than zero.
    pub(crate) fn outside(&self, position: Point<Pixels>) -> f32 {
        let y = f32::from(position.y - self.origin.y);
        (y + TEXT_GAP).min(0.0) + (y - self.height - TEXT_GAP).max(0.0)
    }

    /// Whether the view already has this version and these selections.
    pub(crate) fn shows(&self, version: Version, selections: &Selections) -> bool {
        self.version == version && self.selections == *selections
    }

    /// Scrolls to `scroll`.
    pub fn set_scroll(&mut self, scroll: ScrollPosition, cx: &mut Context<Self>) {
        self.scroll = scroll;
        cx.notify();
    }

    /// The viewport's height when the view was last drawn.
    #[cfg(feature = "test-support")]
    pub(crate) fn height(&self) -> f32 {
        self.height
    }

    /// The line numbers last drawn, and whether each line is highlighted.
    #[cfg(feature = "test-support")]
    pub(crate) fn line_numbers(&self) -> Vec<(usize, bool)> {
        self.numbers.clone()
    }

    /// Where the code last started, from the view's left edge.
    #[cfg(feature = "test-support")]
    pub(crate) fn code_left(&self) -> f32 {
        self.code_left
    }

    /// Where the view is scrolled to.
    #[cfg(any(feature = "test-support", feature = "perf-probe"))]
    pub(crate) fn scroll(&self) -> ScrollPosition {
        self.scroll
    }

    /// How many whole lines fit in the viewport, and at least one.
    pub(crate) fn page(&self) -> usize {
        ((self.height / LINE_HEIGHT) as usize).max(1)
    }

    /// Scrolls `delta` points towards the end of the text, as far as the
    /// text goes.
    pub(crate) fn scroll_by(&mut self, delta: f32, cx: &mut Context<Self>) {
        let len_lines = self.buffer.len_lines();
        let scroll = self
            .scroll
            .scroll_by(delta, LINE_HEIGHT, self.height, len_lines);
        if scroll != self.scroll {
            self.set_scroll(scroll, cx);
        }
    }

    /// Scrolls the primary cursor into view if it isn't. While text is marked,
    /// the cursor is in that, at the selection's start.
    pub(crate) fn show_cursor(&mut self, cx: &mut Context<Self>) {
        let primary = self.selections.primary();
        let (cursor, style) = if self.marked.is_some() {
            (Selection::cursor(primary.start()), CursorStyle::Bar)
        } else {
            (primary, self.cursor_style)
        };
        let line = drawn_cursor(&self.buffer, &cursor, style)
            .expect("the selections are in the buffer's text")
            .line;
        let len_lines = self.buffer.len_lines();
        let scroll = self
            .scroll
            .show_line(line, LINE_HEIGHT, self.height, len_lines);
        self.set_scroll(scroll, cx);
    }

    pub(crate) fn scroll_wheel(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        // A positive delta moves the text down, towards its start.
        let delta = event.delta.pixel_delta(px(LINE_HEIGHT)).y;
        self.scroll_by(-f32::from(delta), cx);
    }

    /// The lines shaped since the last call, in the order they were shaped.
    #[cfg(feature = "test-support")]
    pub fn take_shaped_lines(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.shaped)
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let len_lines = self.buffer.len_lines();
        let numbers_width = numbers_width(len_lines, window);
        let code_left = px(TEXT_LEFT) + numbers_width + px(NUMBERS_GAP);
        self.origin = bounds.origin + point(code_left, px(0.0));
        self.height = f32::from(bounds.size.height);
        // The window's height or the text may have changed since the scroll.
        self.scroll = self
            .scroll
            .scroll_by(0.0, LINE_HEIGHT, self.height, len_lines);
        let visible = visible_lines(LINE_HEIGHT, self.height, self.scroll, len_lines);

        self.lines.retain(|line, _| visible.contains(line));
        let changed = self.version != self.lines_version;
        self.lines_version = self.version;
        for line in visible.clone() {
            let kept = self.lines.get(&line);
            if kept.is_some() && !changed {
                continue;
            }
            let text = self.buffer.line(line).expect("a visible line exists");
            if kept.is_some_and(|kept| kept.text == text) {
                continue;
            }
            self.lines
                .insert(line, Line::shape(text, self.theme.ink, window));
            #[cfg(feature = "test-support")]
            self.shaped.push(line);
        }

        let pieces = selection_pieces(&self.buffer, &self.selections, visible.clone())
            .expect("the selections are in the buffer's text");
        // GPUI draws glyphs at whole device pixels and quads anywhere, so
        // this keeps cursors and selections sharp and level with the text.
        let scale = window.scale_factor();
        let offset = (self.scroll.offset * scale).floor() / scale;
        let top = |line: usize| {
            let rows = (line - self.scroll.line) as f32;
            bounds.top() + px(rows * LINE_HEIGHT - offset)
        };
        let bar = |line: usize, x: Pixels, width: Pixels, color: u32| {
            let origin = point(bounds.left() + code_left + x, top(line));
            fill(
                Bounds::new(origin, size(width, px(LINE_HEIGHT))),
                rgb(color),
            )
        };

        // Marked text is drawn where each selection starts.
        let starts = self.marked.as_ref().map(|_| {
            let all = self.selections.as_slice().iter();
            let starts = all.map(|selection| Selection::cursor(selection.start()));
            Selections::new(starts.collect(), self.selections.primary_index())
                .expect("as many as there were")
        });
        let (cursors, style) = match &starts {
            Some(starts) => (starts, CursorStyle::Bar),
            None => (&self.selections, self.cursor_style),
        };
        let cursors = drawn_cursors(&self.buffer, cursors, style, visible.clone())
            .expect("the selections are in the buffer's text");
        let current: HashSet<usize> = cursors.iter().map(|cursor| cursor.line).collect();
        for &line in &current {
            window.paint_quad(bar(line, -code_left, bounds.size.width, self.theme.ground));
        }
        let whole_lines = self.cursor_style == CursorStyle::VisualLine;
        #[cfg(feature = "test-support")]
        self.selected.clear();
        for piece in pieces.iter().filter(|piece| !piece.range.is_empty()) {
            let line = &self.lines[&piece.line];
            let range = if whole_lines {
                0..line.text.len()
            } else {
                piece.range.clone()
            };
            let left = line.x(range.start);
            let mut right = line.x(range.end);
            if range.end > without_line_break(&line.text).len() {
                right += px(LINE_BREAK_WIDTH);
            }
            window.paint_quad(bar(piece.line, left, right - left, self.theme.selection));
            #[cfg(feature = "test-support")]
            self.selected.push((piece.line, range));
        }
        let paint = |text: &ShapedLine, line, x, window: &mut Window, cx: &mut App| {
            let origin = point(bounds.left() + code_left + x, top(line));
            let painted = text.paint(origin, px(LINE_HEIGHT), window, cx);
            if let Err(error) = painted
                && cfg!(debug_assertions)
            {
                eprintln!("helm: line {line} was not drawn: {error}");
            }
        };
        #[cfg(feature = "test-support")]
        {
            let numbers = visible
                .clone()
                .map(|line| (line + 1, current.contains(&line)));
            self.numbers = numbers.collect();
            self.code_left = f32::from(code_left);
        }
        for line in visible {
            let color = if current.contains(&line) {
                self.theme.ink
            } else {
                self.theme.faint
            };
            // GPUI keeps the last frame's layouts, so this lays out only the
            // numbers that come into view.
            let number = shape((line + 1).to_string(), color, None, window);
            let left = -px(NUMBERS_GAP) - number.width;
            paint(&number, line, left, window, cx);
            paint(&self.lines[&line].shaped, line, px(0.0), window, cx);
        }
        if let Some(marked) = &self.marked {
            // Over the text, where the commit will put it.
            let text = marked.shape(self.theme.ink, window);
            let caret = text.x_for_index(marked.selected.end);
            for cursor in &cursors {
                let x = self.lines[&cursor.line].x(cursor.range.start);
                window.paint_quad(bar(cursor.line, x, text.width, self.theme.ground));
                paint(&text, cursor.line, x, window, cx);
                let x = x + caret;
                window.paint_quad(bar(cursor.line, x, px(CURSOR_WIDTH), self.theme.ink));
            }
        } else {
            for cursor in &cursors {
                let line = &self.lines[&cursor.line];
                let x = line.x(cursor.range.start);
                let width = match line.x(cursor.range.end) - x {
                    _ if style == CursorStyle::Bar => px(CURSOR_WIDTH),
                    // There is no character, or it is part of another's glyph.
                    width if width <= px(0.0) => digit_width(window),
                    width => width,
                };
                window.paint_quad(bar(cursor.line, x, width, self.theme.ink));
                let under = &line.text[cursor.range.clone()];
                if !under.is_empty() && under != "\t" {
                    let under = shape(under.to_owned(), self.theme.surface, None, window);
                    paint(&under, cursor.line, x, window, cx);
                }
            }
        }
        #[cfg(feature = "test-support")]
        {
            self.cursors = cursors;
        }
    }
}

impl<B: TextBuffer + 'static> Render for EditorView<B> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div().size_full().child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, cx| {
                    // The text above and below the viewport, and past its
                    // right edge, isn't drawn.
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        view.update(cx, |view, cx| view.paint(bounds, window, cx));
                    });
                },
            )
            .size_full(),
        )
    }
}

/// The width of the column of line numbers.
fn numbers_width(len_lines: usize, window: &Window) -> Pixels {
    (digit_width(window) * number_digits(len_lines) as f32).ceil()
}

/// The width of a digit in the editor's font, and of a space.
fn digit_width(window: &Window) -> Pixels {
    let text_system = window.text_system();
    text_system
        .ch_advance(text_system.resolve_font(&font(FONT_FAMILY)), px(FONT_SIZE))
        .expect("every font Helm draws with has a 0")
}

/// `text`, which has no line break, in the editor's font.
fn shape(
    text: String,
    color: u32,
    underline: Option<UnderlineStyle>,
    window: &Window,
) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font: font(FONT_FAMILY),
        color: rgb(color).into(),
        background_color: None,
        underline,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text.into(), px(FONT_SIZE), &[run], None)
}

impl Marked {
    fn shape(&self, color: u32, window: &Window) -> ShapedLine {
        let underline = UnderlineStyle {
            thickness: px(1.0),
            ..UnderlineStyle::default()
        };
        // GPUI shapes no line break. A space is one byte too.
        let text = self.text.replace(['\r', '\n'], " ");
        shape(text, color, Some(underline), window)
    }
}

impl Line {
    fn shape(text: String, color: u32, window: &Window) -> Self {
        let expanded = expand_tabs(without_line_break(&text));
        let shaped = shape(expanded, color, None, window);
        Self { text, shaped }
    }

    /// How far right of the line's start byte column `byte` is. Any column
    /// in the line break gives the end of the text.
    fn x(&self, byte: usize) -> Pixels {
        let text = without_line_break(&self.text);
        let before = &text[..byte.min(text.len())];
        self.shaped.x_for_index(expand_tabs(before).len())
    }
}

/// `text`, the start of a line, with each tab as spaces up to its stop.
fn expand_tabs(text: &str) -> String {
    let mut expanded = String::with_capacity(text.len());
    let mut column = 0;
    for char in text.chars() {
        let width = char_width(char, column, TAB_WIDTH);
        column += width;
        if char == '\t' {
            expanded.extend(std::iter::repeat_n(' ', width));
        } else {
            expanded.push(char);
        }
    }
    expanded
}
