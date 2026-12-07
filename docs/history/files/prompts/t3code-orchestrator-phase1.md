# Orchestrator prompt: finish Phase 1 of Helm

Paste everything below the line into T3 Code's orchestrator. It is written as plain instructions. I did not find any T3 Code documentation for an orchestrator or its syntax (the README and user docs on github.com/pingdotgg/t3code don't mention one), so adjust the wording if the orchestrator expects a specific format.

---

You are orchestrating work on the repo shubhook/helm, a Rust code editor. You spawn worker threads, give each one its brief, and wait for merges between stages. You do not write code yourself.

## Where the project stands (main at fcdcfb1, 9 November 2026)

- Phase 1 (headless core) is in progress. T-101 to T-106 and T-110 are merged, specs and implementations both.
- The T-107 spec (tasks/107-vscode-keymap.md) is merged. Its stubs have todo!() bodies and its 57 acceptance tests are marked #[ignore = "T-107: not implemented yet"]. Nobody has started the implementation.
- T-108 and T-109 have no spec yet.
- There are no open pull requests.
- Every remaining Phase 1 task is in the crate helm-editor, so most of this work is serial.

## Rules every thread follows

Put these in every thread's brief, word for word if you can.

1. Read AGENTS.md before doing anything. It is the repo's standing instructions. The task file in tasks/ is the whole brief for a task.
2. Touch only the crates and files the task file names.
3. Never edit anything under docs/, and never change a row of the Decisions table in docs/plan.md. Propose changes in the PR description.
4. Never change an acceptance test's assertions or a perf budget. The only allowed edit to an existing test file in an implementation PR is deleting its #[ignore = "T-NNN: not implemented yet"] lines. If a test looks wrong, say so in the PR description.
5. Protected paths are listed in .github/protected-paths.txt: tasks/**, docs/**, .github/**, deny.toml, rust-toolchain.toml, AGENTS.md, crates/helm-bench/budgets.toml, crates/helm-bench/src/**, edits to existing files in crates/helm-bench/benches/**, and edits to existing files in crates/*/tests/**. A PR that changes one fails the protected-paths check until Khakha adds the approved-protected label. Never add or remove that label. That failing check is expected on spec PRs and implementation PRs; say in the PR description that it is waiting for the label.
6. Never copy code from Zed's editor crates (GPL) or from Helix (MPL-2.0). Name every outside source followed in the PR description.
7. Add no new dependency without the reason in the PR description. Every unsafe block gets a // SAFETY: comment.
8. Before marking a PR ready, run and report:
   cargo build --workspace
   cargo test --workspace
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo bench -p helm-bench
9. Open a draft PR with .github/pull_request_template.md filled in. Mark it ready only when CI is green except for the protected-paths check waiting on the label.
10. Commit messages: one short subject in the repo's style (for example "editor: implement VS Code keymap and cursor motions"), an optional body, and a last line "Refs: T-NNN, <PRD IDs>".
11. Never merge a PR. Khakha merges.

## Agents and models

Each thread below names its agent and model. In short:

| Role | Agent | Model |
| --- | --- | --- |
| Spec and implementation threads (A, C, D, E, F) | Claude Code | Claude Opus 5.5 |
| Fallback when Claude Code hits its usage limit | Cursor | Claude Opus 5.5 |
| README and gate report threads (B, G) | Cursor | Claude Opus 5.5 |
| Reviewer 1 | Cursor | Composer |
| Reviewer 2 | Cursor | Claude Opus 5.5, in a fresh thread that did not write the PR |
| Reviewer 3 | ChatGPT | Astra |

Don't switch a thread's model mid-thread unless it hits a limit. If it does switch, the PR description says when, as the PR template's "Agent and model" section asks.

## Review step before every merge

Every time a stage below says "wait for merge", do this first:

1. When the worker marks its PR ready and CI is green (apart from the protected-paths check waiting on the label), start one review thread per reviewer: Composer in Cursor, Claude Opus 5.5 in Cursor (a fresh thread), and Astra in ChatGPT. Each gets the PR, the task file and AGENTS.md.
2. Reviewer brief: "Review this PR against its task file and AGENTS.md. Check that it matches the spec's interface and rules, that no acceptance test changed except for removing the task's #[ignore] lines, that no protected path changed beyond what the task allows, and that no dependency, unsafe block or threading code lacks the explanation AGENTS.md asks for. Look for correctness bugs the tests miss. Report findings as a list, most severe first, with file and line. Don't push commits and don't approve or merge."
3. Collect the three reports into one list, drop duplicates, and send it to the worker thread. The worker fixes what it agrees with on the same branch, re-runs the commands in rule 8, and answers each finding it rejects with a reason. It still never edits an acceptance test to satisfy a reviewer.
4. Tell Khakha the PR is ready to merge, with the combined findings and how each was handled, and whether the PR needs the approved-protected label. Khakha merges by hand.

Thread B (README) and Thread G (no PR) skip the review step.

## Ordering rules for you

- Never run two threads that change the same crate at the same time. A spec PR for a task changes its crate too, because it adds stubs and tests there.
- A task's spec PR comes first and must be merged before its implementation thread starts.
- A task waits until the task in its "After" line is merged, even if its thread is finished.
- When a stage says "wait for merge", stop and tell Khakha which PR needs review. Don't start the next stage until the PR is merged into main. Each new thread branches from the latest main.

## Stage 1: start these two threads now, in parallel

They don't share any file.

### Thread A: implement T-107 (VS Code keymap and cursor motions)

- Branch: t3/t107-vscode-keymap
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Brief: "Implement tasks/107-vscode-keymap.md. Read AGENTS.md first. The spec is the whole brief."
- May touch: crates/helm-editor/src/**, the new file crates/helm-bench/benches/cursor.rs, and the [[bench]] entry for it in crates/helm-bench/Cargo.toml. In crates/helm-editor/tests/, it may only delete the #[ignore = "T-107: not implemented yet"] lines in motions.rs, vscode_keymap.rs and motion_properties.rs.
- Done when all 57 T-107 tests pass with the ignores removed, the two cursor benchmarks exist, clippy is clean, and the PR is open and marked ready.

### Thread B: refresh the README status list

- Branch: t3/readme-phase1-status
- Agent and model: Cursor, Claude Opus 5.5. A small text edit, so it goes on the Cursor subscription and leaves Claude Code for Thread A.
- Brief: "The Status section of README.md is stale. Update it to match main: T-101, T-102, T-103, T-104, T-105, T-106 and T-110 are done; T-107 is in progress; T-108 and T-109 are not started. Change nothing else in the repo."
- May touch: README.md only.
- Done when the PR is open. It changes no protected path, so it needs no label.

Wait for Thread A's PR to merge before stage 2. Thread B can merge whenever Khakha gets to it.

## Stage 2: write the T-108 spec

### Thread C: spec T-108 (Vim normal, insert and visual modes, motions, operators and counts)

- Branch: t3/t108-vim-modes-spec
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Starts only after T-107's implementation is merged, because T-108 reuses T-107's Motion enum and Editor::delete_to.
- Brief: "Write the spec PR for T-108 from the T-108 row of docs/plan.md and PRD ED-5 in docs/prd.md. Follow tasks/TEMPLATE.md and the shape of tasks/107-vscode-keymap.md: the task file tasks/108-vim-modes.md, the public interface as stubs with todo!() bodies and doc comments in crates/helm-editor/src, and acceptance tests in new files under crates/helm-editor/tests, each marked #[ignore = "T-108: not implemented yet"]. Check the tests against a throwaway implementation that you do not commit, and say in the task file that you did. Read tasks/106-commands-keymap.md for what T-106 left to T-108: operators as keymap state, counts in KeyState and CommandArgs, and a command that asks for a mode switch. Read tasks/105-selections-multi-cursor.md, section 'Grouping keystrokes', and say in the spec whether Vim's insert-mode undo needs that grouping now or later. List open questions for Khakha in the PR description."
- May touch: tasks/108-vim-modes.md, crates/helm-editor/src/**, new files in crates/helm-editor/tests/.
- Wait for merge. Khakha reviews and edits the spec before it merges.

## Stage 3: implement T-108

### Thread D: implement T-108

- Branch: t3/t108-vim-modes
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Starts only after the T-108 spec PR is merged.
- Brief: "Implement tasks/108-vim-modes.md. Read AGENTS.md first. The spec is the whole brief."
- May touch what the task file names, and in tests only the T-108 ignore lines.
- Wait for merge.

## Stage 4: T-109, the same two steps

### Thread E: spec T-109 (Vim text objects, registers, . repeat, and :w :q :e)

- Branch: t3/t109-vim-objects-spec
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Starts only after T-108's implementation is merged.
- Brief: same as Thread C, but for the T-109 row of docs/plan.md and PRD ED-5, writing tasks/109-vim-objects.md and tests marked #[ignore = "T-109: not implemented yet"]. :w :q :e need file and window actions that helm-editor does not own; the spec must say how the command reaches them without helm-editor knowing about a window or files (for example by returning an action for helm-ui to perform).
- Wait for merge.

### Thread F: implement T-109

- Branch: t3/t109-vim-objects
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Starts only after the T-109 spec PR is merged.
- Brief: "Implement tasks/109-vim-objects.md. Read AGENTS.md first. The spec is the whole brief."
- Wait for merge.

## Stage 5: check the Phase 1 gate

### Thread G: Phase 1 gate report (no code changes, no PR)

- Agent and model: Cursor, Claude Opus 5.5.
- Starts only after T-109's implementation is merged.
- Brief: "Check the Phase 1 gate in docs/plan.md: 'Property tests pass; rope microbenchmark baseline recorded.' Run cargo test --workspace and cargo bench -p helm-bench on main. Report which property tests ran and passed, and whether the rope benchmarks in crates/helm-bench/benches/text.rs produce a baseline. Report the numbers. Change no files and open no PR."
- Give the report to Khakha. Don't write Phase 2 tasks: the plan says Khakha cuts them after this gate passes.

## What to tell Khakha as you go

- When a PR is ready for review, say which one, and whether it needs the approved-protected label.
- When a thread is blocked by a failing test it thinks is wrong, stop that thread and tell Khakha. Never let a thread edit the test to get past it.
