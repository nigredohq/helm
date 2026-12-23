# 0041. A notice about a file is a bar under the tabs, not a dialog

- Status: Accepted
- Date: 2026-12-23
- Decided by: Khakha

## Context

Three Musts need Helm to tell the user something about the open file. FP-6 asks for a conflict prompt, FP-7 turns syntax off above a size limit, and ST-1 asks for an error when the settings file is invalid. None says how the message looks.

A file can change on disk while the user types. A dialog that takes the keyboard at that moment could read a stray Return as an answer.

## Decision

All three use one bar between the tabs and the code. It pushes the code down, so it never covers a line, and it doesn't take the keyboard. Khakha approved the three screens with "All look good to me".

- **Changed on disk.** "save.rs changed on disk. You have unsaved edits here.", with an amber triangle and three buttons: Compare, Reload and Keep Mine. Reload has red text because it drops the user's edits.
- **Large file.** "This file is 118 MB, so syntax colors are off." The user can close it.
- **Mistake in the settings file.** "Helm is still using your last working settings. Fix line 5 and save to apply these." The error itself shows at the end of its line, as in [ADR 0039](0039-errors-at-line-end-and-a-problems-tab.md), so the bar has no red cross of its own.

While the conflict bar is showing, a save writes nothing until the user picks Reload or Keep Mine, so Helm never overwrites the other version by accident. Khakha agreed with "Yes to all".

## Consequences

- FP-6, FP-7 and ST-1 keep their wording. The bar is the "conflict prompt" FP-6 asks for.
- The save prompt from [ADR 0030](0030-helm-draws-the-save-prompt.md) stays a dialog. It answers something the user just did.
- Compare needs a view of the user's edits against the file on disk. The diff views in [ADR 0037](0037-three-git-diff-views.md) compare against git, so the task must say how it reuses them.
- `:w` and any other way to save follow the same rule as `cmd-s`.
- Open: how the keyboard reaches the buttons.
- Open: the size limit for a large file. The 118 MB in the drawing is an example.

## Sources

- The design thread with Khakha, 23 December 2026.
- [prd.md](../prd.md), FP-6, FP-7 and ST-1.
