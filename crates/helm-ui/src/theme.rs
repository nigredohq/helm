//! The window's colors, light and dark (T-214). It names no GPUI type.

/// The colors one appearance draws with, as `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// The window's background, and the background of a line with a cursor.
    pub ground: u32,
    /// The editor card's background.
    pub surface: u32,
    /// The editor card's border.
    pub line: u32,
    /// Text and cursors.
    pub ink: u32,
    /// Secondary text.
    pub muted: u32,
    /// Line numbers.
    pub faint: u32,
    /// Errors and actions that lose work.
    pub removed: u32,
    pub selection: u32,
}

/// What a dialog dims the window with, as `0xRRGGBBAA`, in both themes.
#[cfg(target_os = "macos")]
pub(crate) const DIM: u32 = 0x0000_004d;
/// A dialog's shadow, as `0xRRGGBBAA`, in both themes.
#[cfg(target_os = "macos")]
pub(crate) const SHADOW: u32 = 0x0000_001f;

impl Theme {
    pub const LIGHT: Self = Self {
        ground: 0xf4f7f8,
        surface: 0xffffff,
        line: 0xc9d7de,
        ink: 0x16242c,
        muted: 0x526773,
        faint: 0x7d919c,
        removed: 0xb3372b,
        selection: 0xc9e0ec,
    };

    pub const DARK: Self = Self {
        ground: 0x17191b,
        surface: 0x1c1f21,
        line: 0x363c40,
        ink: 0xd9dddf,
        muted: 0x98a1a6,
        faint: 0x6c757a,
        removed: 0xe58377,
        selection: 0x2c3f4b,
    };
}
