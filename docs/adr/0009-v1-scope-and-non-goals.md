# 0009. v1 scope and non-goals

- Status: Accepted
- Date: 2026-10-13
- Decided by: Khakha

## Context

A daily-driver editor can grow without end. v1 needs a fixed finish line.

## Decision

v1 is what `docs/prd.md` lists. It is done when Khakha does a week of real TypeScript, JavaScript, Go and Rust work in Helm without opening VS Code or Cursor, and NF-1 to NF-7 pass in CI. These are out of v1:

- plugins or extensions of any kind
- agent benchmarking (a later add-on with its own design)
- screen reader support
- a debugger, remote development and real-time collaboration
- Linux and Windows builds
- a settings UI and a theme marketplace
- languages beyond those in SY-1 and SY-2
- model calls made by Helm itself

## Consequences

- A phase starts only when the previous phase's gate passes. That keeps the plan from growing before v1 works.
- After v1, the likely next items are the Linux port, WASM plugins and a debugger.

## Sources

- `docs/plan.md`, Decisions table ("Agent benchmarking", "Screen reader support", "v1 scope" rows) and "Goals and non-goals". `docs/prd.md`, "Out of scope for v1" and "Release criteria".
- [Thread 02](../history/threads/02-helm-implementation-plan.md).
