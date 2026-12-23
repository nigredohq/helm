# 0045. The window's look joins Phase 2, before T-207

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

[0026](0026-phase-2-in-ten-tasks.md) set Phase 2's tasks, and none of them covers how the window looks. Khakha agreed the window's design on 22 December 2026, and `helm-ui` still draws a white background with fixed colors. T-207 adds the first designed screen, the save prompt, which would need colors of its own.

## Decision

Phase 2 gets one more task, T-214, between T-206 and T-207. It brings the light and dark colors, switching with macOS, and the framed editor card with the canvas's spacing. The settings file, the docked layout and empty sidebar or tab placeholders stay out.

Khakha was asked whether to add this task and said "yes, add it to Phase 2 and draft the spec".

The answers to the spec's three questions came on 23 December 2026 in a message sent through T3 Code. Khakha confirms them by merging this ADR.

- The title row uses the macOS system font: "use the macOS system font for the title row, no bundled Geist".
- Line numbers and the current line's highlight are a separate Phase 2 task, T-215: "leave line numbers and the current-line highlight out and add them as a separate Phase 2 task in the plan".
- T-214 may edit T-206's test in two places: "yes, T-214 may edit the two spots in T-206's scroll_view.rs test, no assertion changes".

## Consequences

- Phase 2 has 12 tasks. T-215 has no spec yet.
- T-207 waits for T-214, uses its colors, and draws the file name and the unsaved marker in its title row, because T-214 hides the native title.
- The title row's font differs from the canvas, which uses Geist.
- ST-2 and the framed half of ST-4 arrive in Phase 2. The docked layout and the switch still have no phase.

## Sources

- The thread with Khakha, 22 December 2026, and the message of 23 December 2026.
- [tasks/214-window-look.md](../../tasks/214-window-look.md).
- [0031](0031-two-window-layouts-framed-by-default.md).
