# 0047. The Phase 2 gate run waits for line numbers

- Status: Accepted
- Date: 2026-12-23
- Decided by: Khakha

## Context

T-215 adds line numbers and the current line's highlight to Phase 2 ([0045](0045-window-look-joins-phase-2.md)). T-213 measures frame time and keypress to pixel, and its run decides the Phase 2 gate. `docs/plan.md` has T-213 wait for T-208, T-209 and T-211 only. PR #92 left open whether it also waits for T-215.

## Decision

It does. Khakha said "yes T-213 waits for T-215".

## Consequences

- The gate run times an editor that draws numbers and the highlight in every frame.
- The gate run can't start until T-215 merges, so T-215 is now on the way to Phase 3.
- `docs/plan.md`'s row for T-213, and the paragraph under the table, need T-215 added. That file is protected, so the change needs the `approved-protected` label.

## Sources

- The thread with Khakha, 23 December 2026.
- PR #92, which asked the question.
- [tasks/215-line-numbers.md](../../tasks/215-line-numbers.md).
