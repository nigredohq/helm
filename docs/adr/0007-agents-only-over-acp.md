# 0007. Agents connect only over ACP, each in its own process

- Status: Accepted
- Date: 2026-10-13
- Decided by: Khakha

## Context

Helm hosts coding agents while you edit. Building a model client into the editor would tie Helm to one vendor and put model traffic and memory in Helm's process. The Agent Client Protocol is spoken by Claude Code, Codex and Gemini CLI.

## Decision

Helm talks to agents only through ACP. Each agent runs as a child process. Helm makes no model calls itself.

## Consequences

- Phase 7 builds `helm-agent` as an ACP client. Agent edits arrive as diffs and apply as one transaction (AG-3, AG-4).
- An agent's memory and network traffic never count against Helm's own budgets (NF-4, NF-13).
- This is separate from the agents that build Helm. T3 Code, Claude Code, Codex and Grok write Helm's code. ACP is how agents work inside Helm once it ships.

## Sources

- `docs/plan.md`, Decisions table, "Agent integration" row. `docs/prd.md`, "Agent integration (AG)".
- [Thread 02](../history/threads/02-helm-implementation-plan.md).
