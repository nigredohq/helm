# T-211: Vim in the window

After: T-207. T-207 is after T-206, and T-206 is after T-205, so the key path is already merged. This task draws the one-line status area from T-207, so it does not move ahead of T-206 to T-209. T-109's implementation, which this task builds on, is merged (PR #42), with Khakha's grants: the `CommandArgs::register` field, and option (a), so `vim::keymap()` and `with_vim_commands()` are the full Vim keymap and registry.

## Goal

`helm-ui` does what T-108 and T-109 left to it, so Vim mode works in the window: a setting that switches between the VS Code and Vim keymaps at runtime and closes every open undo group, a cursor shape per mode, visual-line mode drawn as whole lines, and the mode, pending count, register and command line shown. With T-207 and T-209 in place, `:w`, `:q`, `:e` and the `+` and `*` registers work through the requests those tasks carry out.

PRD: ED-5 (Vim mode usable in the window), ED-6 (switching in settings without a restart applies to the open editor), and the part of ST-1 that needs: the settings file with one setting in it.

## Crates and public interface

Crates: `helm` and `helm-ui`.

Changes below `helm-ui`: none. This task uses, unchanged: `Dispatcher::set_keymap` and `Dispatcher::sync`, `Editor::end_undo_group`, `KeyState::mode`, `KeyState::count`, `KeyState::operator`, `KeyState::register` and `KeyState::line`, `vim::keymap` and the mode ids in `vim`, and `Typing` on the active mode.

**The settings file** ([ADR 0048](../docs/adr/0048-vim-mode-is-a-setting.md)). `vim_mode = true` turns Vim on. It is off by default.

- The file is `$XDG_CONFIG_HOME/helm/settings.toml`, or `~/.config/helm/settings.toml` when that variable isn't set to an absolute path. `helm` works out the path and gives it to `helm-ui` in a new field, `RunOptions::settings`, with the function that parses the text. With `None`, `helm-ui` reads no settings.
- `helm_ui::settings::Settings` is the parsed file. `helm` parses the text and has the `toml` dependency, because a new dependency of `helm-ui` moves the code of every benchmark in `helm-bench`, and `bench` failed on that.
- `helm-ui` reads the file on a worker at launch, each time the window becomes active, and after each save Helm makes. So a change made in Helm applies on save, and one made in another app applies when the user comes back. Keys do nothing until the first read is done, as they do while a file loads, so none runs in the wrong keymap.
- A missing file means the defaults. A key Helm doesn't know is ignored.
- A file that doesn't parse, that can't be read, or whose `vim_mode` isn't `true` or `false` changes nothing, and the status row says why until a read works (ST-1).

Every switch runs in this order, before the next key: `Dispatcher::set_keymap`, then `Editor::end_undo_group` on every open editor, then `Dispatcher::sync` on every editor's `KeyState`. This is the order T-108's rules and its `vim_keymap.rs` three-undo-steps test assume. T-112 is merged (PR #49). The dispatcher sets the editor's undo grouping from the keymap before a command runs, and T-112 keeps T-108's rule: `end_undo_group` is still what ends the group when a switch keeps the grouping. Each keymap copy keeps `helm-ui`'s own bindings (save, clipboard, page keys) added with `Keymap::bind`.

**Drawing per mode.** T-204's view reads the editor's `KeyState::mode` when it draws:

- **Cursor shape.** A block on the char at the visual cursor in `vim::NORMAL`, `vim::VISUAL`, `vim::VISUAL_LINE` and the pending modes. A bar in `vim::INSERT`, in T-109's command-line mode, and in VS Code. In visual modes the block sits on the char at the head end, which for a forward selection is the char just before the head byte, since T-108 stores a visual selection as the bytes it covers. On the empty last line or an empty line, the block is one space wide.
- **Visual-line mode** draws each selection as whole lines, from the start of its first line to the end of its last line with the line break, while the stored selection stays charwise as T-108 decided.
- **A clicked cursor in normal mode** at a line's end (T-209, Part 2) draws on the last char of that line, which is where T-108's settling will put it on the next command.

**Status area.** In Vim the status row is always there. It follows the canvas's `VimStatus`:

- At the left, the mode: Normal, Insert, Visual or Visual line, in `ink`. A pending operator doesn't change it. While T-109's command line is open, `:` and `KeyState::line` with a cursor take its place.
- After that, the last error, in `removed`: a save or open that failed, a `CommandError::Ex`, or the settings file. An `Ex` error goes away with the next key.
- At the right, the pending keys as typed, such as `2d` or `"a2y`, in the editor's font.

In VS Code the row is there only for an error, as before. This task does not invent a second status area so it can start before T-207.

**`:w path`.** Without `!`, it doesn't replace a file that is already there, unless that is the buffer's own. The status row says so, as Vim's E13 does. `:w! path` replaces it.

**Typed text in non-typing modes.** T-208's committed IME text and every typed key go through `dispatch_in`, so in `vim::NORMAL` they do nothing, as the keymap's `Typing` says. This task tests it.

## Choices made and rejected

- **After T-207, because the status area is T-207's.** Rejected: moving this task ahead of T-206 to T-209. An earlier Vim window would need its own status line.
- **Switch order is `set_keymap`, then `end_undo_group` on every editor, then `sync`.** That is the order T-108's three-undo-steps test assumes.
- **Vim mode is a setting, with no toggle key and no `--keymap` flag (question 1).** Rejected: the key `cmd-k cmd-v`, which this file had before.
- **The settings are read again when the window becomes active and after a save.** Rejected: watching the file, which needs a new dependency and a thread for a file that changes a few times a year.
- **`vim_mode = true`, a yes or no.** Rejected: `keymap = "vim"`. The keybindings file (ST-1) can bring other keymaps later.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/keymap_switch.rs` (new, macOS only, GPUI test support) | T-108's three-undo-steps scenario through the window: in Vim, an insert left open (`ihello`), switch to VS Code, type `abc`, switch to Vim, `x`: three `u` (or `cmd-z`) steps undo them one at a time, and an open group never swallows the next keymap's typing. `vim_mode = true` starts in normal mode. A change to the file applies when the window becomes active and when Helm saves the file. A broken file shows an error and keeps the last good settings. A missing file means VS Code. A switch mid-chord or mid-count drops it. `helm-ui`'s own bindings work in both keymaps after any number of switches. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |
| `crates/helm/src/settings.rs` (unit tests, every platform) | Its `parse` for an empty text, `true`, `false`, an unknown key, a value of another type and broken TOML. |
| `crates/helm-ui/tests/vim_drawing.rs` (new, macOS only) | The cursor shape for every mode of both keymaps. The block's position in a forward and a backward visual selection, on an empty line, on the empty last line, on 中 and on 😀. Visual-line drawing covering whole lines for a selection inside one line and across three, with CRLF. The status text for `2d`, `"a`, `"a2y`, `:w foo` while typing, and an ex error. IME text committed in normal mode leaving the buffer unchanged. The file starts with `#![cfg(target_os = "macos")]`, for the same reason as `keymap_switch.rs`. |
| `crates/helm-ui/tests/vim_requests.rs` (new, macOS only) | With T-207 and T-209 merged: `:w<CR>` saves, `:w other<CR>` saves to another path and refuses one that exists, `:w! other<CR>` replaces it, `:q<CR>` on a modified buffer asks and `:q!<CR>` doesn't, `:e!<CR>` reloads, `"+yy` writes the clipboard, and text copied outside Helm comes back with `"+p` after the window becomes key. The file starts with `#![cfg(target_os = "macos")]`, for the same reason. |

This task is one draft PR ([ADR 0025](../docs/adr/0025-smaller-council-and-one-pr-for-ui-tasks.md)). `vim_requests.rs` exists only if T-209 has merged before this task; otherwise those tests move to T-209's follow-up. T-207 is already merged before this task starts.

`keymap_switch.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback. `vim_drawing.rs` and `vim_requests.rs` do not use that support. They still need the `cfg` attribute.

## Performance budget

None new. T-213's NF-1 run types in VS Code mode; the PR reports, labelled local, the same run in Vim insert mode so the two can be compared. T-108's `vim/` benchmarks keep the command's share in check.

## Out of scope

- Other settings, the keybindings file, a command that opens the settings file, and Settings in the menu (ST-1).
- A keymap command for the palette, which ADR 0036 asks for. There is no palette yet (ST-3).
- Visual mode from a mouse drag. A drag in normal mode selects, and the next key settles the cursor.
- Vim's viewport keys (`ctrl-d` and the rest): need the viewport in `helm-editor`, a later `helm-editor` task.
- A message for a put refused by T-109's 1 GiB limit (PR #42). Such a put, like `99999999999999999999p`, settles the cursors and returns `Ok(None)` with no error, so `helm-ui` can't tell it from an empty register and shows nothing; Vim says E1240. Showing it needs `helm-editor` to signal the refusal, such as a `CommandError` variant, which is a `helm-editor` change for a later task.
- `timeoutlen` for chords, relative line numbers, and Vim's showcmd beyond the status line above.

## Open questions for Khakha

1. **The toggle key.** Answered on 25 December 2026: "It should be an option in the settings to toggle Vim mode." So there is no key.
2. **Order (default: after T-207).** The status area is T-207's, so this task waits for T-207. It does not move ahead of T-206 to T-209. Starting it right after T-205 would need a status line of its own, which this spec rejects. The question does not block implementation. The spec takes the default until Khakha answers.
