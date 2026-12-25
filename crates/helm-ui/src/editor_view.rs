//! The editor view: draws the visible lines of one buffer, with its cursors
//! and selections (T-204), and scrolls (T-206).

use std::collections::HashMap;

use gpui::{
    App, Bounds, ContentMask, Context, IntoElement, ParentElement, Pixels, Render,
    ScrollWheelEvent, ShapedLine, Styled, TextRun, Window, canvas, div, fill, font, point, px, rgb,
    size,
};
use helm_editor::Selections;
use helm_text::{TextBuffer, Version};

use crate::layout::{
    LINE_HEIGHT, ScrollPosition, TAB_WIDTH, char_width, selection_pieces, visible_lines,
    without_line_break,
};
use crate::theme::Theme;

// Fixed until settings bring them (ST-1).
const FONT_FAMILY: &str = "Menlo";
const FONT_SIZE: f32 = 13.0;
const CURSOR_WIDTH: f32 = 2.0;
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
    scroll: ScrollPosition,
    theme: Theme,
    /// The viewport's height in points when the view was last drawn.
    height: f32,
    /// The lines of the last frame, by line index.
    lines: HashMap<usize, Line>,
    /// The version `lines` was last checked against.
    lines_version: Version,
    #[cfg(feature = "test-support")]
    shaped: Vec<usize>,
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
            scroll: ScrollPosition::default(),
            theme: Theme::LIGHT,
            height: 0.0,
            lines: HashMap::new(),
            lines_version: version,
            #[cfg(feature = "test-support")]
            shaped: Vec::new(),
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

    /// Scrolls the primary cursor into view if it isn't.
    pub(crate) fn show_cursor(&mut self, cx: &mut Context<Self>) {
        let line = self
            .buffer
            .byte_to_line(self.selections.primary().head)
            .expect("the selections are in the buffer's text");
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
            let origin = point(bounds.left() + x, top(line));
            fill(
                Bounds::new(origin, size(width, px(LINE_HEIGHT))),
                rgb(color),
            )
        };

        for piece in pieces.iter().filter(|piece| !piece.range.is_empty()) {
            let line = &self.lines[&piece.line];
            let left = line.x(piece.range.start);
            let mut right = line.x(piece.range.end);
            if piece.range.end > without_line_break(&line.text).len() {
                right += px(LINE_BREAK_WIDTH);
            }
            window.paint_quad(bar(piece.line, left, right - left, self.theme.selection));
        }
        for line in visible {
            let origin = point(bounds.left(), top(line));
            let painted = self.lines[&line]
                .shaped
                .paint(origin, px(LINE_HEIGHT), window, cx);
            if let Err(error) = painted
                && cfg!(debug_assertions)
            {
                eprintln!("helm: line {line} was not drawn: {error}");
            }
        }
        for piece in &pieces {
            if let Some(cursor) = piece.cursor {
                let x = self.lines[&piece.line].x(cursor);
                window.paint_quad(bar(piece.line, x, px(CURSOR_WIDTH), self.theme.ink));
            }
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

impl Line {
    fn shape(text: String, color: u32, window: &Window) -> Self {
        let expanded = expand_tabs(without_line_break(&text));
        let run = TextRun {
            len: expanded.len(),
            font: font(FONT_FAMILY),
            color: rgb(color).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window
            .text_system()
            .shape_line(expanded.into(), px(FONT_SIZE), &[run], None);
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
