# 0004. MIT OR Apache-2.0, and no code copied from GPL or MPL editors

- Status: Accepted
- Date: 2026-10-13
- Decided by: Khakha

## Context

Rust projects usually offer MIT or Apache-2.0 at the user's choice. Zed's editor crates are GPL and Helix is MPL-2.0. Both are in coding agents' training data.

## Decision

Helm is licensed MIT OR Apache-2.0. `cargo-deny` rejects copyleft dependencies through the allowlist in `deny.toml`. Agents copy no code from Zed's editor crates or Helix, and name every outside source they followed in the PR description (NF-12).

## Consequences

- `LICENSE-MIT` and `LICENSE-APACHE` sit at the repo root, and `Cargo.toml` sets `license = "MIT OR Apache-2.0"`. There is no single `LICENSE` file. GitHub detects both licenses from the two files, and a third file would make that detection ambiguous.
- Any `deny.toml` exception goes in its own PR for Khakha to approve. GPUI's tree needs at least one (see [0002](0002-gpui-only-in-helm-ui.md)).
- The no-copy rule covers pasted snippets that `cargo-deny` can't see. Only the source list in each PR and review enforce it.

## Sources

- `docs/plan.md`, Decisions table, "License" row, and Risks, "Agents may reproduce copyleft code".
- [Thread 02](../history/threads/02-helm-implementation-plan.md).
