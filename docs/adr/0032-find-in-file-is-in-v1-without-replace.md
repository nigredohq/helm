# 0032. Find in file is in v1, without replace

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

The PRD has a fuzzy file finder (FP-3) and project search (FP-4), but nothing for finding text in the open file. ED-4 promises the VS Code bindings only for the features in the PRD, so `cmd-f` had no requirement behind it.

## Decision

Find in file is in v1 as ED-10. Khakha approved the design with "Find in file is good, leave replace for later".

- The find bar is a strip under the pane's tabs. It pushes the code down and never covers a line.
- Every match is highlighted, and the current one stands out from the rest.
- The bar shows the match count and has buttons for previous, next, match case, whole word, regex and close.
- Return goes to the next match, Shift-Return to the previous one, and Escape closes the bar.

## Consequences

- Replace in the open file is out of scope for v1.
- NF-9 applies, so the search runs on a worker against a snapshot.
- How Vim's `/` and `n` relate to the bar is open. ED-5 doesn't name them.
- The phase that builds it isn't set.

## Sources

- The design thread with Khakha, 22 December 2026.
- [prd.md](../prd.md), ED-10.
