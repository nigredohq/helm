# 0031. Two window layouts, framed by default

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

Khakha designed Helm's window on a design canvas and liked two arrangements of the same parts. In the framed layout the sidebar and each editor pane are bordered, rounded cards with a gap around them. In the docked layout the panels run edge to edge with one-pixel dividers. The PRD didn't mention either.

## Decision

Helm has both, and framed is the default. Khakha said "I think we should design both", and that the "user will choose which one they want". After seeing the screens, Khakha said "All docked screens are good, framed as default".

The PRD gets this as ST-4. The user switches in settings or from the command palette.

## Consequences

- `helm-ui` draws the same sidebar, tabs, fonts and colors in both layouts. Only borders, gaps and corner radii differ.
- Every later screen has to work in both layouts.
- The phase that builds the switch isn't set. Phase 4 builds the file tree, tabs and splits that the layouts arrange.

## Sources

- The design thread with Khakha, 22 December 2026.
- [prd.md](../prd.md), ST-4.
