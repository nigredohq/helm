# T-207: Open, edit and save one file

After: T-202 and T-206.

## Goal

`helm <path>` opens that file in the window, the user edits it, and a save key writes it back with T-202's atomic save, off the UI thread. The window shows when the buffer has unsaved changes and asks before closing it. `helm-ui` carries out three of T-109's requests, `Save`, `Close` and `Open`, so Vim's `:w`, `:q` and `:e` work through the same code once T-211 turns Vim on. This is the "open, edit and save one file" of Phase 2's scope.

PRD: ED-7 (the saved bytes are the buffer encoded with its own `FileFormat`), NF-8 (temp file and rename, and no close without asking), NF-9 (load and save run on a worker).

## Crates and public interface

Crates: `helm` and `helm-ui`.

Changes below `helm-ui`: none. The modified marker compares the buffer's `Version` with the version at the last load or save. Versions are never reused, so undoing back to the saved text leaves the marker on. Clearing it then needs a saved point in `helm-text`'s undo history, a `helm-text` change for a later task (open question 2).

**`helm`.** Takes zero or one positional path (keeping whatever T-203 chose). It hands the path to `helm-ui`'s options. A path that doesn't exist opens an empty buffer with `FileFormat::default()`, and the first save creates the file. Relative paths resolve against the working directory at launch.

**`helm-ui`.** One window, one buffer, one editor:

- **Open.** The window opens at once with an empty view. There is one load: `helm-project`'s load from T-202. It runs on a worker. In this task `helm-ui` calls it, on GPUI's background executor, to open a file. `helm` only passes the path. T-203 is the other caller, and there `helm` calls the load for the measurement. The text replaces the empty buffer when it arrives. The UI thread never waits on it. A load error (directory, permission, not UTF-8) shows as a line of text in the view, and the buffer stays empty and unsaved with no path.
- **Save.** A `helm-ui` command `ui.save`, bound to `cmd-s` on `helm-ui`'s copy of the VS Code keymap, pushes `Request::Save { path: None, force: false }`, the request Vim's `:w` makes, so both keymaps take one route. Carrying out a `Save` takes a snapshot of the text and the editor's `FileFormat`, runs T-202's save on the background executor, and on success records the snapshot's version as saved. `Save` with a path writes there and makes it the buffer's path. A save while another is running waits for it, then saves the newer text. The user keeps typing during a save.
- **Close.** `Request::Close { force: false }` and the window's close button ask before discarding a modified buffer, with a native sheet: Save, Don't Save, Cancel. `force: true` closes without asking. Closing the one window quits Helm.
- **Open.** `Request::Open { path, force }` replaces the one buffer with the file at `path`, asking first if the buffer is modified and `force` is false. `Open` with no path reloads the current file. Opening a second file in tabs is Phase 4.
- **Status.** The window title shows the file name, with `•` while modified. A failed save shows its error in a one-line status area under the text and leaves the marker on. T-211 draws Vim's mode line in that same area, so T-211 is after this task.

## Choices made and rejected

- **`helm-ui` calls T-202's load on the background executor.** `helm` passes the path and does not call the load here. Rejected: loading on the UI thread. Rejected: a second load function.
- **`ui.save` carries out `Request::Save`.** Vim's `:w` makes that same request, so both keymaps take one route. Rejected: a save command id that `helm-editor` would have to agree.
- **The first-frame check uses the thread hook, or a load that blocks until after the first frame.** Rejected: asserting that stderr prints `first frame` before `loaded`. A fast worker read can print `loaded` first on a correct run.
- **The modified marker stays on when undo returns to the saved text.** Clearing it needs a saved point in `helm-text`. Rejected: that `helm-text` change in this task (question 2).
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm/tests/open.rs` (new, macOS only) | `helm <file> --exit-after-first-frame` exits 0 for an existing file, a missing file and a directory. The UI thread never waits on the load. The test shows that with the thread hook from `no_ui_wait.rs`, or with a test load that blocks until after the first frame. It does not compare the order of the `first frame` and `loaded` lines. A fast worker read can print `loaded` first on a correct run. |
| `crates/helm-ui/tests/save.rs` (new, macOS only, GPUI test support) | Open T-202's fixture and CRLF, lone CR, mixed and BOM files, type, `cmd-s`: the bytes on disk equal the buffer's text encoded with its `FileFormat`. Saving with no edits leaves the bytes unchanged (ED-7). A missing path is created on first save. A save into a read-only directory shows an error and keeps the marker. Typing during a save lands in the buffer and keeps the marker. `Request::Save` with a path, `Request::Open` with and without a path, and `Request::Close` with and without `force`, sent directly, each do what this spec says, including the prompt for a modified buffer. The marker turns on at the first edit and off after a save. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |
| `crates/helm-ui/tests/no_ui_wait.rs` (new, macOS only) | Load and save never run on the UI thread: a test-only hook records the thread each one ran on, and the test compares it with the UI thread's id. T-212 adds the debug assertion in its own new test file, so this file never needs editing. The file starts with `#![cfg(target_os = "macos")]`, for the same reason as `save.rs`. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test is marked `#[ignore = "T-207: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

`save.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback. `no_ui_wait.rs` does not use that support. It still needs the `cfg` attribute. `open.rs` lives under `crates/helm/tests/`, not under `crates/helm-ui/tests/`. It does not link `gpui`. It still starts with `#![cfg(target_os = "macos")]`, because the same `cargo test --workspace` run on `ubuntu-latest` would otherwise run a test that needs the macOS window.

The `open.rs` run needs a Metal frame on the standard `macos-latest` runner. T-201 proves that frame presents, or T-201 stops and asks Khakha, and this test waits for that.

## Performance budget

None new. T-202's `project/` benchmarks cover the IO, and T-203's NF-3 job must not regress: opening a file can't delay the first frame. The spike was a local try of GPUI. Its code is not in this repo. It loaded a 10k-line text on a worker while the window opened and still reached the frame callback in a median 179.15 ms (local). That is evidence that a worker load can finish inside a startup of that size. NF-3 itself measures an empty window, so the 179.15 ms does not stand in for an NF-3 result. T-201 says what the spike measured.

## Out of scope

- Tabs, a second file, folders and the open dialog (FP-1, FP-5): Phase 4. Phase 2 opens one file from the command line.
- Reload on outside changes (FP-6) and hot exit (FP-9): Phase 4.
- Clearing the marker when undo returns to the saved text: needs `helm-text` (open question 2).
- Format on save (LS-6): Phase 5.

## Open questions for Khakha

1. **`:q` with one window (default: quits Helm).** T-109's `Close` closes the editor and leaves the window to `helm-ui`. With one buffer per window, closing it closes the window, and the last window quits. Keep, or leave an empty window open?
2. **The saved point.** Does Khakha want a `helm-text` task for a saved point in the undo history before Phase 2's gate, or after? It isn't needed for the gate. The spec leaves it until after.
