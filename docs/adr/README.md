# Architecture decision records

Each file here records one design call: what was decided, why, and what follows from it. [0001](0001-record-decisions-as-adrs.md) sets the rules. In short:

- Khakha makes every decision. An agent writes the ADR in the PR that carries the work, quoting Khakha's words where they exist.
- An ADR is never rewritten after it merges, except its Status line. A reversal is a new ADR, and the old one becomes "Superseded by NNNN".
- `docs/plan.md`'s Decisions table stays the source of truth for its eleven rows. ADRs 0002 to 0009 restate them with reasons.
- This folder is under the protected `docs/**` path, so a PR that adds an ADR needs the `approved-protected` label.

## Index

| ADR | Decision | Date | Status |
| --- | --- | --- | --- |
| [0001](0001-record-decisions-as-adrs.md) | Record decisions as ADRs | 2026-12-07 | Accepted |
| [0002](0002-gpui-only-in-helm-ui.md) | GPUI is the UI toolkit, pinned, and only helm-ui uses it | 2026-10-13 | Accepted |
| [0003](0003-macos-first-linux-second.md) | macOS first, Linux second | 2026-10-13 | Accepted |
| [0004](0004-dual-license-and-no-copied-editor-code.md) | MIT OR Apache-2.0, and no code copied from GPL or MPL editors | 2026-10-13 | Accepted |
| [0005](0005-ropey-behind-a-helm-trait.md) | ropey is the text buffer, behind Helm's own trait | 2026-10-13 | Accepted |
| [0006](0006-vscode-and-vim-keymaps.md) | Ship both a VS Code keymap and a Vim keymap | 2026-10-13 | Accepted |
| [0007](0007-agents-only-over-acp.md) | Agents connect only over ACP, each in its own process | 2026-10-13 | Accepted |
| [0008](0008-public-repo-from-the-start.md) | The repository is public from the start | 2026-10-13 | Accepted |
| [0009](0009-v1-scope-and-non-goals.md) | v1 scope and non-goals | 2026-10-13 | Accepted |
| [0010](0010-benchmarks-compare-base-and-head.md) | Benchmarks run in CI and compare each PR's base and head on one runner | 2026-10-13 | Accepted, `main.toml` part superseded by 0023 |
| [0011](0011-spec-pr-then-implementation-pr.md) | Every task is a spec PR, then an implementation PR, behind protected paths | 2026-10-13 | Accepted |
| [0012](0012-council-review.md) | A council of three agents reviews each spec and implementation PR | 2026-11-09 | Accepted |
| [0013](0013-task-speed-targets-are-review-aids.md) | A task's speed target is a review aid, not a gate | 2026-11-09 | Accepted |
| [0014](0014-vim-behaviour-measured-against-vim.md) | Vim behaviour comes from running Vim 9.1, and some differences stay | 2026-11-27 | Accepted |
| [0015](0015-vscode-undo-grouping.md) | VS Code-mode typing groups into undo steps | 2026-11-28 | Accepted |
| [0016](0016-bracket-object-scan-limits.md) | Bracket objects scan at most 1 MiB each way | 2026-11-28 | Accepted |
| [0017](0017-bracket-forward-search.md) | Bracket objects follow Vim 9.1's forward search, in a follow-up task | 2026-11-28 | Accepted, PR #55 open |
| [0018](0018-editor-task-order.md) | Order of the remaining helm-editor tasks | 2026-11-28 | Accepted |
| [0019](0019-grok-takes-cursors-council-seat.md) | Grok takes Cursor's council seat and implements most tasks | 2026-12-05 | Accepted, PR #53 open |
| [0020](0020-spec-first-working-model.md) | Khakha writes the specs; agents implement | 2026-12-07 | Accepted |
| [0021](0021-gpui-license-exceptions-by-name.md) | gpui's non-permissive dependencies are allowed by name in deny.toml | 2026-12-14 | Accepted |
| [0022](0022-speed-memory-and-safety-rules.md) | Speed, memory and safety rules for agents | 2026-12-14 | Accepted |
| [0023](0023-skip-checks-without-code-and-drop-the-baseline-file.md) | PRs without code skip the Rust checks, and main's baseline file goes | 2026-12-17 | Accepted |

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
