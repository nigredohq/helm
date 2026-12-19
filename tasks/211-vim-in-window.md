# T-211: Vim in the window

After: T-207. T-207 is after T-206, and T-206 is after T-205, so the key path is already merged. This task draws the one-line status area from T-207, so it does not move ahead of T-206 to T-209. T-109's implementation, which this task builds on, is merged (PR #42), with Khakha's grants: the `CommandArgs::register` field, and option (a), so `vim::keymap()` and `with_vim_commands()` are the full Vim keymap and registry.

## Goal

`helm-ui` does what T-108 and T-109 left to it, so Vim mode works in the window: a way to switch between the VS Code and Vim keymaps at runtime that closes every open undo group, a cursor shape per mode, visual-line mode drawn as whole lines, and the mode, pending count, register and command line shown. With T-207 and T-209 in place, `:w`, `:q`, `:e` and the `+` and `*` registers work through the requests those tasks carry out.

PRD: ED-5 (Vim mode usable in the window), ED-6 (switching without a restart applies to the open editor).

## Crates and public interface

Crates: `helm` and `helm-ui`.

Changes below `helm-ui`: none. This task uses, unchanged: `Dispatcher::set_keymap` and `Dispatcher::sync`, `Editor::end_undo_group`, `KeyState::mode`, `KeyState::count`, `KeyState::operator`, `KeyState::register` and `KeyState::line`, `vim::keymap` and the mode ids in `vim`, and `Typing` on the active mode.

**Switching keymaps.** There is no settings file in Phase 2 (ST-1 is later), so two triggers stand in for it:

- `helm --keymap vim` or `--keymap vscode` picks the keymap at launch. VS Code is the default.
- A `helm-ui` command, `ui.toggle_keymap`, switches between the two at runtime. It is bound to a key in both keymaps on `helm-ui`'s copies (`cmd-k cmd-v` **(guess at the key)**), since T-107's tests pin VS Code's bindings and T-108's `vim_keymap.rs`, as granted for T-109, pins Vim's full keymap.

Every switch, from either trigger, runs in this order, before the next key: `Dispatcher::set_keymap`, then `Editor::end_undo_group` on every open editor, then `Dispatcher::sync` on every editor's `KeyState`. This is the order T-108's rules and its `vim_keymap.rs` three-undo-steps test assume. T-112 is merged (PR #49). The dispatcher sets the editor's undo grouping from the keymap before a command runs, and T-112 keeps T-108's rule: `end_undo_group` is still what ends the group when a switch keeps the grouping. Each keymap copy keeps `helm-ui`'s own bindings (save, clipboard, page keys, the toggle) added with `Keymap::bind`.

**Drawing per mode.** T-204's view reads the editor's `KeyState::mode` when it draws:

- **Cursor shape.** A block on the char at the visual cursor in `vim::NORMAL`, `vim::VISUAL`, `vim::VISUAL_LINE` and the pending modes. A bar in `vim::INSERT`, in T-109's command-line mode, and in VS Code. In visual modes the block sits on the char at the head end, which for a forward selection is the char just before the head byte, since T-108 stores a visual selection as the bytes it covers. On the empty last line or an empty line, the block is one space wide.
- **Visual-line mode** draws each selection as whole lines, from the start of its first line to the end of its last line with the line break, while the stored selection stays charwise as T-108 decided.
- **A clicked cursor in normal mode** at a line's end (T-209, Part 2) draws on the last char of that line, which is where T-108's settling will put it on the next command.

**Status area.** The one-line status area from T-207 shows, in Vim, the mode name, the pending count and operator as typed (`2d`), the pending register (`"a`), and while T-109's command line is open, `:` followed by `KeyState::line`. A `CommandError::Ex` shows its error there. In VS Code it shows nothing new. This task does not invent a second status area so it can start before T-207.

**Typed text in non-typing modes.** T-208's committed IME text and every typed key go through `dispatch_in`, so in `vim::NORMAL` they do nothing, as the keymap's `Typing` says. This task tests it.

## Choices made and rejected

- **After T-207, because the status area is T-207's.** Rejected: moving this task ahead of T-206 to T-209. An earlier Vim window would need its own status line.
- **Switch order is `set_keymap`, then `end_undo_group` on every editor, then `sync`.** That is the order T-108's three-undo-steps test assumes.
- **The toggle key is `cmd-k cmd-v` on both keymap copies until Khakha picks another (question 1).** Rejected: editing the pinned bindings in `vscode.rs` or `vim_keymap.rs`.
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/keymap_switch.rs` (new, macOS only, GPUI test support) | T-108's three-undo-steps scenario through the window: in Vim, an insert left open (`ihello`), toggle to VS Code, type `abc`, toggle to Vim, `x`: three `u` (or `cmd-z`) steps undo them one at a time, and an open group never swallows the next keymap's typing. `--keymap vim` starts in normal mode. A switch mid-chord or mid-count drops it. `helm-ui`'s own bindings work in both keymaps after any number of switches. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |
| `crates/helm-ui/tests/vim_drawing.rs` (new, macOS only) | The cursor shape for every mode of both keymaps. The block's position in a forward and a backward visual selection, on an empty line, on the empty last line, on 中 and on 😀. Visual-line drawing covering whole lines for a selection inside one line and across three, with CRLF. The status text for `2d`, `"a`, `"a2y`, `:w foo` while typing, and an ex error. IME text committed in normal mode leaving the buffer unchanged. The file starts with `#![cfg(target_os = "macos")]`, for the same reason as `keymap_switch.rs`. |
| `crates/helm-ui/tests/vim_requests.rs` (new, macOS only) | With T-207 and T-209 merged: `:w<CR>` saves, `:w other<CR>` saves to another path, `:q<CR>` on a modified buffer asks and `:q!<CR>` doesn't, `:e!<CR>` reloads, `"+yy` writes the clipboard, and text copied outside Helm comes back with `"+p` after the window becomes key. The file starts with `#![cfg(target_os = "macos")]`, for the same reason. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test is marked `#[ignore = "T-211: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs. `vim_requests.rs` exists only if T-209 has merged before this task; otherwise those tests move to T-209's follow-up. T-207 is already merged before this task starts.

`keymap_switch.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback. `vim_drawing.rs` and `vim_requests.rs` do not use that support. They still need the `cfg` attribute.

## Performance budget

None new. T-213's NF-1 run types in VS Code mode; the PR reports, labelled local, the same run in Vim insert mode so the two can be compared. T-108's `vim/` benchmarks keep the command's share in check.

## Out of scope

- The settings file and keybindings file, and switching from them (ST-1): a later task, which reuses this task's switch order unchanged.
- Vim's viewport keys (`ctrl-d` and the rest): need the viewport in `helm-editor`, a later `helm-editor` task.
- A message for a put refused by T-109's 1 GiB limit (PR #42). Such a put, like `99999999999999999999p`, settles the cursors and returns `Ok(None)` with no error, so `helm-ui` can't tell it from an empty register and shows nothing; Vim says E1240. Showing it needs `helm-editor` to signal the refusal, such as a `CommandError` variant, which is a `helm-editor` change for a later task.
- `timeoutlen` for chords, relative line numbers, and Vim's showcmd beyond the status line above.

## Open questions for Khakha

1. **The toggle key (default: `cmd-k cmd-v` on both keymaps).** Any key you prefer, or none until ST-1?
2. **Order (default: after T-207).** The status area is T-207's, so this task waits for T-207. It does not move ahead of T-206 to T-209. Starting it right after T-205 would need a status line of its own, which this spec rejects. The question does not block implementation. The spec takes the default until Khakha answers.
