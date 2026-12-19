# 0012. A council of three agents reviews each spec and implementation PR

- Status: Superseded by [0025](0025-smaller-council-and-one-pr-for-ui-tasks.md). Seat changed by [0019](0019-grok-takes-cursors-council-seat.md).
- Date: 2026-11-09
- Decided by: Khakha

## Context

A model reviewing its own code shares its blind spots. Khakha wanted independent reviews before merging by hand.

## Decision

A spec PR or an implementation PR gets a council: three delegates in different agents each review the head and give an overall score, a performance score and a verdict, SATISFIED or NOT SATISFIED. Scores are never averaged to override an objection. The implementing agent fixes each finding, keeps it with a reason, or holds it for Khakha. An implementation PR goes round until all three are satisfied. A spec PR gets at most one round. PRs that only update the README or refresh the baseline get no council. If a PR merges before its round finishes, its open findings become a follow-up task.

## Consequences

- The seats have changed with what each agent could run. On 9 November 2026 they were Composer, Opus 5.5 and Astra. `docs/plan.md` names Claude Code, Codex and Cursor. Phase 1's councils ran Opus 5.5, GPT-6.1 Sol and Gemini 4 Argon.
- When a seat can't run, Khakha may waive it for one PR, as for PR #55 on 7 December 2026 ("for #55 skip the Grok review").
- T-111 and T-117 exist because PRs #38 and #49 merged before their councils finished.

## Sources

- `docs/plan.md`, "Council review".
- [Thread 10](../history/threads/10-next-step-and-t3-code-orchestrator-prompt.md), where Khakha added the review stage and named the models.
