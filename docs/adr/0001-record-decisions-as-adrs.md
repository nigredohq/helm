# 0001. Record decisions as ADRs

- Status: Accepted
- Date: 2026-12-07
- Decided by: Khakha

## Context

Until 7 December 2026, Helm's decisions lived in three places: the Decisions table in `docs/plan.md`, answers quoted in task files and PR descriptions, and the claude.ai project chat. The chat is now archived in [docs/history/](../history/INDEX.md). An agent that needs to know why something is the way it is had to search all three.

## Decision

Each design call Khakha makes gets one file in `docs/adr/`, named `NNNN-short-title.md`, in the format of this file. ADRs 0002 to 0020 record the decisions made before this one, from the plan and the history.

- An ADR is never rewritten after it merges, except its Status line. A decision that reverses one gets a new ADR, and the old one's status becomes "Superseded by NNNN".
- An ADR quotes Khakha's words when they exist, and links to where they were said.
- The Decisions table in `docs/plan.md` stays the source of truth for the eleven decisions it holds. ADRs 0002 to 0009 restate them with their reasons and don't change them.
- A grant to edit a protected file is still quoted in the PR description, as AGENTS.md requires. An ADR adds to that and doesn't replace it.

## Consequences

- `docs/adr/` is under the protected `docs/**` path, so every PR that adds an ADR needs the `approved-protected` label. Khakha reviews each decision record anyway, so the label is the sign-off.
- CLAUDE.md points here instead of a single `docs/decisions.md` file.

## Sources

- Khakha's request on 7 December 2026 for a `docs/adr/` folder with one file per decision.
