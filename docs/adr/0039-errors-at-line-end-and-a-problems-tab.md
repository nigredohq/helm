# 0039. Errors sit at the end of the line, and the problems list is a tab beside the terminal

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

LS-2 asks for diagnostics inline and in a problems list. It doesn't say how either looks. In the code, Khakha compared a message at the end of the line with an underline that shows its message on hover. For the list, Khakha compared a tab in the terminal panel with a floating panel like project search.

## Decision

The code uses both. Khakha said "A combination of A and B, normally A and when hover over the error we show the card".

- The code with the problem gets a wavy underline, and the short message sits at the end of its line.
- Hovering over the error opens a card with the full message, where it comes from, and the fix if the language server offers one.
- While the card is open, that line's own message hides, so the same sentence doesn't show twice.
- An error has a red cross and a warning an amber triangle. The shapes differ, so the kind doesn't depend on color alone.
- A setting turns the end-of-line messages off. The underlines and the card stay.

The problems list is a tab in the terminal panel, grouped by file. Khakha said "go with the tab beside the terminal". It stays open while the user fixes several problems. Clicking the count in the status bar opens it.

Khakha approved hiding the message and the setting with "Yes to all".

## Consequences

- The PRD gains ST-9 as a Should. LS-2 stays a Must and its wording doesn't change.
- The end-of-line messages are drawn on every frame, so `helm-ui` lays out only the ones on visible lines.
- A message that doesn't fit the editor's width ends in "…". The card and the list show all of it.
- The terminal panel must be able to hold a tab that isn't a shell. Phase 5 builds the language servers and Phase 6 the terminal, so the task for the list must say where the panel comes from.
- The card needs a way to open from the keyboard. That is still open.

## Sources

- The design thread with Khakha, 22 December 2026.
- [prd.md](../prd.md), LS-2, LS-5, TG-1 and ST-1.
- [ADR 0035](0035-terminal-position-tab-marks-and-font.md), for the terminal panel.
