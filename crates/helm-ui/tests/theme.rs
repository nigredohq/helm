//! T-214 acceptance tests: the two themes' colors, on every platform.

use helm_ui::theme::Theme;

#[test]
fn the_themes_have_the_canvas_colors() {
    let light = Theme {
        ground: 0xf4f7f8,
        surface: 0xffffff,
        line: 0xc9d7de,
        ink: 0x16242c,
        muted: 0x526773,
        faint: 0x7d919c,
        removed: 0xb3372b,
        selection: 0xc9e0ec,
    };
    let dark = Theme {
        ground: 0x17191b,
        surface: 0x1c1f21,
        line: 0x363c40,
        ink: 0xd9dddf,
        muted: 0x98a1a6,
        faint: 0x6c757a,
        removed: 0xe58377,
        selection: 0x2c3f4b,
    };
    assert_eq!(Theme::LIGHT, light);
    assert_eq!(Theme::DARK, dark);
}

/// The relative luminance of `0xRRGGBB`, as WCAG 2 defines it.
fn luminance(color: u32) -> f64 {
    let channel = |shift: u32| {
        let value = f64::from((color >> shift) & 0xff) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

fn contrast(a: u32, b: u32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn text_is_readable_on_every_background() {
    for (name, theme) in [("light", Theme::LIGHT), ("dark", Theme::DARK)] {
        for (on, background) in [
            ("surface", theme.surface),
            ("ground", theme.ground),
            ("selection", theme.selection),
        ] {
            let ratio = contrast(theme.ink, background);
            assert!(ratio >= 4.5, "{name}: ink on {on} is {ratio:.1} to 1");
        }
    }
}
