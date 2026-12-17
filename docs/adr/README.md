# Architecture decision records

Each file here records one design call: what was decided, why, and what follows from it. [0001](0001-record-decisions-as-adrs.md) sets the rules. In short:

- Khakha makes every decision. An agent writes the ADR in the PR that carries the work, quoting Khakha's words where they exist.
- An ADR is never rewritten after it merges, except its Status line. A reversal is a new ADR, and the old one becomes "Superseded by NNNN".
- `docs/plan.md`'s Decisions table stays the source of truth for its eleven rows. ADRs 0002 to 0009 restate them with reasons.
- Adding an ADR needs no label. Editing a merged one, its Status line included, or this README needs the `approved-protected` label (`edit docs/adr/**` in `.github/protected-paths.txt`, [0027](0027-new-adrs-need-no-label.md)).

## Finding an ADR

There is no hand-kept index. The file names are numbered and say what each ADR decides, so `ls docs/adr` lists them in order, and each file's Status line says whether it still holds.

## Template

```markdown
# NNNN. Short title

- Status: Proposed | Accepted | Superseded by NNNN
- Date: YYYY-MM-DD
- Decided by: Khakha

## Context

What forced the decision, with numbers where there are any.

## Decision

What was decided. Quote Khakha's words where they exist.

## Consequences

What changes, what it costs, and what stays open.

## Sources

Where the decision was made: a PR, a task file, a thread.
```
