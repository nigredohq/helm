# 0005. ropey is the text buffer, behind Helm's own trait

- Status: Accepted
- Date: 2026-10-13
- Decided by: Khakha

## Context

An editor needs a rope for cheap edits and snapshots in large files. ropey is mature and Helix ships it. A later swap to another rope should not ripple through every crate.

## Decision

`helm-text` wraps ropey in its own `TextBuffer` trait. No ropey type appears in `helm-text`'s public interface.

## Consequences

- ropey is pinned at `=1.6.1` with default features off, and with `cr_lines` and `simd` on, so line counting matches LSP (LF, CRLF and lone CR only).
- `TextBuffer::chunk_at` was added for T-107's cursor motions without exposing ropey ([0013](0013-task-speed-targets-are-review-aids.md)).
- Swapping the rope touches only `helm-text`.

## Sources

- `docs/plan.md`, Decisions table, "Text buffer" row. `crates/helm-text/Cargo.toml`.
- [Thread 02](../history/threads/02-helm-implementation-plan.md).
