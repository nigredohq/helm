# 0049. A push to main without code skips the Rust checks and bench-record

- Status: Proposed
- Date: 2026-12-26
- Decided by: Khakha, when the PR that adds this merges

## Context

[0023](0023-skip-checks-without-code-and-drop-the-baseline-file.md) lets a PR with no code skip the Rust checks, and says "A push to main runs everything." 6 of the 12 merges to main from 19 to 25 December 2026 changed no file in `CODE_PATHS`. Each one ran `test` on both systems and about 10 minutes of `bench-record`, on code main had already checked.

## Decision

A push to main whose changed files match nothing in `CODE_PATHS` skips the Rust steps of `test` and the whole of `bench-record`. The comparison is with the commit main was on before the push. This replaces only the last sentence of 0023's first bullet.

## Consequences

- A docs-only commit has no `criterion-<sha>` artifact. Its numbers are those of the last commit that has one.
- If the previous push's checks failed or were cancelled, a docs-only push after it no longer runs them again. Rerun the earlier run instead.

## Sources

- The compute audit of 25 December 2026.
