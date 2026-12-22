# 0034. Project search is a floating panel, and floating panels dim the window

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

FP-4 asks for project search with regex, case and whole-word options, but doesn't say where the results go. Khakha compared results in the sidebar, in an editor tab and in a floating panel. The command palette and the file finder already float over the window, and neither dimmed it.

## Decision

Project search is a floating panel. Khakha said "3rd is good just dim the background", then "also fade the code".

- The left pane lists the files with their match counts. The right pane shows the selected file with every match highlighted. An earlier version listed the matching lines on the left too, and Khakha said "it has redundancy, see the left and right pane".
- Up and Down go to the previous and next match, and move into the next file after the last one.
- Return opens the file at the selected match and closes the panel. Clicking a file jumps to its first match.
- Reopening search brings back the last query and match.

Every floating panel dims the window the same way: a 30% black layer over the window, with the editor's code at 70% opacity. That covers project search, the command palette and the file finder.

Khakha approved the keys, the reopening and the dimming with "Move it to Agreed, and yes to the rest".

## Consequences

- The user can't scan matching lines from several files at once.
- NF-9 applies to the preview as well as the search. Loading and highlighting the selected file runs on a worker.
- The PRD doesn't change, because FP-4 already covers the search itself.
- Phase 4 builds project search and the file finder, so their tasks can cite this ADR.

## Sources

- The design thread with Khakha, 22 December 2026.
- [prd.md](../prd.md), FP-4 and NF-9.
