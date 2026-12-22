# T-206: Scrolling, keeping the cursor in view, Page Up and Page Down

After: T-205.

## Goal

The editor view scrolls with the trackpad and mouse wheel, smoothly by pixels, clamped at both ends of the file. When a command moves the primary cursor out of view, the view scrolls just enough to show it. Page Up and Page Down move the cursor by one viewport of lines and scroll with it.

PRD: NF-2 (the scrolling T-213 measures frame time over).

## Crates and public interface

Crates: `helm-ui`, and `helm-bench` (a new file `crates/helm-bench/benches/ui_scroll.rs` and its `[[bench]]` entry only).

Changes below `helm-ui`: none. Page Up and Page Down are `helm-ui` commands (`ui.page_up`, `ui.page_down` and their `select_` forms), registered and bound as T-205 set up. Each repeats T-107's `Motion::Down` or `Motion::Up` through `Editor`'s cursor methods, once per line of the viewport's height, so goal columns carry through as they do for the arrow keys. T-107's cursor commands take no count, and Vim's counted `vim.down` settles cursors onto normal-mode positions, which is wrong in VS Code mode, so repeating is the only route with no `helm-editor` change. At 60 lines and one cursor that is 60 line lookups per key. VS Code's own keymap has no Page Up binding today, so `helm-ui` binds `pageup` and `pagedown` on its copy with `Keymap::bind`.

What `helm-ui` adds:

- **Scroll state** is `pub` and contains no GPUI type. `helm-ui`'s tests and `helm-bench` call it, so it is part of `helm-ui`'s public interface. `pub(crate)` would hide it from `helm-bench`. It holds a top line and a pixel offset into it. Applying a pixel delta moves both, keeps sub-pixel remainders so small trackpad deltas add up (the spike rounded each delta and dropped the rest), and clamps so the first line can't go below the top and the last line can't go above the bottom of the viewport. The spike was a local try of GPUI. Its code is not in this repo. T-201 says what it measured.
- **Keep in view**: after each dispatch, if the primary selection's head moved outside the viewport, scroll the least amount that puts it one line inside the edge. A head that was already visible never scrolls the view.
- **The GPUI side**: `on_scroll_wheel` with `ScrollDelta::pixel_delta`, the API the spike used, converting line-based wheel deltas with the line height.

Only visible lines are shaped and read, as in T-204, so scrolling cost doesn't grow with the file.

## Choices made and rejected

- **Scroll state is `pub` and contains no GPUI type.** It is part of `helm-ui`'s public interface because tests and `helm-bench` call it. Rejected: `pub(crate)`. Rejected: a GPUI type in that state.
- **Page Up and Page Down repeat `Motion::Down` or `Motion::Up` once per viewport line.** Rejected: a count on T-107's cursor commands. Rejected: Vim's counted `vim.down` in VS Code mode, which settles cursors onto normal-mode positions.
- **Keep sub-pixel remainders.** Rejected: rounding each delta away, which drops small trackpad movement.
- **The benchmark lives in `helm-bench`, in `ui_scroll.rs`.** This task touches `helm-bench`, not only `helm-ui`.
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/scroll.rs` (new, every platform) | Pixel deltas up and down, deltas smaller than a pixel adding up, clamping at the top and the bottom, a file shorter than the viewport never scrolling, and a resize keeping the top line. Keep in view for a head above, below and inside the viewport, and for the empty last line. |
| `crates/helm-ui/tests/scroll_view.rs` (new, macOS only, GPUI test support) | On T-202's fixture: `cmd-down` scrolls so the last line shows. `cmd-up` returns to the top. Page Down from the top moves the cursor one viewport down and scrolls by one viewport, and Page Up undoes it. Shift-Page Down selects. Simulated scroll-wheel events move the view and not the cursor. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test is marked `#[ignore = "T-206: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

`scroll_view.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback. `scroll.rs` runs on every platform and does not use that support.

## Performance budget

Add one benchmark to a new file `crates/helm-bench/benches/ui_scroll.rs`, group `ui_scroll`: `ui_scroll/scroll_10k_by_pixels`, which applies 1,000 small pixel deltas to the scroll state and runs T-204's layout for each, on T-202's fixture. No target; gated by the default 5%.

NF-2's frame time is measured in T-213. The spike gives no frame-time number to rely on. Its code is not in this repo.

## Out of scope

- Vim's viewport keys (`ctrl-d`, `ctrl-u`, `ctrl-f`, `ctrl-b`, `H`, `M`, `L`, `zz`). They need the viewport in `helm-editor`'s `CommandContext`, which is a `helm-editor` change for a later task.
- Scroll bars, a minimap, momentum tuning beyond what the platform sends, and horizontal scrolling (long lines run off the right edge until a later task).

## Open questions for Khakha

1. **One PR or two, and does implementation wait for approval of the spec commit?** ADR 0025 replaces this file's "own spec PR": one draft PR whose first commit is the spec. Answered 22 December 2026: Khakha approved the plan and picked "Go straight through", so for T-206 only, implementation doesn't wait for approval of that commit.
2. **How many lines is a page when the viewport isn't a whole number of lines?** Answered 22 December 2026: Khakha picked "Whole lines that fit", and at least 1. The view scrolls by the same number of lines, so the cursor keeps its row on the screen.
3. **Does a cursor line that an edge cuts off count as visible?** Answered 22 December 2026: Khakha picked "Counts as outside".
4. **When does the view scroll back to a cursor that the trackpad scrolled out of view?** Answered 22 December 2026: Khakha picked "Any text or cursor change", so forward delete scrolls back even though the head doesn't move. [ADR 0030](../docs/adr/0030-scrolling-follows-every-change-in-whole-line-pages.md) records answers 2 to 4.
