//! The mouse in the editor view: clicks and drags that select (T-209).

use std::ops::Range;
use std::time::Duration;

use gpui::{Context, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Task, Window};
use helm_editor::{Key, KeyEvent, Keystroke, Modifiers, Selection, Selections};
use helm_text::{TextBuffer, Version};

use crate::app::RootView;
use crate::layout::{LINE_HEIGHT, dragged_word, without_line_break, word_at};

const IN_TEXT: &str = "a position in the view is in the buffer's text";

/// How often a drag held outside the viewport scrolls it.
const SCROLL_EVERY: Duration = Duration::from_millis(16);
/// The part of the distance to the viewport each of those scrolls by.
const SCROLL_PART: f32 = 0.25;
/// The most each of those scrolls by, in points.
const SCROLL_MOST: f32 = 2.0 * LINE_HEIGHT;

/// What a drag selects by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
    Char,
    Word,
    Line,
}

/// A selection being made with the button held down.
pub(crate) struct Drag {
    unit: Unit,
    /// What stays selected wherever the mouse goes: the word or the line
    /// that was clicked, or no bytes at the character.
    anchor: Range<usize>,
    /// The selections Option keeps.
    others: Vec<Selection>,
    /// Where the mouse was last.
    position: Point<Pixels>,
    /// The version all of this is about. An edit ends the drag.
    version: Version,
    /// Scrolls while the mouse is above or below the viewport.
    scrolling: Option<Task<()>>,
}

impl RootView {
    pub(crate) fn mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.drag = None;
        // The error is in the place of the text.
        if !self.takes_text() || self.files.open_error.is_some() {
            return;
        }
        self.cancel_keys(cx);
        // Before the marked text goes, which may scroll.
        let byte = self.view.read(cx).hit(event.position, window);
        self.cancel_marked(cx);
        if !event.modifiers.shift && self.is_visual() {
            // As in Vim, a click ends visual mode.
            let escape = Keystroke::new(Key::Escape, Modifiers::NONE);
            let _ = self.run_key(&KeyEvent::new(escape), cx);
        }

        let unit = match event.click_count {
            0 | 1 => Unit::Char,
            2 => Unit::Word,
            _ => Unit::Line,
        };
        let old = self.editor.selections();
        let mut others = Vec::new();
        let mut anchor = byte..byte;
        if event.modifiers.shift {
            let old = old.primary();
            anchor = if self.is_visual() {
                self.visual_anchor(&old)
            } else {
                old.anchor..old.anchor
            };
        } else {
            if event.modifiers.alt {
                others = old.as_slice().to_vec();
                let hit = |s: &Selection| s.start() <= byte && byte <= s.end();
                if let Some(at) = others.iter().position(hit) {
                    // Option-click on a selection takes it away, unless it is
                    // the only one. The second click of a double-click is on
                    // the cursor the first one added.
                    if unit != Unit::Char || others.len() > 1 {
                        others.remove(at);
                    }
                    if unit == Unit::Char {
                        if let Some(last) = others.len().checked_sub(1) {
                            let left = Selections::new(others, last).expect("the last is there");
                            self.select(left, cx);
                        }
                        return;
                    }
                }
            }
            anchor = match unit {
                Unit::Char => anchor,
                Unit::Word => self.on_line(byte, word_at),
                Unit::Line => self.whole_line(byte),
            };
        }
        self.drag = Some(Drag {
            unit,
            anchor,
            others,
            position: event.position,
            version: self.version(),
            scrolling: None,
        });
        self.drag_to(byte, cx);
    }

    pub(crate) fn mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = &mut self.drag else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            // The button came up where the window didn't hear of it.
            self.drag = None;
            return;
        }
        drag.position = event.position;
        self.drag_to_mouse(window, cx);
        let outside = self.outside(cx) != 0.0;
        let Some(drag) = &mut self.drag else {
            return;
        };
        if !outside {
            drag.scrolling = None;
        } else if drag.scrolling.is_none() {
            drag.scrolling = Some(cx.spawn_in(window, async move |root, cx| {
                loop {
                    cx.background_executor().timer(SCROLL_EVERY).await;
                    let dragging = root.update_in(cx, |root, window, cx| {
                        let delta = root.outside(cx) * SCROLL_PART;
                        let delta = delta.clamp(-SCROLL_MOST, SCROLL_MOST);
                        root.view.update(cx, |view, cx| view.scroll_by(delta, cx));
                        root.drag_to_mouse(window, cx);
                        root.drag.is_some()
                    });
                    if !matches!(dragging, Ok(true)) {
                        return;
                    }
                }
            }));
        }
    }

    /// How far below the card's text the dragging mouse is, or above it if less
    /// than zero.
    fn outside(&self, cx: &Context<Self>) -> f32 {
        let drag = self.drag.as_ref();
        drag.map_or(0.0, |drag| self.view.read(cx).outside(drag.position))
    }

    /// Selects from the drag's anchor to where the mouse is.
    fn drag_to_mouse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(drag) = &self.drag {
            let byte = self.view.read(cx).hit(drag.position, window);
            self.drag_to(byte, cx);
        }
    }

    /// Selects from the drag's anchor to `byte`, or ends the drag if it can't
    /// go on.
    fn drag_to(&mut self, byte: usize, cx: &mut Context<Self>) {
        let version = self.version();
        // An input method composes over the selections, so they stay.
        let selects = self.takes_text() && self.view.read(cx).marked().is_none();
        let Some(drag) = self.drag.take_if(|drag| drag.version == version && selects) else {
            self.drag = None;
            return;
        };
        let to = match drag.unit {
            // A visual selection covers the character the mouse is on.
            Unit::Char if self.is_visual() => self.char_on(byte, false),
            Unit::Char => byte..byte,
            Unit::Word => self.on_line(byte, dragged_word),
            Unit::Line => self.whole_line(byte),
        };
        let anchor = &drag.anchor;
        let selection = if to.start < anchor.start {
            Selection::new(anchor.end, to.start)
        } else {
            Selection::new(anchor.start, to.end.max(anchor.end))
        };
        let mut all = drag.others.clone();
        all.push(selection);
        let last = all.len() - 1;
        self.select(Selections::new(all, last).expect("the last is there"), cx);
        self.drag = Some(drag);
    }

    /// Shows `selections` without a scroll, since the mouse is on them.
    fn select(&mut self, selections: Selections, cx: &mut Context<Self>) {
        self.editor.set_selections(selections);
        self.show_selections(cx);
    }

    /// The bytes `find` gives for the text and the byte column of `byte`.
    fn on_line(&self, byte: usize, find: fn(&str, usize) -> Range<usize>) -> Range<usize> {
        let line = self.whole_line(byte);
        let text = self.buffer().slice(line.clone()).expect(IN_TEXT);
        let found = find(without_line_break(&text), byte - line.start);
        line.start + found.start..line.start + found.end
    }

    /// The character a visual selection started on, which stays selected.
    fn visual_anchor(&self, selection: &Selection) -> Range<usize> {
        let anchor = selection.anchor;
        if !selection.is_reversed() {
            return self.char_on(anchor, true);
        }
        let line = self.whole_line(anchor);
        if line.start == anchor {
            // The line break before it.
            let line = self.buffer().byte_to_line(anchor).expect(IN_TEXT) - 1;
            let text = self.buffer().line(line).expect(IN_TEXT);
            return anchor - (text.len() - without_line_break(&text).len())..anchor;
        }
        let before = self.buffer().slice(line.start..anchor).expect(IN_TEXT);
        let char = before.chars().next_back();
        anchor - char.map_or(0, char::len_utf8)..anchor
    }

    /// The character at `byte`. At the end of a line's text it is the line
    /// break if `line_break` or if the line is empty, and otherwise nothing.
    fn char_on(&self, byte: usize, line_break: bool) -> Range<usize> {
        let line = self.whole_line(byte);
        let text = self.buffer().slice(line.clone()).expect(IN_TEXT);
        let column = byte - line.start;
        let len = without_line_break(&text).len();
        if column < len {
            let char = text[column..].chars().next();
            byte..byte + char.map_or(0, char::len_utf8)
        } else if line_break || len == 0 {
            byte..line.end
        } else {
            byte..byte
        }
    }

    /// The line `byte` is on, its line break included.
    fn whole_line(&self, byte: usize) -> Range<usize> {
        let buffer = self.buffer();
        let line = buffer.byte_to_line(byte).expect(IN_TEXT);
        let start = buffer.line_to_byte(line).expect(IN_TEXT);
        let next = (line + 1 < buffer.len_lines()).then(|| buffer.line_to_byte(line + 1));
        start..next.map_or(buffer.len_bytes(), |next| next.expect(IN_TEXT))
    }
}
