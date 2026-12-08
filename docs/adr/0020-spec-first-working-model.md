# 0020. Khakha writes the specs; agents implement

- Status: Accepted
- Date: 2026-12-07
- Decided by: Khakha

## Context

Through Phase 1, Khakha pasted orchestrator prompts that a coordinator wrote, and agents drafted the task specs. On 7 December 2026 Khakha moved the project from the claude.ai project to Claude Code and T3 Code and said: "I'm think of involving my self into the process of building this app more that just copy pasting prompts, I just wanna delegate the implementation part to AI".

## Decision

- Khakha writes each task spec in `tasks/` and makes the design calls.
- Agents implement only a task that has a spec Khakha wrote or approved. Before writing code, the agent posts a plan and waits for a go-ahead. When a spec is unclear, the agent asks, with options and a recommendation.
- An agent runs fmt, clippy, the tests, `cargo deny` and the benchmarks before calling a task done.
- Each design call goes in a new ADR ([0001](0001-record-decisions-as-adrs.md)).

## Consequences

- `CLAUDE.md` carries these rules for Claude Code. `AGENTS.md`'s loop is unchanged.
- `docs/plan.md`'s "In T3 Code" section still describes orchestrator threads that draft specs. It needs Khakha's update.
- The spec PR then implementation PR shape of [0011](0011-spec-pr-then-implementation-pr.md) stays.

## Sources

- [Project chat, 7 December 2026](../history/project-chat/project-chat.md).
- [docs/history/INDEX.md](../history/INDEX.md), "Working model".
