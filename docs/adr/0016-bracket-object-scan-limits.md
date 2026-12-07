# 0016. Bracket objects scan at most 1 MiB each way

- Status: Accepted. Extended by [0017](0017-bracket-forward-search.md).
- Date: 2026-11-28
- Decided by: Khakha

## Context

T-109's bracket objects scanned back to the start of the text when no pair enclosed the cursor. CI measured 4 to 8 ms on a 10 MB file, against NF-1's 5 ms keypress budget. PR #42 left four other questions open.

## Decision

Khakha's Stage 0 answers, implemented in T-114 (PR #45):

1. A bracket scan reads at most 1 MiB in each direction. A pair outside that window counts as no pair.
2. Repeated visual bracket objects (`va(a(`, `vi(i(`) grow to the next pair out, as in Vim.
3. A quote is escaped only when an odd number of backslashes comes right before it, as in Vim.
4. A put that would insert more than 1 GiB is refused silently until Phase 2's UI can show a message.

## Consequences

- `PAIR_SCAN` in `motion/vim/object.rs` is `1 << 20`. `MAX_PUT_BYTES` in `editor/vim.rs` is `1 << 30`.
- A bracket object reads at most 2 MiB per cursor.

## Sources

- `tasks/114-t109-followups.md`. PR #45.
- [Project chat, 28 November 2026](../history/project-chat/project-chat.md), "Stage 0: all five answers stand as written".
