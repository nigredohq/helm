# 0002. GPUI is the UI toolkit, pinned, and only helm-ui uses it

- Status: Accepted
- Date: 2026-10-13
- Decided by: Khakha

## Context

Helm needs GPU rendering to meet its keypress and frame-time targets (NF-1, NF-2). The `gpui` crate is Apache-2.0 and published on crates.io, at 0.2.2 on 13 October 2026. Zed's editor crates around it are GPL. GPUI changes as Zed changes.

## Decision

Helm uses GPUI, pinned to one version. Only `helm-ui` depends on it. No crate below `helm-ui` knows a window exists, and no GPUI type appears in another crate's public interface. Upgrading GPUI is its own task.

## Consequences

- Everything below `helm-ui` is tested headless on macOS and Linux CI. Phase 1 shipped the whole editing engine with no window.
- A GPUI upgrade, or a switch to another toolkit such as Floem, touches one crate.
- Depending on `gpui` brings its dependency tree under `cargo-deny`. PR #54 found MPL-2.0 and CC0 crates in that tree, which need a decision before T-201.

## Sources

- `docs/plan.md`, Decisions table, "UI toolkit" row, and Risks, "GPUI moves with Zed".
- [Thread 02](../history/threads/02-helm-implementation-plan.md), where Khakha answered the eleven decisions.
