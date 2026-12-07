# 0003. macOS first, Linux second

- Status: Accepted
- Date: 2026-10-13
- Decided by: Khakha

## Context

Helm's one v1 user works on macOS. Linux is the next platform worth supporting, and Windows isn't planned.

## Decision

v1 ships on macOS 14 or later on Apple silicon (NF-11). The headless crates run their tests on macOS and Linux CI from Phase 0, so the Linux port after v1 only has to cover the window, fonts and input.

## Consequences

- CI's `test` job runs on `ubuntu-latest` and `macos-latest`.
- Phase 2's measurements of startup, memory and frame time need a macOS runner that can present a Metal frame. PR #54's T-201 checks whether the standard runner can.
- Intel Macs are untested.

## Sources

- `docs/plan.md`, Decisions table, "First OS" row. `docs/prd.md`, NF-11.
- [Thread 02](../history/threads/02-helm-implementation-plan.md).
