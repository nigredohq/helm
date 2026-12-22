# 0038. The view follows every change, and a page is whole lines

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

T-206's spec leaves three cases open. The default window is 768 points high, which is 38.4 lines of 20 points, so "one viewport of lines" isn't a whole number. The spec doesn't say whether a cursor line that the window's edge cuts off is visible. It scrolls to the cursor when the head "moved outside" the viewport, but forward delete changes text without moving the head.

## Decision

Khakha picked these answers to the T-206 plan:

- "Whole lines that fit". The option read: "38 lines in the default window, and at least 1. The view scrolls by the same 38 lines, so the cursor stays on its screen row and Page Up from there undoes it." Rejected: rounding up to 39.
- "Counts as outside". The option read: "The next command that changes the text or selections scrolls until the cursor's line is one line inside the edge, so you never type on a half-hidden line." Rejected: scrolling only when the line is completely hidden.
- "Any text or cursor change". The option read: "Every key that changes the text or the selections brings the cursor back into view, so no edit happens off screen. A key that changes nothing doesn't scroll." Rejected: scrolling only when the cursor moves.

## Consequences

- Select All moves the primary head to the end of the text, so it scrolls there.
- Scrolling with the trackpad or a mouse wheel never moves the cursor, and the view stays where it was scrolled until a key changes something.
- T-211's Vim viewport keys are out of T-206's scope and can choose their own page size.

## Sources

- Khakha's answers to the T-206 plan, 22 December 2026, recorded in [tasks/206-scrolling.md](../../tasks/206-scrolling.md).
