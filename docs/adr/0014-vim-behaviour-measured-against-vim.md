# 0014. Vim behaviour comes from running Vim 9.1, and some differences stay

- Status: Accepted
- Date: 2026-10-13 (source rule), 2026-11-27 (kept differences)
- Decided by: Khakha

## Context

Other editors' Vim emulations are GPL or MPL code, and copying their behaviour risks copying their code ([0004](0004-dual-license-and-no-copied-editor-code.md)). Vim itself is the reference. T-111 ran 58 motion and count forms through Vim 9.1 on 20,000 random texts and found five kinds of difference from Helm, each at an edge such as the end of the text, an empty first line or a line of only blanks.

## Decision

- Vim behaviour comes from the task file, Vim's `:help`, and running Vim 9.1. Agents don't read another editor's Vim emulation, and name what they used in the PR.
- All five differences T-111 found stay as documented differences. Matching Vim would change behaviour pinned by `tests/vim_oracle.rs`. If one bites in daily use, it gets its own task.
- `crates/helm-editor/src/vim.rs`, "Measured against Vim", lists every kept difference with an example.

## Consequences

- T-114 and T-115 measured their rules in Vim 9.1 the same way ([0016](0016-bracket-object-scan-limits.md), [0017](0017-bracket-forward-search.md)).
- Visual-mode `d` and `c` weren't part of T-111's run.

## Sources

- `AGENTS.md`, "Rules". `crates/helm-editor/src/vim.rs`.
- [Project chat, 27 November 2026](../history/project-chat/project-chat.md), Khakha's answers on PR #41: "Keep all five kinds as listed differences".
