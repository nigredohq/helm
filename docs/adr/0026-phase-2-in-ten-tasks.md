# 0026. Phase 2 in ten tasks, with one tool for startup and memory

- Status: Accepted
- Date: 2026-12-17
- Decided by: Khakha

## Context

Phase 2 had 13 tasks, so 26 PRs under the spec-then-implementation model. Three were small or overlapped with another task: T-212's UI-thread assertion guards the load and save that T-207 first calls, T-210's mouse ran right after T-209's clipboard in the same `helm-ui` input code, and T-203 built a macOS measurement job that T-213 then extended. T-203 also planned `hyperfine` and `footprint` while `bench/compare/winwatch.swift` already measures launch to first window and process-tree `phys_footprint`.

## Decision

Khakha approved the simplification audit's findings with "All the points sounds cool to me".

- T-212 becomes Part 2 of T-207. T-210 becomes Part 2 of T-209. T-203 becomes Part 0 of T-213. The three files are deleted and their IDs are not reused.
- T-213 measures NF-3 and NF-4 with `bench/compare/winwatch.swift` alone. No `hyperfine` install, no `footprint` parsing. `docs/prd.md`'s "How CI measures it" column for NF-3 and NF-4 says so.

## Consequences

- Phase 2 is 10 tasks. With [0025](0025-smaller-council-and-one-pr-for-ui-tasks.md), most of them are one PR each.
- Startup and memory get no CI gate until T-213. Before then they are measured locally with `bench/compare/`, labelled local.
- winwatch's first window can come before the first frame is drawn. With `--exit-after-first-frame`, T-213 checks how close the two are and reports it.

## Sources

- The simplification audit (finding 7), 17 December 2026.
