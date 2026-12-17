# 0027. A new ADR needs no label, and the ADR index goes

- Status: Accepted
- Date: 2026-12-17
- Decided by: Khakha

## Context

`.github/protected-paths.txt` had `any docs/**`, so a PR that only added an ADR needed the `approved-protected` label. The rule that matters for ADRs is that a merged one is never rewritten except its Status line, and no check enforced it. Adding an ADR also meant adding a row to the hand-kept index in `docs/adr/README.md`, an edit that would still need the label.

## Decision

Khakha approved the simplification audit's findings with "All the points sounds cool to me".

- `docs/**` becomes `any docs/*`, `any docs/history/**` and `edit docs/adr/**`. A new ADR file passes the check. Editing or deleting a merged ADR, its Status line included, or `docs/adr/README.md` needs the label.
- The index table in `docs/adr/README.md` is removed. `ls docs/adr` lists the ADRs in order, and each file's Status line says whether it holds.

## Consequences

- CI now enforces "never rewrite a merged ADR" for every line but the Status line, which still gets Khakha's label.
- Superseding an ADR still needs the label, because it edits the old ADR's Status line.
- Open PRs that add an index row drop that row when they rebase onto this change.

## Sources

- The simplification audit (finding 12), 17 December 2026.
