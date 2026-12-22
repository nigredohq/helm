//! Keyboard input: GPUI's keystrokes as `helm-editor`'s key events, and the
//! dispatcher they go through (T-205).

use helm_editor::{CommandRegistry, Dispatcher, Key, KeyEvent, Keystroke, Modifiers, vscode};

/// The app's one dispatcher, with VS Code's keymap.
///
/// Commands only `helm-ui` can run go here: register each on the registry
/// under a `ui.` id, and bind it on this copy of the keymap with
/// `Keymap::bind`.
pub(crate) fn dispatcher() -> Dispatcher {
    Dispatcher::new(CommandRegistry::with_vim_commands(), vscode::keymap())
}

/// The key event for a GPUI key-down, or `None` for a key Helm has no name
/// for, such as a media key or a modifier alone.
///
/// `capslock` says whether Caps Lock is on. GPUI leaves it out of the text a
/// keystroke types.
pub fn key_event(keystroke: &gpui::Keystroke, capslock: bool) -> Option<KeyEvent> {
    // GPUI 0.2.2 names keys as Helm's notation does: `pageup`, `f5`, `space`,
    // or the character itself.
    let key = Keystroke::parse(&keystroke.key).ok()?.key();
    let modifiers = Modifiers {
        ctrl: keystroke.modifiers.control,
        alt: keystroke.modifiers.alt,
        shift: keystroke.modifiers.shift,
        cmd: keystroke.modifiers.platform,
    };
    // GPUI also gives Enter and Tab text, but those are commands.
    let text = keystroke
        .key_char
        .as_ref()
        .filter(|text| matches!(key, Key::Char(_)) && !text.is_empty())
        .map(|text| if capslock { caps(text) } else { text.clone() });
    Some(KeyEvent {
        keystroke: Keystroke::new(key, modifiers),
        text,
    })
}

/// `text` with Caps Lock on. It leaves ß alone, whose uppercase is two
/// letters.
fn caps(text: &str) -> String {
    let upper = text.to_uppercase();
    if upper.chars().count() == text.chars().count() {
        upper
    } else {
        text.to_owned()
    }
}
