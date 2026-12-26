//! Keyboard input: GPUI's keystrokes as `helm-editor`'s key events, and the
//! dispatcher they go through (T-205).

use helm_editor::{
    Binding, Command, CommandFn, CommandRegistry, Dispatcher, Key, KeyEvent, Keymap, Keystroke,
    Modifiers, Motion, Request, vim, vscode,
};

use crate::clipboard;

/// A command that moves the cursors by one viewport (T-206).
pub(crate) struct PageCommand {
    id: &'static str,
    title: &'static str,
    keys: &'static str,
    /// What it repeats, once per line of the viewport.
    pub(crate) motion: Motion,
    /// Whether it extends the selections instead of moving them.
    pub(crate) select: bool,
}

const PAGE_COMMANDS: [PageCommand; 4] = [
    PageCommand {
        id: "ui.page_up",
        title: "Page up",
        keys: "pageup",
        motion: Motion::Up,
        select: false,
    },
    PageCommand {
        id: "ui.page_down",
        title: "Page down",
        keys: "pagedown",
        motion: Motion::Down,
        select: false,
    },
    PageCommand {
        id: "ui.select_page_up",
        title: "Select page up",
        keys: "shift-pageup",
        motion: Motion::Up,
        select: true,
    },
    PageCommand {
        id: "ui.select_page_down",
        title: "Select page down",
        keys: "shift-pagedown",
        motion: Motion::Down,
        select: true,
    },
];

/// Opens macOS's emoji picker (T-208).
pub(crate) const EMOJI_PICKER: &str = "ui.emoji_picker";

/// Types what is on the clipboard (T-209).
pub(crate) const PASTE: &str = "ui.paste";

pub(crate) const PASTE_LINES: &str = "ui.paste_lines";

pub(crate) const CUT: &str = "ui.cut";

/// The page command with id `id`, if it is one.
pub(crate) fn page_command(id: &str) -> Option<&'static PageCommand> {
    PAGE_COMMANDS.iter().find(|command| command.id == id)
}

/// A command only `helm-ui` can run: its id, its title, its keys, and what it
/// runs.
///
/// A command's function can't reach the window, so one that needs it does
/// nothing there, and `RootView` carries it out by its id after the dispatch.
type UiCommand = (&'static str, &'static str, &'static str, CommandFn);

fn ui_commands() -> impl Iterator<Item = UiCommand> {
    let pages = PAGE_COMMANDS.iter();
    pages
        .map(|command| (command.id, command.title, command.keys))
        .chain([
            (EMOJI_PICKER, "Emoji and symbols", "ctrl-cmd-space"),
            (PASTE, "Paste", "cmd-v"),
            // `keymap` binds the commands with no keys here.
            (PASTE_LINES, "Paste over lines", ""),
        ])
        .map(|(id, title, keys)| (id, title, keys, (|_| Ok(())) as CommandFn))
        .chain([
            (CUT, "Cut", "cmd-x", clipboard::cut as CommandFn),
            ("ui.copy", "Copy", "cmd-c", clipboard::copy),
            ("ui.cut_lines", "Cut lines", "", clipboard::cut_lines),
            ("ui.copy_lines", "Copy lines", "", clipboard::copy_lines),
            // What Vim's `:w` asks for, so both keymaps save the same way.
            ("ui.save", "Save", "cmd-s", |cx| {
                cx.requests.push(Request::Save {
                    path: None,
                    force: false,
                });
                Ok(())
            }),
        ])
}

/// The app's one dispatcher, with VS Code's keymap.
pub(crate) fn dispatcher() -> Dispatcher {
    let mut registry = CommandRegistry::with_vim_commands();
    for (id, title, _, run) in ui_commands() {
        registry
            .register(Command {
                id: id.into(),
                title,
                run,
            })
            .expect("a valid id, registered once");
    }
    Dispatcher::new(registry, keymap(false))
}

/// Vim's keymap or VS Code's, with the keys of `helm-ui`'s own commands.
pub(crate) fn keymap(vim: bool) -> Keymap {
    let mut keymap = if vim { vim::keymap() } else { vscode::keymap() };
    for (id, _, keys, _) in ui_commands().filter(|command| !command.2.is_empty()) {
        let binding = Binding::run(keys, id).expect("valid keys");
        keymap.bind(binding).expect("the binding names no mode");
    }
    if vim {
        // Once the selection is gone, so is visual mode.
        for (keys, id, mode, ends) in [
            ("cmd-x", CUT, vim::VISUAL, true),
            ("cmd-v", PASTE, vim::VISUAL, true),
            ("cmd-x", "ui.cut_lines", vim::VISUAL_LINE, true),
            ("cmd-c", "ui.copy_lines", vim::VISUAL_LINE, false),
            ("cmd-v", PASTE_LINES, vim::VISUAL_LINE, true),
        ] {
            let mut binding = Binding::run(keys, id).expect("valid keys").in_mode(mode);
            if ends {
                binding = binding.then_mode(vim::NORMAL);
            }
            keymap.bind(binding).expect("both are Vim's modes");
        }
    }
    keymap
}

/// The `helm-ui` command `keystroke` is bound to.
pub(crate) fn ui_command(keystroke: Keystroke) -> Option<&'static str> {
    let mut commands = ui_commands();
    let bound = |keys| Keystroke::parse(keys) == Ok(keystroke);
    commands
        .find(|command| bound(command.2))
        .map(|command| command.0)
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
