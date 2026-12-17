# 0011. Every task is a spec PR, then an implementation PR, behind protected paths

- Status: Accepted. For tasks above `helm-editor`, partly superseded by [0025](0025-smaller-council-and-one-pr-for-ui-tasks.md)
- Date: 2026-10-13
- Decided by: Khakha

## Context

Agents write Helm's code, and an agent under pressure to pass can weaken its grader. Review time is the scarcest resource in the project.

## Decision

- Each task is a file in `tasks/`. Its spec PR adds the task file, the public interface with `todo!()` bodies, and the acceptance tests marked `#[ignore]`. It merges on its own.
- The implementation PR branches from that commit. Without a written grant, the only change it makes to the spec's tests is deleting the `#[ignore]` lines.
- A follow-up task, such as fixes for review findings, puts its task file and its work in one PR.
- `.github/protected-paths.txt` lists the grader: task files, docs, CI, toolchain, AGENTS.md, budgets, benchmark code and existing acceptance tests. A PR that changes one fails the `protected-paths` check until Khakha adds the `approved-protected` label. The check runs main's copy of the rules.
- The label grants nothing by itself. An edit to a protected file that the task file doesn't allow needs Khakha's written grant, quoted word for word in the PR. If a grant would need an assertion to change that it doesn't name, the agent stops and asks.

## Consequences

- Only Khakha adds or removes `approved-protected`.
- Docs-only PRs, such as this ADR's, need the label too.
- From 7 December 2026 Khakha writes the specs ([0020](0020-spec-first-working-model.md)). The two-PR shape stays.

## Sources

- `docs/plan.md`, "The loop for one task" and "Written grants". `AGENTS.md`, "Rules". `.github/protected-paths.txt`.
- [Thread 03](../history/threads/03-review-repo-setup-pick-next-step.md), Phase 0 (T-001 to T-005).
