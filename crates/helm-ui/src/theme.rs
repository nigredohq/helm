//! The window's colors, light and dark (T-214). It names no GPUI type.

/// The colors one appearance draws with, as `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// The window's background.
    pub ground: u32,
    /// The editor card's background.
    pub surface: u32,
    /// The editor card's border.
    pub line: u32,
    /// Text and cursors.
    pub ink: u32,
    pub selection: u32,
}

impl Theme {
    pub const LIGHT: Self = Self {
        ground: 0,
        surface: 0,
        line: 0,
        ink: 0,
        selection: 0,
    };

    pub const DARK: Self = Self::LIGHT;
}
