# T-210: Mouse: click, drag, shift-click, Option-click and word and line clicks

After: T-209.

## Goal

The mouse places and extends selections in the editor view the way it does in VS Code on macOS: click places the cursor, drag selects, shift-click extends, Option-click adds a cursor, double-click selects a word and triple-click selects a line. Clicks land on the right byte across tabs, wide characters and emoji.

PRD: ED-3 (adding cursors with the mouse is part of multiple cursors).

## Crates and public interface

Crates: `helm-ui`.

Changes below `helm-ui`: none by default. A click sets selections through `Editor::set_selections` with `Selection` and `Selections` as T-105 made them. Double-click finds the word with T-107's word motions: place a cursor at the click, move it with `Motion::WordLeft` unless it is already at a word's start, then extend with `Motion::WordRight` **(guess: whether that matches VS Code's double-click on punctuation and between words is for the PR to check. If it doesn't, a word-range API from `helm-editor`, which keeps its word classes private, is a `helm-editor` change and this part waits for the `helm-editor` chain; open question 1)**.

What `helm-ui` adds:

- **Hit testing**, with no GPUI type: from a pixel position, T-206's scroll state and T-204's layout, the line under the point and the byte in it, using the shaped line's `ShapedLine::index_for_x` or `x_for_index` on the macOS side. A click past a line's end goes to the end, before its line break. A click on the right half of a wide char or a tab goes after it. A click below the last line goes to the end of the text.
- **Gestures**: click, drag (with the view scrolling when the drag leaves the top or bottom edge), shift-click and shift-drag extending the primary selection, Option-click adding a cursor and Option-drag adding a selection, double-click and double-click-drag by words, triple-click and triple-click-drag by lines, line break included.
- **Key state.** A click calls `KeyState::cancel` before it changes selections, so a half-typed chord or Vim operator doesn't apply to the new position.

## Choices made and rejected

- **Double-click builds a word from T-107's word motions inside `helm-ui`.** Rejected: a new public word-range function in `helm-editor`, unless the PR finds VS Code differs and Khakha asks for one (question 1).
- **Hit testing has no GPUI type.** The macOS side asks the shaped line for an x position. The pixel-to-byte rules themselves stay free of GPUI, so `hit_test.rs` runs on every platform.
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/hit_test.rs` (new, every platform) | Pixel to byte on ASCII, tabs at each stop, é, 中, 😀 and CRLF lines, the left and right half of each wide char, past the line end, above the first and below the last line, and with the view scrolled. |
| `crates/helm-ui/tests/mouse.rs` (new, macOS only, GPUI test support) | Simulated mouse events: click, drag forwards and backwards, shift-click extending either way, Option-click adding a second and third cursor and typing at all, Option-click on an existing cursor, double-click on a word, on punctuation, on a blank run and on 中文, triple-click on a middle line and on the last line, drag past the bottom edge scrolling. A click after `cmd-k` leaves no pending chord. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test is marked `#[ignore = "T-210: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

`mouse.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback. `hit_test.rs` runs on every platform and does not use that support.

## Performance budget

None. A click is one hit test on one visible line.

## Out of scope

- Drag and drop of text, middle-click paste, and right-click menus.
- Settling a clicked cursor onto a normal-mode position in Vim: T-211 checks it. Vim's commands already settle every cursor before they run (T-108), so a click that lands at a line's end in normal mode is settled by the next command; drawing it there until then is T-211's call.
- Column (box) selection with Option-Shift-drag.

## Open questions for Khakha

1. **Word range for double-click (default: built from T-107's word motions in `helm-ui`).** If the PR finds cases where that differs from VS Code, do you want a public word-range function in `helm-editor` (a `helm-editor` task after T-109), or accept the differences?
