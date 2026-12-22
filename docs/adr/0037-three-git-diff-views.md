# 0037. The git diff has three views, and the user can type in it

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

TG-4 asks for a diff view against HEAD and doesn't say how it looks or opens. Khakha compared one file inline, one file side by side, and every changed file in one tab. The recommendation was to leave the third for the agent phase.

## Decision

Helm has all three. Khakha said "I want all three variants".

- Clicking a file under Changed in the sidebar shows its diff inline, in the file's own tab.
- A switch in the bar above the code changes between inline and side by side. Helm remembers the last choice. The switch works in the every-file tab too.
- Clicking the Changed header opens every changed file in one tab, with unchanged lines folded.
- Escape or the bar's close button returns to the normal editor.
- The user can type in the working copy. Removed lines and the HEAD side are read-only.
- Added and removed lines have `+` and `-` signs as well as color. The words that changed inside a line have a darker background.

Khakha approved how the views open and close, and typing in the diff, with "Yes to all".

## Consequences

- The PRD doesn't change, because TG-4 already asks for the diff.
- Typing in the diff is a hot path. The diff is computed on a worker against a snapshot (NF-9), so the marks can lag behind the text by a moment.
- Side by side needs empty rows that aren't in the file, and inline needs removed lines that aren't in it. The editor view has to draw rows that have no line in the buffer.
- Escape already has other uses, such as leaving Vim's insert mode or dropping extra cursors. The task that builds the diff must say which comes first.
- Staging from the diff (TG-5) isn't part of this decision.

## Sources

- The design thread with Khakha, 22 December 2026.
- [prd.md](../prd.md), TG-4, TG-5 and NF-9.
