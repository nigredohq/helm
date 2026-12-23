#![cfg(target_os = "macos")]
//! T-214 acceptance tests: the title row, the editor card and following
//! macOS's appearance, under GPUI's test support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use gpui::{
    Entity, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, WindowAppearance,
    point, px, size,
};
use helm_project::fixture::lines_10k;
use helm_ui::DEFAULT_WINDOW_SIZE;
use helm_ui::layout::{LINE_HEIGHT, ScrollPosition};
use helm_ui::test_support::{
    RootView, open_window_on, scroll, selections, set_appearance, take_shaped_lines, text, theme,
    viewport_height,
};
use helm_ui::theme::Theme;

struct Fixture<'a> {
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

/// The window on T-202's 10,000 lines. gpui's test window opens as `Light`.
fn open(cx: &mut TestAppContext) -> Fixture<'_> {
    let window = cx.update(|cx| open_window_on(cx, &lines_10k()));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    Fixture { view, cx }
}

impl Fixture<'_> {
    fn appear(&mut self, appearance: WindowAppearance) {
        self.view
            .update(self.cx, |view, cx| set_appearance(view, appearance, cx));
        self.cx.run_until_parked();
    }

    fn theme(&self) -> Theme {
        self.view.read_with(self.cx, |view, _| theme(view))
    }

    fn viewport_height(&self) -> f32 {
        self.view.read_with(self.cx, viewport_height)
    }

    /// The lines shaped since the last call, in order.
    fn shaped(&mut self) -> Vec<usize> {
        let mut lines = self
            .view
            .update(self.cx, |view, cx| take_shaped_lines(view, cx));
        lines.sort_unstable();
        lines
    }

    /// Draws another frame with nothing changed.
    fn redraw(&mut self) {
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    /// The bounds of a debug selector as left, top, width and height.
    fn bounds(&mut self, selector: &'static str) -> [f32; 4] {
        let bounds = self.cx.debug_bounds(selector).expect("it is drawn");
        [
            bounds.origin.x,
            bounds.origin.y,
            bounds.size.width,
            bounds.size.height,
        ]
        .map(f32::from)
    }

    fn check_layout(&mut self, width: f32, height: f32) {
        assert_eq!(self.bounds("title-row"), [0.0, 0.0, width, 36.0]);
        assert_eq!(
            self.bounds("editor-card"),
            [12.0, 36.0, width - 24.0, height - 48.0]
        );
        assert_eq!(self.viewport_height(), height - 70.0);
    }
}

#[gpui::test]
fn the_title_row_and_the_card_fill_the_window(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let (width, height) = DEFAULT_WINDOW_SIZE;
    f.check_layout(width, height);
    f.cx.simulate_resize(size(px(800.0), px(470.0)));
    f.cx.run_until_parked();
    f.check_layout(800.0, 470.0);
}

/// 90 points is the window's minimum height. gpui's test window ignores the
/// minimum itself, so this checks only that one line fits.
#[gpui::test]
fn the_smallest_window_has_room_for_one_line(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.cx.simulate_resize(size(px(800.0), px(90.0)));
    f.cx.run_until_parked();
    f.check_layout(800.0, 90.0);
    assert_eq!(f.viewport_height(), LINE_HEIGHT);
}

#[gpui::test]
fn each_appearance_gives_its_theme(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.theme(), Theme::LIGHT, "the window opens as Light");
    for (appearance, theme) in [
        (WindowAppearance::Dark, Theme::DARK),
        (WindowAppearance::Light, Theme::LIGHT),
        (WindowAppearance::VibrantDark, Theme::DARK),
        (WindowAppearance::VibrantLight, Theme::LIGHT),
    ] {
        f.appear(appearance);
        assert_eq!(f.theme(), theme, "{appearance:?}");
    }
}

#[gpui::test]
fn switching_shapes_the_visible_lines_once(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let visible = (f.viewport_height() / LINE_HEIGHT).ceil() as usize;
    let visible: Vec<usize> = (0..visible).collect();
    assert_eq!(f.shaped(), visible, "the first frame");
    f.appear(WindowAppearance::Dark);
    assert_eq!(f.shaped(), visible, "the switch");
    f.redraw();
    assert_eq!(f.shaped(), [] as [usize; 0], "the frame after it");
}

#[gpui::test]
fn setting_the_same_appearance_shapes_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.appear(WindowAppearance::Dark);
    f.shaped();
    f.appear(WindowAppearance::Dark);
    f.redraw();
    assert_eq!(f.shaped(), [] as [usize; 0]);
}

#[gpui::test]
fn switching_keeps_the_text_the_selections_and_the_scroll(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.cx.simulate_keystrokes("x down shift-right shift-right");
    f.cx.simulate_event(ScrollWheelEvent {
        position: point(px(100.0), px(100.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(-5007.0))),
        ..ScrollWheelEvent::default()
    });
    let state = |f: &Fixture<'_>| {
        f.view.read_with(f.cx, |view, cx| {
            (text(view), selections(view).clone(), scroll(view, cx))
        })
    };
    let before = state(&f);
    assert!(before.0.starts_with('x'));
    assert!(!before.1.primary().is_empty());
    let scrolled = ScrollPosition {
        line: 250,
        offset: 7.0,
    };
    assert_eq!(before.2, scrolled);
    f.appear(WindowAppearance::Dark);
    assert!(state(&f) == before);
}
