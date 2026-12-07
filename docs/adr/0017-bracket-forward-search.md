# 0017. Bracket objects follow Vim 9.1's forward search, in a follow-up task

- Status: Accepted. Implemented in PR #55, not yet merged.
- Date: 2026-11-28 (follow-up task), 2026-12-06 (benchmark and defaults)
- Decided by: Khakha

## Context

When no bracket pair encloses the cursor, Vim 9.1 uses the next pair after it, even on a later line: `di(` on `a |b (c) d` gives `a b () d`. Helm did nothing. All 286 differences in 3,000 random comparisons with Vim came from this one behaviour.

## Decision

- Follow Vim's forward search, within [0016](0016-bracket-object-scan-limits.md)'s 1 MiB window, as a new task, T-115. PR #45 kept it as a listed difference.
- The `di_paren_no_pair_10mb` benchmark becomes `di_paren_no_pair_either_way_10mb`, so it still measures its worst case: no pair inside the window in either direction. Khakha approved the benchmark diff and the defaults for T-115's five open questions on 6 December 2026: "Approved".
- Grant item 5, the stale-comment edits from PR #47, is unconfirmed and not in PR #55.

## Consequences

- Only a "no pair opened before the cursor" miss looks forward, as in Vim. Quote, word and paragraph objects don't change.
- The renamed benchmark shows as removed and new in `bench-compare`, so PR #55 gates neither name.

## Sources

- `tasks/115-bracket-forward-search.md` on PR #55's branch.
- [Project chat, 28 November 2026](../history/project-chat/project-chat.md), "Forward search for bracket objects".
