# 0024. cargo-deny checks only the macOS and Linux targets

- Status: Accepted
- Date: 2026-12-17
- Decided by: Khakha

## Context

`deny.toml` named no `[graph]` targets, so cargo-deny checked gpui's dependencies for every platform. Three of the six license exceptions in [0021](0021-gpui-license-exceptions-by-name.md), `dwrote`, `libfuzzer-sys` and `tiny-keccak`, were there only for that. `cargo tree -e all --all-features -i <crate>` finds none of them for `aarch64-apple-darwin`, `x86_64-apple-darwin` or `x86_64-unknown-linux-gnu`. cargo-deny prunes the graph edge by edge, keeping an edge that any listed target needs, so it still reaches `tiny-keccak`: helm-ui needs gpui on macOS, and gpui needs `zed-xim` on Linux.

## Decision

Khakha approved the simplification audit's findings with "All the points sounds cool to me". `deny.toml` names those three targets under `[graph]`, and the `dwrote` and `libfuzzer-sys` exceptions are removed. `tiny-keccak` stays for the reason above, and `cbindgen`, `option-ext` and `hexf-parse` stay because the macOS build uses them.

## Consequences

- A gpui upgrade needs a new exception only for a crate that reaches a macOS or Linux build.
- Windows dependencies go unchecked. Windows isn't a target (plan.md, Decisions). A Windows port would add its target here.

## Sources

- The simplification audit (finding 2), 17 December 2026.
