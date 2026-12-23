# 0046. Opening and saving, the cases T-207's spec left open

- Status: Accepted
- Date: 2026-12-23
- Decided by: Khakha

## Context

T-207's spec says a load error leaves an empty buffer with no path. For Vim's `:e path`, that would also throw away the file that was open. The spec doesn't say what Cmd+S does in a buffer with no file name, and it leaves the file dialog to Phase 4. It also doesn't cover typing during a load, or closing during a save.

## Decision

Khakha picked these answers:

- When opening another file fails: "Keep the open file". The option read: "The current file stays, and the error shows in the status line under the text. A failed load at launch still shows the error in the empty view." Rejected: an empty buffer for every failed load.
- For Cmd+S with no file name: "Show an error". The option read: "The status line says the buffer has no file name, the unsaved mark stays on, and the text is kept. Closing still asks, and Save there shows the same error." Rejected: a macOS save dialog.

Khakha also approved T-207's plan with "Go straight through". The plan named these:

- Keys don't edit while a file loads, because the loaded text would replace what they typed. The window can still be closed.
- Save in the prompt blocks typing until the save ends. If the save fails, the window stays open and shows the error.
- Closing during a save waits for that save.
- `Save` to another path overwrites a file that is already there. Vim's `:w path` refuses without `!`. T-211 can settle that.
- The spec's open questions keep their defaults. Closing the one window quits Helm. The saved point in the undo history waits until after Phase 2's gate. The UI-thread marker lives in `helm-project`, and there is no stall watchdog.

## Consequences

- Reloading a file that was deleted is a failed open, so the text stays. Opening any other missing path gives an empty buffer that the first save creates.
- A load or save that never ends, on a dead network drive for example, blocks typing or closing until the user force quits.
- macOS can still quit Helm without asking, from the Dock or at logout. gpui 0.2.2 gives an app no way to refuse. That is open.

## Sources

- Khakha's answers to the T-207 plan, 23 December 2026, recorded in [tasks/207-open-edit-save.md](../../tasks/207-open-edit-save.md).
- [0030](0030-helm-draws-the-save-prompt.md).
