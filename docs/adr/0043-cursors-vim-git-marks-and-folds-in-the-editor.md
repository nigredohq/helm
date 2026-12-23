# 0043. How several cursors, Vim, git marks and folds show in the editor

- Status: Accepted
- Date: 2026-12-23
- Decided by: Khakha

## Context

ED-3, ED-5, TG-3, SY-3 and SY-4 are Musts that add marks around the code. The PRD doesn't say how they look. [T-211](../../tasks/211-vim-in-window.md) already sets the Vim cursor shapes and what the status row shows.

## Decision

Khakha approved these screens with "All look good to me".

- **Several cursors.** Each match is selected and has its own cursor, and every line with a cursor is highlighted. The status row says "3 cursors" in place of the line and column.
- **Vim.** The mode name is at the left of the status row and half-typed keys such as `2d` are at the right. While the user types a command such as `:w`, it replaces the left side.
- **Git marks.** A bar at the editor's left edge is amber beside changed lines and green beside added lines. A red triangle points between the two lines where lines were deleted.
- **Folds.** Folded code shows as "…" on its first line, with an arrow beside the line number. The arrow for code that isn't folded appears only while the pointer is over the line numbers.
- **Matching brackets.** Both brackets get an outline.

## Consequences

- The PRD and T-211 don't change.
- Helm draws all of these on every frame, so `helm-ui` works only on the visible lines, and the git comparison runs off the UI thread (NF-9).
- Changed and added lines differ by color alone. A user who can't tell amber from green needs the diff view to separate them.
- Open: what clicking a git mark does.
- Open: how Vim's `/` relates to the find bar.

## Sources

- The design thread with Khakha, 23 December 2026.
- [prd.md](../prd.md), ED-3, ED-5, SY-3, SY-4, TG-3 and NF-9.
