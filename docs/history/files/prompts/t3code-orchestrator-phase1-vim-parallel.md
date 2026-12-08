# Orchestrator prompt: finish Phase 1 (Vim) and prepare Phase 2 in parallel

Paste everything below the line into T3 Code's orchestrator. It follows the phase 1 prompt (t3code-orchestrator-phase1.md) and replaces it. As before, I found no documentation for T3 Code's orchestrator syntax, so adjust the wording if it expects a specific format.

Two notes before you paste it:

- The Phase 1 code that is left (T-108 and T-109) is all in helm-editor, and each step needs the one before it merged. That chain can't run in parallel under the plan's one-thread-per-crate rule. The parallel work is everything around it: the README, an early check of the Phase 1 gate, a draft of the T-109 task file, and two Phase 2 preparation streams that change nothing in the repo.
- Streams 4 and 5 (Phase 2 task draft and GPUI spike) go slightly ahead of plan.md, which says later phases get their task lists when Phase 1's gate passes. Neither one commits anything; Khakha still cuts Phase 2 after the gate. Delete those two streams if you'd rather not start them yet.

---

You are orchestrating work on the repo shubhook/helm, a Rust code editor. You spawn worker threads, give each one its brief, and wait for merges between stages. You do not write code yourself.

## Where the project stands (main at fce6dd7, 10 November 2026)

- Phase 1 (headless core) is in progress. T-101 to T-107 and T-110 are merged, specs and implementations both. No acceptance test in the repo is still marked #[ignore].
- T-107 added the Motion enum and Editor::delete_to, which T-108 reuses. With Khakha's scope grant it also added TextBuffer::chunk_at to helm-text.
- T-108 and T-109 have no spec yet.
- The README's Status section still says T-107 is in progress.
- There are no open pull requests.
- T-108 and T-109 are both in helm-editor, so their four steps (spec, implementation, spec, implementation) run one after another. Everything else in this prompt runs beside that chain.

## Rules every thread follows

Put these in every thread's brief, word for word if you can.

1. Read AGENTS.md before doing anything. It is the repo's standing instructions. The task file in tasks/ is the whole brief for a task.
2. Touch only the crates and files the task file names. If the work needs a change outside them (as T-107 needed TextBuffer::chunk_at in helm-text), stop, write the proposal in the PR description, and wait for Khakha's written grant. Put a granted change in its own commit and quote the grant in the PR description.
3. Never edit anything under docs/, and never change a row of the Decisions table in docs/plan.md. Propose changes in the PR description.
4. Never change an acceptance test's assertions or a perf budget. The only allowed edit to an existing test file in an implementation PR is deleting its #[ignore = "T-NNN: not implemented yet"] lines. New test files are fine. If a test looks wrong, say so in the PR description.
5. Protected paths are listed in .github/protected-paths.txt: tasks/**, docs/**, .github/**, deny.toml, rust-toolchain.toml, AGENTS.md, crates/helm-bench/budgets.toml, crates/helm-bench/src/**, edits to existing files in crates/helm-bench/benches/**, and edits to existing files in crates/*/tests/**. A PR that changes one fails the protected-paths check until Khakha adds the approved-protected label. Never add or remove that label. That failing check is expected on spec PRs and implementation PRs; say in the PR description that it is waiting for the label. On PR #34 the check also ended in startup_failure several times and passed later. If that happens, tell Khakha. Don't push empty commits or close and reopen the PR to retrigger it.
6. Never copy code from Zed's editor crates (GPL) or from Helix (MPL-2.0). Name every outside source followed in the PR description.
7. Add no new dependency without the reason in the PR description. Every unsafe block gets a // SAFETY: comment.
8. Speed claims come from measurements. Report CI numbers from the bench job's artifact when the task sets a target. Local numbers are labelled local. Don't call a measured cost a floor or a limit unless you can show it is one.
9. Before marking a PR ready, run and report:
   cargo build --workspace
   cargo test --workspace
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo bench -p helm-bench
10. Open a draft PR with .github/pull_request_template.md filled in. Mark it ready only when CI is green except for the protected-paths check waiting on the label.
11. Commit messages: one short subject in the repo's style (for example "editor: implement Vim modes, motions, operators and counts"), an optional body, and a last line "Refs: T-NNN, <PRD IDs>".
12. Never merge a PR. Khakha merges.

## Agents and models

| Role | Agent | Model |
| --- | --- | --- |
| Spec and implementation threads (A, D, E, F, G) | Claude Code | Claude Opus 5.5 |
| Fallback when Claude Code hits its usage limit | Cursor | Claude Opus 5.5 |
| README, gate and Phase 2 draft threads (B, C, H, Stream 4) | Cursor | Claude Opus 5.5 |
| GPUI spike (Stream 5) | Codex | GPT-6.1 Sol |
| Council delegate 1 | Claude Code | Claude Opus 5.5, high effort, a fresh thread that did not write the PR |
| Council delegate 2 | Codex | GPT-6.1 Sol, high effort |
| Council delegate 3 | Cursor | Gemini 4 Argon, high effort |

Don't switch a thread's model mid-thread unless it hits a limit. If it does switch, the PR description says when, as the PR template's "Agent and model" section asks.

## Council review before every merge

Every time a stage below says "wait for merge" on a code PR, do this first. It is the process PR #34 used.

1. When the worker marks its PR ready and CI is green (apart from the protected-paths check waiting on the label), start one review thread per council delegate. Each gets the PR, the task file and AGENTS.md.
2. Delegate brief: "Review this PR against its task file and AGENTS.md. Check that it matches the spec's interface and rules, that no acceptance test changed except for removing the task's #[ignore] lines, that no protected path changed beyond what the task or a quoted grant from Khakha allows, and that no dependency, unsafe block or threading code lacks the explanation AGENTS.md asks for. Look for correctness bugs the tests miss, and for work that grows faster than it should with input size. Report findings as a list, most severe first, with file and line. End with an overall score out of 10, a performance score out of 10, and SATISFIED or NOT SATISFIED. Don't push commits and don't approve or merge."
3. Collect the three reports into one list, drop duplicates, and send it to the worker thread. The worker fixes what it agrees with on the same branch, re-runs the commands in rule 9, and answers each finding it rejects with a reason. It still never edits an acceptance test to satisfy a reviewer.
4. Run another round on the new head until all three delegates are SATISFIED, or until two rounds in a row raise nothing new. Then the worker adds a "Council review" section to the PR description with a table of each delegate's scores per round and how each finding was handled. Scores are not averaged to override an objection.
5. Tell Khakha the PR is ready to merge, with the council outcome, and whether it needs the approved-protected label. Khakha merges by hand.

Spec PRs get one council round, aimed at the tests: whether they test what the PRD row asks for, and whether a wrong implementation could pass them. Khakha still edits the spec before it merges. Threads B, C, H and Streams 4 and 5 skip the council.

## Ordering rules for you

- Never run two threads that change the same crate at the same time. A spec PR for a task changes its crate too, because it adds stubs and tests there.
- A task's spec PR comes first and must be merged before its implementation thread starts.
- A task waits until the task in its "After" line is merged, even if its thread is finished.
- When a stage says "wait for merge", stop and tell Khakha which PR needs review. Don't start the next step of that stream until the PR is merged into main. Each new thread branches from the latest main.
- Khakha's laptop is an M2 with 8 GB. Don't run more than two threads that build the workspace or GPUI at the same time. Threads B, C, H and Stream 4 don't build much and can always run.

## The streams at a glance

| Stream | Threads | Touches | Depends on | Opens a PR |
| --- | --- | --- | --- | --- |
| 1. Vim (the critical path) | A, D, F, G | helm-editor, tasks/108 and 109, new bench files | each step on the previous merge | yes, four |
| 2. README | B, then H | README.md only | nothing; H after G merges | yes, two |
| 3. Gate check | C | nothing | nothing | no |
| 4. Phase 2 task draft | one thread | nothing in the repo | nothing | no |
| 5. GPUI spike | one thread | a throwaway branch, never pushed | nothing | no |
| T-109 design draft | E | tasks/109-vim-objects.md only, unpushed until F's step | starts when D starts | folds into F's PR |

Merge order on main: B (any time), A, then D, then F, then G, then H. Nothing in Streams 3 to 5 merges.

## Stage 1: start these five now, in parallel

None of them share a file.

### Thread A: spec T-108 (Vim normal, insert and visual modes, motions, operators and counts)

- Branch: t3/t108-vim-modes-spec
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Brief: "Write the spec PR for T-108 from the T-108 row of docs/plan.md and PRD ED-5 in docs/prd.md. Follow tasks/TEMPLATE.md and the shape of tasks/107-vscode-keymap.md: the task file tasks/108-vim-modes.md, the public interface as stubs with todo!() bodies and doc comments in crates/helm-editor/src, and acceptance tests in new files under crates/helm-editor/tests, each marked #[ignore = "T-108: not implemented yet"]. Check the tests against a throwaway implementation that you do not commit, and say in the task file that you did. Read tasks/106-commands-keymap.md for what T-106 left to T-108: operators as keymap state, counts in KeyState and CommandArgs, and a command that asks for a mode switch. Reuse T-107's Motion enum and Editor::delete_to (tasks/107-vscode-keymap.md, 'One Motion enum'); add Vim's motions as variants. Read tasks/105-selections-multi-cursor.md, section 'Grouping keystrokes', and tasks/110-amend-transactions.md, and say in the spec whether Vim's insert-mode undo uses BufferSet::amend now or later. If the spec sets a speed target, write it as a criterion mean on the CI ubuntu-latest bench job with a number, not as 'far under a millisecond' (T-107's wording needed Khakha to clarify it mid-PR). List open questions for Khakha in the PR description."
- May touch: tasks/108-vim-modes.md, crates/helm-editor/src/**, new files in crates/helm-editor/tests/, and new benchmark files in crates/helm-bench/benches/ with their [[bench]] entries.
- Council: one round on the tests. Then wait for merge. Khakha reviews and edits the spec before it merges.

### Thread B: refresh the README status list

- Branch: t3/readme-t107-done
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "The Status section of README.md is stale. Update it to match main: T-101 to T-107 and T-110 are done; T-108 is in progress; T-109 is not started. Change nothing else in the repo."
- May touch: README.md only.
- Done when the PR is open. It changes no protected path, so it needs no label. Khakha merges it whenever.

### Thread C: early check of the Phase 1 gate (no code changes, no PR)

- Agent and model: Cursor, Claude Opus 5.5.
- Why now: half of the gate is about helm-text and the rope benchmarks, which T-108 and T-109 don't touch. Finding a gap now gives it time to be fixed while the Vim chain runs.
- Brief: "Read the Phase 1 gate in docs/plan.md: 'Property tests pass; rope microbenchmark baseline recorded.' On main, run cargo test --workspace and list every property test (proptest) by crate and file, with pass or fail. Run cargo bench -p helm-bench and report the numbers for the rope benchmarks in crates/helm-bench/benches/text.rs. Then answer whether a baseline is 'recorded' anywhere today: CI compares each PR with its base commit on the same runner (see .github/workflows/ci.yml and crates/helm-bench/budgets.toml), so check whether any run stores rope numbers that last beyond the job, such as an artifact on main. If nothing records one, say what is missing and propose, in your report only, the smallest task that would record it. Change no files and open no PR."
- Give the report to Khakha. If it proposes a task, Khakha decides whether to cut it. Any such task touches .github/ or helm-bench, not helm-editor, so it can run beside the Vim chain.

### Stream 4: draft the Phase 2 task list (no repo changes)

- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Draft the Phase 2 task list for Khakha to edit. Phase 2 in docs/plan.md is 'GPUI window, text shaping, scrolling, input and IME; open, edit and save one file', with the gate 'Keypress, frame-time, startup and memory budgets met on a 10k-line file'. Read docs/plan.md, docs/prd.md (ED-1, ED-8, NF-1 to NF-7, NF-9), AGENTS.md and every file in tasks/ for how tasks are cut and sized. Write a table in the shape of the 'First tasks' table in docs/plan.md: ID (from T-201), task, crate, PRD IDs, After. Say for each task what its acceptance tests would check, and which tasks could run in parallel because they touch different crates. Phase 2 work sits mostly in helm-ui and helm; name any change it needs in helm-editor or helm-text, because those would wait for the Vim chain. Mark each guess as a guess. Return the draft as text. Write nothing to the repo and open no PR."
- Give the draft to Khakha. Don't turn it into task files. The plan says Khakha cuts Phase 2 after the Phase 1 gate passes.

### Stream 5: GPUI spike (throwaway, never pushed)

- Agent and model: Codex, GPT-6.1 Sol.
- Runs alongside Thread A only while the laptop has room (see the ordering rule on builds). If it would be the third thread building, start it when one finishes.
- Brief: "This is a throwaway experiment to inform Phase 2. Work in a local branch named spike/gpui-window and never push it or open a PR. In a new binary crate outside the workspace members (or a scratch copy of the repo), depend on gpui at the version the Decisions table in docs/plan.md pins, with the toolchain in rust-toolchain.toml. Open a macOS window, draw a few lines of monospace text from a helm_text::Buffer, and handle typed keys and IME composition well enough to see what GPUI's input API gives you. Report: whether it builds with the pinned toolchain and the license allowlist in deny.toml (run cargo deny check on the spike), clean build time, binary size, time from launch to first frame, resident memory with a 10k-line file, which GPUI APIs you used for text shaping, scrolling and IME, and anything that would push a GPUI type into another crate's public interface. Mark local measurements as local. Copy no code from Zed's editor crates; GPUI's own examples are Apache-2.0 and fine, but name each one you followed."
- Give the report to Khakha alongside Stream 4's draft.

Wait for Thread A's PR to merge before Stage 2. B, C, Stream 4 and Stream 5 don't block anything.

## Stage 2: implement T-108, and draft the T-109 task file beside it

### Thread D: implement T-108

- Branch: t3/t108-vim-modes
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Starts only after the T-108 spec PR is merged.
- Brief: "Implement tasks/108-vim-modes.md. Read AGENTS.md first. The spec is the whole brief."
- May touch what the task file names, and in tests only the T-108 ignore lines.
- Council, then wait for merge.

### Thread E: draft the T-109 task file (prose only)

- Branch: t3/t109-vim-objects-spec, local until Stage 3.
- Agent and model: Claude Code, Claude Opus 5.5. This is the same thread that becomes Thread F, so the context carries over.
- Starts when Thread D starts. It doesn't touch helm-editor, so it doesn't conflict with D.
- Brief: "Draft tasks/109-vim-objects.md from the T-109 row of docs/plan.md and PRD ED-5, against the merged T-108 spec and its stubs. Write only the task file for now: goal, interface in prose, the list of acceptance tests you will write, what is out of scope, and open questions. :w :q :e need file and window actions that helm-editor does not own; say how the command reaches them without helm-editor knowing about a window or files (for example by returning an action for helm-ui to perform). Registers need the system clipboard for '+' and '*' (ED-1); say how that reaches helm-ui the same way. Don't add stubs or tests yet, and don't push. When T-108's implementation merges, you'll be told to continue."
- Has no PR of its own.

Wait for Thread D's PR to merge before Stage 3.

## Stage 3: finish the T-109 spec

### Thread F: spec T-109 (Vim text objects, registers, . repeat, and :w :q :e)

- Same thread and branch as Thread E.
- Starts only after T-108's implementation is merged.
- Brief: "T-108 is merged. Bring main into your branch, update tasks/109-vim-objects.md for anything the implementation changed, then add the public interface as stubs with todo!() bodies and doc comments in crates/helm-editor/src and acceptance tests in new files under crates/helm-editor/tests, each marked #[ignore = "T-109: not implemented yet"]. Check the tests against a throwaway implementation that you do not commit, and say in the task file that you did. If the spec sets a speed target, write it as a criterion mean on the CI ubuntu-latest bench job with a number. Open the spec PR with open questions for Khakha in the description."
- May touch: tasks/109-vim-objects.md, crates/helm-editor/src/**, new files in crates/helm-editor/tests/, and new benchmark files in crates/helm-bench/benches/ with their [[bench]] entries.
- Council: one round on the tests. Then wait for merge.

## Stage 4: implement T-109

### Thread G: implement T-109

- Branch: t3/t109-vim-objects
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Starts only after the T-109 spec PR is merged.
- Brief: "Implement tasks/109-vim-objects.md. Read AGENTS.md first. The spec is the whole brief."
- Council, then wait for merge.

## Stage 5: close Phase 1

Start both when Thread G's PR is merged. They run in parallel.

### Thread H: final README status

- Branch: t3/readme-phase1-done
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Update the Status section of README.md: every Phase 1 task, T-101 to T-110, is done. Change nothing else in the repo."
- Done when the PR is open.

### Thread C again: Phase 1 gate report

- Agent and model: Cursor, Claude Opus 5.5. Use Thread C if it is still open, so it can compare with its early report.
- Brief: "Run the same gate check on the new main. Report which property tests ran and passed, the rope benchmark numbers, and whether a baseline is now recorded. Say what changed since your early report. Change no files and open no PR."
- Give the report to Khakha, with Stream 4's Phase 2 draft and Stream 5's spike report next to it. Don't write Phase 2 task files: Khakha cuts them after this gate passes.

## What to tell Khakha as you go

- When a PR is ready for review, say which one, the council outcome, and whether it needs the approved-protected label.
- When Thread C, Stream 4 or Stream 5 reports, pass the report on as it is.
- When a worker needs a change outside its task's files, stop that thread and pass the proposal to Khakha. Resume only on a written grant.
- When a thread is blocked by a failing test it thinks is wrong, stop that thread and tell Khakha. Never let a thread edit the test to get past it.
