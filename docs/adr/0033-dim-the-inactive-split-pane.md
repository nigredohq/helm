# 0033. Dim the inactive split pane

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

With two panes open, Helm has to show which one takes the keyboard. The first design gave the active pane a brighter border. That was thin in the framed layout, and the docked layout ([0031](0031-two-window-layouts-framed-by-default.md)) has no pane border to brighten.

## Decision

Helm dims the inactive pane. Khakha said "Go with the dimmed background and fainter code".

- The inactive pane and its active tab take the window's background color.
- The inactive pane's code is drawn at 70% opacity.
- The active pane keeps its usual look, with no brighter border.
- Both layouts work the same way.

## Consequences

- Code in the inactive pane is harder to read while the user types in the other one. Comments get faint, mostly in the light theme. Khakha saw this trade-off before choosing.
- A window with one pane never dims it.
- Phase 4 builds splits, so its task can cite this ADR.

## Sources

- The design thread with Khakha, 22 December 2026.
