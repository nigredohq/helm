# 0010. Benchmarks run in CI and compare each PR's base and head on one runner

- Status: Accepted. Its `main.toml` bullet is superseded by [0023](0023-skip-checks-without-code-and-drop-the-baseline-file.md)
- Date: 2026-10-13 (no dedicated machine), 2026-10-13 (base against head), 2026-11-09 (sharding)
- Decided by: Khakha

## Context

A fast editor is the point of Helm, so speed needs a gate on every PR. There is no dedicated benchmark machine. Shared hosted runners vary by up to 1.8x on the same code, so fixed millisecond limits and comparisons with earlier runs give false failures. The plan first said "against a rolling baseline".

## Decision

- Benchmarks run in CI on hosted runners. No dedicated machine.
- Each PR's base commit and head commit run on the same runner, alternating for three rounds. `bench-compare` compares the fastest of each side's three medians against `crates/helm-bench/budgets.toml`, 5% by default. This replaced the rolling baseline.
- The bench job is split into shards that run in parallel (PR #35). A benchmark is only ever compared with itself on one machine.
- A benchmark that fails its budget isn't called noise until a controlled comparison says so: base and head built from the same benchmark file and run alternately, instructions counted, or compiled code compared function by function.
- `crates/helm-bench/baselines/main.toml` keeps one main commit's numbers past the artifact's 90 days (T-006). Only `refresh.sh <full sha>` updates it. No check reads it.

## Consequences

- No PR is ever compared with an older run.
- A PR that changes no code can still fail the bench on runner noise, as PRs #46, #50 and #52 did. The rule above decides what happens then.
- Every benchmark number in a PR names its source: a CI run, or "local".

## Sources

- `docs/plan.md`, Decisions table, "Perf hardware" row, and "Speed", "Regressions" and "Main's baseline" under "How agents do the work".
- [Thread 03](../history/threads/03-review-repo-setup-pick-next-step.md), the base-against-head design and the wording grant that replaced "rolling baseline".
- [Thread 11](../history/threads/11-faster-ci.md), sharding the bench job.
