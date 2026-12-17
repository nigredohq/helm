# 0023. PRs without code skip the Rust checks, and main's baseline file goes

- Status: Accepted
- Date: 2026-12-17
- Decided by: Khakha

## Context

Every PR ran the full `test` matrix and the bench pipeline, about 20 minutes on 8 bench runners, even when it changed only docs or task files. 17 of the 40 PRs before #73 changed no Rust or Cargo file.

`crates/helm-bench/baselines/main.toml` and `refresh.sh` (T-006) kept one main commit's numbers past the artifact's 90 days. No check read the file, and keeping it current took its own PRs (#44, #51). Phase 1's gate, which asked for a recorded baseline, passed on 8 December 2026.

## Decision

Khakha approved the simplification audit's findings with "All the points sounds cool to me".

- A PR whose changed files match none of `crates/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `rustfmt.toml` and `.github/workflows/ci.yml` skips the Rust steps of `test` and has no benchmarks to compare. The jobs still run and pass, so the required checks report. A push to main runs everything.
- `main.toml`, `refresh.sh` and the AGENTS.md rule about them are deleted. `bench-record` still stores each main commit's numbers as an artifact for 90 days.

## Consequences

- A docs-only PR's CI finishes in a few minutes.
- A change outside those paths that affects the build, such as a new config file, needs its path added to `CODE_PATHS` in `ci.yml`.
- Main's numbers older than 90 days are gone. A release can attach them if they are needed later.

## Sources

- The simplification audit (findings 1 and 6), 17 December 2026.
- [0010](0010-benchmarks-compare-base-and-head.md), whose `main.toml` bullet this replaces.
