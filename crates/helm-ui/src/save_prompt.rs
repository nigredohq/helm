//! The save prompt, drawn over the dimmed window (T-207, ADR 0030).

use gpui::{
    BoxShadow, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, point, px, rgb, rgba,
};

use crate::app::{GAP, RootView, UI_FONT, UI_TEXT_SIZE};
use crate::theme::{DIM, SHADOW, Theme};

// In points, from the canvas.
const WIDTH: f32 = 400.0;
const PADDING: f32 = 20.0;
const RADIUS: f32 = 8.0;
const LINE: f32 = 20.0;
const QUESTION_SIZE: f32 = 13.0;
const BUTTON_HEIGHT: f32 = 28.0;
const BUTTON_RADIUS: f32 = 4.0;

/// The prompt's three buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Cancel,
    DontSave,
    Save,
}

/// The dimmed window with the prompt a little above its middle.
pub(crate) fn save_prompt(
    question: String,
    theme: Theme,
    cx: &mut Context<RootView>,
) -> impl IntoElement {
    let button = |label: &'static str, answer: Answer, text: u32, fill: u32, border: u32| {
        div()
            .id(label)
            .debug_selector(|| label.into())
            .h(px(BUTTON_HEIGHT))
            .px(px(GAP))
            .flex()
            .items_center()
            .border_1()
            .border_color(rgb(border))
            .rounded(px(BUTTON_RADIUS))
            .bg(rgb(fill))
            .text_color(rgb(text))
            .font_weight(FontWeight::MEDIUM)
            .child(label)
            .on_click(cx.listener(move |root, _, window, cx| root.answer(answer, window, cx)))
    };
    let Theme {
        ground,
        surface,
        line,
        ink,
        muted,
        removed,
        ..
    } = theme;
    let cancel = button("Cancel", Answer::Cancel, ink, surface, line);
    let dont_save = button("Don't Save", Answer::DontSave, removed, surface, line);
    let save = button("Save", Answer::Save, surface, ink, ink);

    // Two parts of the free height go above the prompt and three below.
    let space = |parts: f32| {
        let mut space = div();
        space.style().flex_grow = Some(parts);
        space
    };
    div()
        .absolute()
        .inset_0()
        // The mouse doesn't reach the editor.
        .occlude()
        .bg(rgba(DIM))
        .flex()
        .flex_col()
        .items_center()
        // A window too short for the prompt cuts off its top, not its buttons.
        .justify_end()
        .child(space(2.0))
        .child(
            div()
                .debug_selector(|| "save-prompt".into())
                .flex_none()
                // Not `w(WIDTH).max_w_full()`: GPUI then works out the height
                // at the full width, before the buttons wrap.
                .w_full()
                .max_w(px(WIDTH))
                .p(px(PADDING))
                .bg(rgb(ground))
                .border_1()
                .border_color(rgb(line))
                .rounded(px(RADIUS))
                .shadow(vec![BoxShadow {
                    color: rgba(SHADOW).into(),
                    offset: point(px(0.0), px(4.0)),
                    blur_radius: px(16.0),
                    spread_radius: px(0.0),
                }])
                .font_family(UI_FONT)
                .text_size(px(UI_TEXT_SIZE))
                .line_height(px(LINE))
                .child(
                    div()
                        .text_size(px(QUESTION_SIZE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(ink))
                        .child(question),
                )
                .child(
                    div()
                        .mt(px(4.0))
                        .text_color(rgb(muted))
                        .child("If you don't save, your changes will be lost."),
                )
                .child(
                    div()
                        .mt(px(PADDING))
                        .flex()
                        // A narrow window puts the buttons on several rows.
                        .flex_wrap()
                        .gap(px(8.0))
                        .justify_between()
                        .child(cancel)
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(8.0))
                                .child(dont_save)
                                .child(save),
                        ),
                ),
        )
        .child(space(3.0))
}
