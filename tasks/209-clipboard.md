# T-209: Clipboard and mouse

After: T-208.

## Goal

`cmd-x`, `cmd-c` and `cmd-v` work with the system clipboard and keep every byte, and `helm-ui` carries out T-109's `Request::SetClipboard` and keeps the `Session`'s clipboard registers current, so Vim's `"+y` and `"+p` share the same clipboard once T-211 turns Vim on.

PRD: ED-1 (a 1 MB round trip keeps every byte).

## Crates and public interface

Crates: `helm-ui`.

Changes below `helm-ui`: none for this task's scope. Pasting one piece per cursor (copy from three cursors, paste at three cursors) needs `Editor` to insert a different text at each selection, which it can't today: `Editor::insert` types one text at every cursor. That is a later `helm-editor` task, listed in out of scope.

What `helm-ui` adds:

- **Three commands**, `ui.cut`, `ui.copy` and `ui.paste`, registered and bound to `cmd-x`, `cmd-c` and `cmd-v` on `helm-ui`'s copy of the VS Code keymap, as T-205 set up.
  - Copy joins the text of every non-empty selection, in order, with the editor's `FileFormat::newline`, and pushes `Request::SetClipboard` with it. With only empty selections, it copies each cursor's whole line, line break included, as VS Code does.
  - Cut is copy, then `Editor::delete_backward`, which deletes non-empty selections as one transaction. With only cursors, cut first sets each cursor's whole line as its selection with `Editor::set_selections`, so undo puts back those line selections rather than the cursors. Getting the cursors back needs `Editor` to delete given ranges, a `helm-editor` change left out here.
  - Paste reads the clipboard and types it at every cursor through `Editor::insert`, replacing selections, as one undo step. It calls `Editor::end_undo_group` before and after the insert, which is how T-112 makes a paste its own step between two runs of typing. The text goes in exactly as it came: line breaks are not converted to the file's style, since ED-1's round trip and T-109's "pastes keep their bytes" rule both need the bytes unchanged (open question 1).
- **Carrying out `Request::SetClipboard`** writes the text to the general pasteboard through GPUI's clipboard API, as plain UTF-8 text, then calls `Session::set_clipboard` with the same text so T-109 knows Helm wrote it.
- **Keeping the clipboard registers current.** Before each key, `helm-ui` checks `NSPasteboard`'s `changeCount`, as `crates/helm-editor/src/session.rs` says, and calls `Session::set_clipboard` when the count changed. `changeCount` is an integer. Reading it is not a pasteboard read, so it fits NF-1. The pasteboard itself is read only when the count changed. The same check runs when the window becomes key. This is the default in question 2.

Clipboard reads and writes run on the UI thread. They are in-memory calls to the pasteboard server, not file IO, so NF-9 allows them **(guess)**; a 1 MB copy is timed below.

## Choices made and rejected

- **Check `changeCount` before each key, and read the pasteboard only when it changed.** `session.rs` already says this. Rejected: refresh only when the window becomes key and before `ui.paste`. That fails when another app copies while Helm stays focused and Vim `"+p` then inserts the stale text. `"+p` reads the `Session`. It does not go through `ui.paste`, and the window never lost focus.
- **Pasted bytes stay as they are.** Rejected: converting line breaks to the file's style in this task (question 1).
- **One text at every cursor, through `Editor::insert`.** Rejected: one piece per cursor, which needs a later `helm-editor` method.
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/clipboard.rs` (new, macOS only, GPUI test support with its test clipboard) | A 1 MB text with LF, CRLF, lone CR, every char width and a BOM char round-trips through copy and paste byte for byte (ED-1). Copy of several selections joins them with the file's newline, LF and CRLF. Copy and cut with only cursors take whole lines. Cut undoes in one step and restores the selections. Paste replaces selections and types at every cursor, and undoes in one step. `Request::SetClipboard` sent directly writes the clipboard and calls `set_clipboard`. A clipboard another app changes while Helm stays focused is seen before the next key: `changeCount` moved, so `helm-ui` reads the pasteboard and calls `set_clipboard`. Vim `"+p` then inserts the new text. The same refresh runs when the window becomes key. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |
| `crates/helm-ui/tests/clipboard_manual.md` (new) | Copy from Helm into TextEdit and back, from Safari into Helm, and a 1 MB paste from another app, checked by Khakha, on Khakha's Mac. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and the tests in `clipboard.rs`. Each of those tests is marked `#[ignore = "T-209: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs. `clipboard_manual.md` is a checklist, not a Rust test.

`clipboard.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback.

## Performance budget

None gated. The PR reports, labelled local, the time of a 1 MB copy and a 1 MB paste from key to buffer change, so Khakha can see whether a large paste blocks a frame. No spike number applies: the spike didn't use the clipboard.

## Out of scope

- **One piece per cursor.** VS Code pastes line `i` of the clipboard at cursor `i` when the counts match. T-109's registers already hold one piece per cursor for Vim. For VS Code this needs an `Editor` method that inserts a text per selection: a `helm-editor` task after T-109, which waits for the `helm-editor` chain.
- Rich text, images and file URLs on the clipboard. Helm reads and writes plain text only.
- `clipboard=unnamed` (Vim's unnamed register following the clipboard): a later setting, as T-109 says.

## Open questions for Khakha

1. **Line breaks on paste (default: kept as they are).** VS Code converts pasted line breaks to the file's style. T-104 left that conversion to `helm-editor`; T-109 then chose to keep pasted bytes for ED-1 and Vim. Should VS Code mode convert, and if so in `helm-editor` (a later task) or here?
2. **When to refresh the clipboard (default: check `changeCount` before each key).** `session.rs` says `helm-ui` checks `NSPasteboard`'s `changeCount` before it dispatches a key, and calls `Session::set_clipboard` when the count changed. `changeCount` is an integer, not a pasteboard read, so the check fits NF-1. The pasteboard is read only when the count changed. The other choice is to refresh only when the window becomes key and before `ui.paste`. That fails this case: another app copies while Helm stays focused, then Vim `"+p` inserts the stale text. `"+p` reads the `Session` and does not go through `ui.paste`, and the window never lost focus. Refreshing only while `"` is pending would miss a copy that arrives before the `"` key. The question does not block implementation. The spec takes the default until Khakha answers.

## Part 2: mouse (was T-210)

Khakha folded T-210 into this task on 17 December 2026 (ADR 0026). Both parts touch only `helm-ui`'s input handling and ran one after the other anyway. Part 2's tests and open questions keep their own numbering.

### Goal

The mouse places and extends selections in the editor view the way it does in VS Code on macOS: click places the cursor, drag selects, shift-click extends, Option-click adds a cursor, double-click selects a word and triple-click selects a line. Clicks land on the right byte across tabs, wide characters and emoji.

PRD: ED-3 (adding cursors with the mouse is part of multiple cursors).

### Crates and public interface

Crates: `helm-ui`.

Changes below `helm-ui`: none by default. A click sets selections through `Editor::set_selections` with `Selection` and `Selections` as T-105 made them. Double-click finds the word with T-107's word motions: place a cursor at the click, move it with `Motion::WordLeft` unless it is already at a word's start, then extend with `Motion::WordRight` **(guess: whether that matches VS Code's double-click on punctuation and between words is for the PR to check. If it doesn't, a word-range API from `helm-editor`, which keeps its word classes private, is a `helm-editor` change and this part waits for the `helm-editor` chain; open question 1)**.

What `helm-ui` adds:

- **Hit testing**, with no GPUI type: from a pixel position, T-206's scroll state and T-204's layout, the line under the point and the byte in it, using the shaped line's `ShapedLine::index_for_x` or `x_for_index` on the macOS side. A click past a line's end goes to the end, before its line break. A click on the right half of a wide char or a tab goes after it. A click below the last line goes to the end of the text.
- **Gestures**: click, drag (with the view scrolling when the drag leaves the top or bottom edge), shift-click and shift-drag extending the primary selection, Option-click adding a cursor and Option-drag adding a selection, double-click and double-click-drag by words, triple-click and triple-click-drag by lines, line break included.
- **Key state.** A click calls `KeyState::cancel` before it changes selections, so a half-typed chord or Vim operator doesn't apply to the new position.

### Choices made and rejected

- **Double-click builds a word from T-107's word motions inside `helm-ui`.** Rejected: a new public word-range function in `helm-editor`, unless the PR finds VS Code differs and Khakha asks for one (question 1).
- **Hit testing has no GPUI type.** The macOS side asks the shaped line for an x position. The pixel-to-byte rules themselves stay free of GPUI, so `hit_test.rs` runs on every platform.
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

### Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/hit_test.rs` (new, every platform) | Pixel to byte on ASCII, tabs at each stop, é, 中, 😀 and CRLF lines, the left and right half of each wide char, past the line end, above the first and below the last line, and with the view scrolled. |
| `crates/helm-ui/tests/mouse.rs` (new, macOS only, GPUI test support) | Simulated mouse events: click, drag forwards and backwards, shift-click extending either way, Option-click adding a second and third cursor and typing at all, Option-click on an existing cursor, double-click on a word, on punctuation, on a blank run and on 中文, triple-click on a middle line and on the last line, drag past the bottom edge scrolling. A click after `cmd-k` leaves no pending chord. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test is marked `#[ignore = "T-210: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

`mouse.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback. `hit_test.rs` runs on every platform and does not use that support.

### Performance budget

None. A click is one hit test on one visible line.

### Out of scope

- Drag and drop of text, middle-click paste, and right-click menus.
- Settling a clicked cursor onto a normal-mode position in Vim: T-211 checks it. Vim's commands already settle every cursor before they run (T-108), so a click that lands at a line's end in normal mode is settled by the next command; drawing it there until then is T-211's call.
- Column (box) selection with Option-Shift-drag.

### Open questions for Khakha

1. **Word range for double-click (default: built from T-107's word motions in `helm-ui`).** If the PR finds cases where that differs from VS Code, do you want a public word-range function in `helm-editor` (a `helm-editor` task after T-109), or accept the differences?
