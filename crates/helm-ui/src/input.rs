//! Keyboard input: GPUI's keystrokes as `helm-editor`'s key events (T-205).

use helm_editor::KeyEvent;

/// The key event for a GPUI key-down, or `None` for a key Helm has no name
/// for, such as a media key or a modifier alone.
///
/// `capslock` says whether Caps Lock is on. GPUI leaves it out of the text a
/// keystroke types.
pub fn key_event(_keystroke: &gpui::Keystroke, _capslock: bool) -> Option<KeyEvent> {
    todo!("T-205")
}
