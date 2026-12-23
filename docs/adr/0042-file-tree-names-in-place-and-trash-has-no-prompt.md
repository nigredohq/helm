# 0042. The file tree names files in place, and Move to Trash doesn't ask first

- Status: Accepted
- Date: 2026-12-23
- Decided by: Khakha

## Context

FP-2 asks for a file tree with create, rename, delete and reveal. It doesn't say how the user reaches them, or whether a delete asks for confirmation.

## Decision

A right-click on a file or folder opens a menu with New File, New Folder, Rename, Reveal in Finder and Move to Trash. The clicked row gets an outline while the menu is open, because it can differ from the open file's row.

The user types a new file's name in the tree itself, in the row where the file will appear. Renaming works the same way. Khakha approved both screens with "All look good to me".

Delete moves the file to the macOS Trash, with no "are you sure" prompt. Asked whether to skip it, since the user can get the file back from the Trash, Khakha said "skip it".

If the file is open with unsaved edits, its tab stays open with the edits, so the user can still save them. If it has no unsaved edits, the tab closes. Khakha agreed with "Yes to all".

The menu shows `enter` beside Rename and `cmd-backspace` beside Move to Trash.

## Consequences

- FP-2 keeps its wording. Its "delete" means Move to Trash, and this adds no permanent delete.
- The two keys must act on the tree only while it has the keyboard, so they never reach a file while the user edits code.
- If the move to the Trash fails, for example on a volume without one, Helm must report the failure and leave the file where it is.
- Saving a tab whose file is in the Trash writes the file again at its old path. The copy in the Trash stays there.
- Open: what the tree shows when the typed name is already taken.

## Sources

- The design thread with Khakha, 23 December 2026.
- [prd.md](../prd.md), FP-2.
