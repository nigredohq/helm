# Orchestrator prompt: implement T-109 and close Phase 1, with the next helm-editor tasks and Phase 2 prep in parallel

Paste everything below the line into T3 Code's orchestrator. It replaces t3code-orchestrator-phase1-t108-fixes-t109.md, whose stages 1 and 2 are done.

What the repo shows (checked 27 November 2026, 21:16 IST):

- PR #36 (README), PR #41 (T-111) and PR #40 (the T-109 spec) are merged. main is at 01f24e2. There are no open PRs.
- T-111 fixed findings 1 to 3 with tests. vim/w_b now meets its target, with CI means of about 487 µs against 500 µs. All five finding 7 differences are documented, as you chose.
- The T-109 spec merged with its open questions 1 and 2 still marked blocking, and neither grant is applied on main. `tests/commands.rs` still has the two `count: None` literals, and `tests/vim_keymap.rs` still pins 55, 91 and 115. This prompt assumes the answers from my last reply: grant `..CommandArgs::default()` (question 1), option (a) (question 2), and the defaults for questions 3 to 8. If you answered differently, edit Stage 0's block before you paste.
- 73 tests are still ignored, all T-109. T-109 is the last Phase 1 task.
- The README says T-109 is in progress. It doesn't list T-111.
- I can't see the gate check, Phase 2 draft or GPUI spike reports, because they live in T3 threads. This prompt points the threads that need them at those threads.

What can run in parallel. The T-109 implementation is the only Phase 1 code left, and it is in helm-editor. Beside it, three threads only write prose and build nothing:

1. A task-file draft for VS Code's undo grouping.
2. A task-file draft for `f`/`t`/`r`.
3. Phase 2 task files drafted from Stream 4's report.

After T-109 merges, these run together:

- The README update.
- The baseline refresh.
- The gate report.
- The first helm-editor follow-up spec.
- Once the gate passes and you agree, Phase 2 work in helm-ui and helm. Those crates are different from helm-editor, so this runs beside the helm-editor follow-ups.

Choices I made that you may want to change:

- **VS Code's undo grouping comes before `f`/`t`/`r`.** Without grouping, VS Code-mode undo takes back one keystroke at a time, which ED-4 users hit constantly. `f`/`t`/`r` aren't in ED-5's list. Swap them if you use Vim mode day to day.
- **The task IDs are T-112 (VS Code undo grouping) and T-113 (`f`/`t`/`r`).** These are guesses.
- **Phase 2 task files are drafted now but stay local until the gate passes.** plan.md says a phase starts only after the previous gate passes, and that you cut Phase 2. Delete Stream P if you'd rather wait.

---

You are orchestrating work on the repo shubhook/helm, a Rust code editor. You spawn worker threads, give each one its brief, and wait for merges between stages. You do not write code yourself.

## Where the project stands (main at 01f24e2, 27 November 2026)

- Phase 1 (headless core): T-101 to T-108, T-110, T-111 and T-006 are merged. The T-109 spec is merged (tasks/109-vim-objects.md, stubs in crates/helm-editor/src including session.rs, and 73 tests marked #[ignore = "T-109: not implemented yet"]). The T-109 implementation is the last Phase 1 task.
- The T-109 spec's open questions 1 and 2 block its implementation. Khakha's answers are in Stage 0 below. Neither grant is applied on main yet.
- The T-109 spec PR (#40) found that adding a todo!() arm to Dispatcher::resolve stopped LLVM inlining Keymap::bindings_starting_with, and keymap/resolve_10k_keys_300_bindings regressed 13% on CI. An #[inline] hint fixed it. Filling that arm changes resolve's size again.
- crates/helm-bench/baselines/main.toml holds main's benchmark numbers at 5f0c425, which is before T-108. crates/helm-bench/baselines/refresh.sh <sha> rebuilds it from a bench-record artifact.
- Work left out on purpose that comes after T-109: VS Code's undo grouping (T-105's "Grouping keystrokes", T-108's Out of scope), and f, t, F, T, ;, , and r (T-109's Out of scope).
- Reports already done in T3 threads: the Phase 1 gate check (Thread C), the Phase 2 task draft (Stream 4) and the GPUI spike (Stream 5).

## Rules every thread follows

Put these in every thread's brief, word for word if you can.

1. Read AGENTS.md before doing anything. It is the repo's standing instructions. The task file in tasks/ is the whole brief for a task.
2. Touch only the crates and files the task file names. If the work needs a change outside them, stop, write the proposal in the PR description, and wait for Khakha's written grant. Put a granted change in its own commit and quote the grant in the PR description.
3. Never edit anything under docs/, and never change a row of the Decisions table in docs/plan.md. Propose changes in the PR description.
4. Never change an acceptance test's assertions or a perf budget. In an implementation PR, the only allowed edits to an existing test file are deleting its #[ignore = "T-NNN: not implemented yet"] lines and any edit Khakha granted in writing, quoted in the PR description. New test files are fine. If a test looks wrong, say so in the PR description.
5. Protected paths are listed in .github/protected-paths.txt: tasks/**, docs/**, .github/**, deny.toml, rust-toolchain.toml, AGENTS.md, crates/helm-bench/budgets.toml, crates/helm-bench/src/**, edits to existing files in crates/helm-bench/benches/**, and edits to existing files in crates/*/tests/**. A PR that changes one fails the protected-paths check until Khakha adds the approved-protected label. Never add or remove that label. Say in the PR description that the check is waiting for the label. If the check ends in startup_failure, tell Khakha. Don't push empty commits or close and reopen the PR to retrigger it.
6. Never copy code from Zed's editor crates (GPL) or from Helix (MPL-2.0). Don't read another editor's Vim emulation. Vim's own :help pages, VS Code's public keybinding documentation, and running Vim or VS Code yourself are fine. Name every outside source followed in the PR description.
7. Add no new dependency without the reason in the PR description. Every unsafe block gets a // SAFETY: comment.
8. Speed claims come from measurements. Report CI numbers from the bench job's artifact when the task sets a target. Local numbers are labelled local. bench-compare's tables show the fastest of three medians, not a mean; say which one you quote.
9. Before marking a PR ready, run and report:
   cargo build --workspace
   cargo test --workspace
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo bench -p helm-bench
10. Open a draft PR with .github/pull_request_template.md filled in. Mark it ready only when CI is green except for the protected-paths check waiting on the label.
11. Commit messages: one short subject in the repo's style, an optional body, and a last line "Refs: T-NNN, <PRD IDs>".
12. Never merge a PR. Khakha merges.

## Agents and models

| Role | Agent | Model |
| --- | --- | --- |
| Spec and implementation threads (G, M, N) | Claude Code | Claude Opus 5.5 |
| Fallback when Claude Code hits its usage limit | Cursor | Claude Opus 5.5 |
| README, baseline, gate and Phase 2 task-file threads (H, L, C, P) | Cursor | Claude Opus 5.5 |
| Council delegate 1 | Claude Code | Claude Opus 5.5, high effort, a fresh thread that did not write the PR |
| Council delegate 2 | Codex | GPT-6.1 Sol, high effort |
| Council delegate 3 | Cursor | Gemini 4 Argon, high effort |

Don't switch a thread's model mid-thread unless it hits a limit. If it does switch, the PR description says when.

## Council review before every merge

Every time a stage below says "wait for merge" on a code PR, do this first.

1. When the worker marks its PR ready and CI is green (apart from the protected-paths check waiting on the label), start one review thread per council delegate. Each gets the PR, the task file and AGENTS.md.
2. Delegate brief: "Review this PR against its task file and AGENTS.md. Check that it matches the spec's interface and rules, that no acceptance test changed except for removing the task's #[ignore] lines and any edit Khakha granted in writing, that no protected path changed beyond what the task or a quoted grant from Khakha allows, and that no dependency, unsafe block or threading code lacks the explanation AGENTS.md asks for. Look for correctness bugs the tests miss, and for work that grows faster than it should with input size. Report findings as a list, most severe first, with file and line. End with an overall score out of 10, a performance score out of 10, and SATISFIED or NOT SATISFIED. Don't push commits and don't approve or merge."
3. Collect the three reports into one list, drop duplicates, and send it to the worker thread. The worker fixes what it agrees with on the same branch, re-runs the commands in rule 9, and answers each finding it rejects with a reason. It still never edits an acceptance test to satisfy a reviewer.
4. Run another round on the new head until all three delegates are SATISFIED, or until two rounds in a row raise nothing new. Then the worker adds a "Council review" section to the PR description with a table of each delegate's scores per round and how each finding was handled.
5. Only then tell Khakha the PR is ready to merge, with the council outcome and whether it needs the approved-protected label. If Khakha merges before the council finishes, collect the open findings and tell Khakha which ones need a follow-up task.

Spec PRs get one council round, aimed at the tests: whether they test what the PRD row asks for, and whether a wrong implementation could pass them. Threads H, L, C and P skip the council.

## Ordering rules for you

- Never run two threads that change the same crate at the same time. A spec PR changes its crate too, because it adds stubs and tests there. Prose drafts kept local don't count.
- A task's spec PR comes first and must be merged before its implementation thread starts.
- When a stage says "wait for merge", stop and tell Khakha which PR needs review. Each new thread branches from the latest main.
- Khakha's laptop is an M2 with 8 GB. Don't run more than two threads that build the workspace or GPUI at the same time. Council delegates that run cargo count toward the two. Threads M, N and P don't build in Stage 1.

## The streams at a glance

| Stream | Threads | Touches | Depends on | Opens a PR |
| --- | --- | --- | --- | --- |
| 1. T-109 (critical path) | G | helm-editor, tests/commands.rs and tests/vim_keymap.rs (granted), new bench file | Stage 0 | yes |
| 2. VS Code undo grouping (T-112) | N | tasks/112 locally; then helm-editor | spec after G merges | yes, two |
| 3. f, t and r (T-113) | M | tasks/113 locally; then helm-editor | spec after T-112's implementation merges | yes, two |
| 4. Close Phase 1 | H, L, C | README.md; crates/helm-bench/baselines/main.toml; nothing | G merged | yes, two |
| 5. Phase 2 task files | P | tasks/2NN-*.md locally | PR after the gate passes and Khakha agrees | yes, after the gate |

Merge order in helm-editor: G, then T-112 spec, T-112 implementation, T-113 spec, T-113 implementation. H and L merge whenever. Phase 2 PRs touch helm-ui and helm and run beside the helm-editor chain, except any Phase 2 task that needs a helm-editor change, which waits its turn in that chain.

## Stage 0: Khakha's answers to the T-109 spec's blocking questions

Pass these to Thread G as a quoted grant:

"Answers to tasks/109-vim-objects.md's open questions, from Khakha:
- Question 1: Granted. In crates/helm-editor/tests/commands.rs, replace count: None with ..CommandArgs::default() in the two CommandArgs literals (lines 266 and 289). No assertion changes. Add CommandArgs::register.
- Question 2: Option (a), granted. Edit crates/helm-editor/tests/vim_keymap.rs so vim_commands::ALL is 107 ids, with_vim_commands() is 143 commands, and the_keymap_has_vims_modes and the_keymap_has_exactly_the_documented_bindings describe the full keymap. T-108's 115 documented binding rows stay unchanged. Add the T-109 ids, bindings and commands to ALL, vim::keymap() and with_vim_commands(), and keep tests/vim_harness/mod.rs naming them.
- Questions 3 to 8: keep the spec's defaults."

## Stage 1: start these four now, in parallel

### Thread G: implement T-109

- Branch: t3/t109-vim-objects, from main.
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Brief: "Implement tasks/109-vim-objects.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's quoted answers below. [Paste Stage 0's block.] Put the granted test edits, and the task-file and doc-comment updates that follow from them, in their own first commit, quoting the grant. Update tasks/109-vim-objects.md so questions 1 and 2 read as answered. Then implement, and delete the 73 T-109 ignore lines. Add the nine vim_objects/ benchmarks the task file names, in a new benchmark file with its [[bench]] entry. They have no targets and only the default 5% gate. Filling the Action::Register arm changes Dispatcher::resolve's size, so check keymap/resolve_10k_keys_300_bindings on CI. If it regresses, check whether Keymap::bindings_starting_with is still inlined into resolve, as PR #40 did with nm, and fix the code, never the budget. Report vim_objects/di_paren_no_pair_10mb's CI mean, because it measures question 6's unbounded scan."
- May touch: crates/helm-editor/src/**, in existing test files only the T-109 ignore lines and the granted edits to tests/commands.rs and tests/vim_keymap.rs, new files in crates/helm-editor/tests/, tasks/109-vim-objects.md for the granted update, a new file in crates/helm-bench/benches/ and its [[bench]] entry.
- Full council, then wait for merge.

### Thread N: draft VS Code's undo grouping (T-112, prose only)

- Branch: t3/t112-vscode-undo-groups-spec, from main. Keep it local until Stage 2.
- Agent and model: Claude Code, Claude Opus 5.5. The same thread writes the spec PR in Stage 2.
- Brief: "Draft tasks/112-vscode-undo-groups.md following tasks/TEMPLATE.md and the shape of tasks/108-vim-modes.md. Task ID T-112, PRD ED-2 and ED-4, After: T-109. Read tasks/105-selections-multi-cursor.md ('Grouping keystrokes'), tasks/110-amend-transactions.md, tasks/107-vscode-keymap.md, and the undo-group section of tasks/108-vim-modes.md and tasks/111-t108-fixes.md. T-108 added Editor::begin_undo_group, end_undo_group and in_undo_group, and said VS Code's policy can reuse them. Specify when VS Code-mode typing starts and ends a group: a pause (say how helm-editor learns about time without a clock of its own, for example a timestamp on the key event or a call from helm-ui), a cursor move or selection change, switching between typing and deleting, a newline, and paste. Use VS Code's documented behaviour as the reference, and mark anything you can't confirm from its documentation as a guess. Say how the policy interacts with Vim mode's groups and with a keymap switch. Write only the task file: goal, interface in prose, the acceptance tests you will write, cost rules, benchmarks gated only by the default 5%, out of scope, and open questions for Khakha. Don't add stubs or tests, don't push, and open no PR. T-109 is being implemented in helm-editor right now. Where you depend on its code, write down what you assume. Report the draft and its open questions."
- Pass the open questions to Khakha when it reports.

### Thread M: draft f, t, F, T, ;, , and r (T-113, prose only)

- Branch: t3/t113-vim-char-args-spec, from main. Keep it local until Stage 3.
- Agent and model: Claude Code, Claude Opus 5.5.
- Brief: "Draft tasks/113-vim-char-args.md following tasks/TEMPLATE.md and the shape of tasks/108-vim-modes.md. Task ID T-113, PRD ED-5, After: T-112. Cover f, t, F and T as motions on their own, under d, c and y, in visual mode and with counts; ; and , repeating the last one; and r with a count. They need KeyState to read the next key as a char argument. T-108's spec says why T-106's keymap can't yet, and T-109's spec says a char field can be added to CommandArgs and . replays it with no change. Specify that KeyState change, how the dispatcher hands the char over, what happens when the next key isn't a char (Escape, a chord), and how ; and , remember the last search in Session. Measure the table rows you plan against Vim 9.1 (vim -u NONE -N) and list the differences. Write only the task file: goal, interface in prose, acceptance tests you will write, cost rules, benchmarks gated only by the default 5%, out of scope, and open questions for Khakha. Don't add stubs or tests, don't push, and open no PR. T-109 is being implemented now and T-112 comes before this task. Write down what you assume about both. Report the draft and its open questions."
- Pass the open questions to Khakha when it reports.

### Stream P: turn the Phase 2 draft into task files (local until the gate passes)

- Branch: t3/phase2-tasks, from main. Keep it local.
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Stream 4's Phase 2 task draft is in [link or paste Stream 4's report, with any edits Khakha made], and the GPUI spike's report is in [link or paste Stream 5's report]. Turn the draft into task files, tasks/201-*.md onward, following tasks/TEMPLATE.md, one per row. Each file states its goal, PRD IDs, crates, After line, the public interface in prose, the acceptance tests it will have, its perf budget if any (Phase 2's gate in docs/plan.md is keypress, frame-time, startup and memory budgets on a 10k-line file, NF-1 to NF-7), and out of scope. Use the spike's findings for what GPUI offers for text shaping, scrolling and IME, and say which of its local numbers each budget relies on. Keep every GPUI type inside helm-ui, as AGENTS.md requires. Mark each task whose work needs a change in helm-editor or helm-text, since those wait for the helm-editor chain. Also list, in a separate note for Khakha, what Phase 1 left to helm-ui: calling end_undo_group after a keymap switch, drawing visual-line mode as whole lines, the cursor shape per mode, and carrying out T-109's Session requests (Save, Close, Open, SetClipboard). Also note ST-1 (keybindings and the Vim or VS Code toggle from TOML). Don't write stubs or tests, don't push, and open no PR. docs/plan.md says Khakha cuts Phase 2 after Phase 1's gate passes, so this branch waits for that."
- Report the files' table and open questions to Khakha.

Wait for Thread G's PR to merge before Stage 2. Threads M, N and P don't block anything.

## Stage 2: close Phase 1, and spec T-112

Start all four when Thread G's PR is merged. They run in parallel.

### Thread H: final README status

- Branch: t3/readme-phase1-done
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Update the Status section of README.md: Phase 1 is done. Every Phase 1 task (T-101 to T-111) and T-006 is done. Change nothing else in the repo."
- Done when the PR is open.

### Thread L: refresh the benchmark baseline

- Branch: t3/baseline-phase1-done
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Wait until CI's bench-record job has finished on main's latest commit, the T-109 merge. Then run crates/helm-bench/baselines/refresh.sh <that commit's full sha>, as tasks/006-bench-baseline.md says, and commit the new crates/helm-bench/baselines/main.toml. Check it as the task file's acceptance section says. Change nothing else. In the PR description, name the artifact and run, and list the benchmarks that are new since the 5f0c425 baseline."
- It needs gh signed in with read access and jq 1.7 or later.
- Done when the PR is open.

### Thread C: Phase 1 gate report

- Use Thread C, the gate-check thread from earlier, so it can compare with its early report.
- Brief: "Run the Phase 1 gate check on the new main. Report which property tests ran and passed, the rope benchmark numbers, and whether crates/helm-bench/baselines/main.toml is current (Thread L refreshes it). Say what changed since your early report, and whether the gate passes. Change no files and open no PR."
- Give the report to Khakha, with Stream P's task-file table next to it. Ask Khakha whether the gate passes and whether to open Stream P's branch as a PR. Don't open it until Khakha says so.

### Thread N continues: spec T-112

- Same thread and branch as Stage 1's Thread N.
- Brief: "T-109 is merged. Bring main into your branch, update tasks/112-vscode-undo-groups.md for anything T-109 changed, and fold in Khakha's answers to your draft's open questions: [paste them, or 'none yet']. Then add the interface as stubs with todo!() bodies and doc comments in crates/helm-editor/src, and acceptance tests in new files under crates/helm-editor/tests, each marked #[ignore = "T-112: not implemented yet"]. Check them against a throwaway implementation that you don't commit, and say in the task file that you did. Open the spec PR with open questions in the description, marking which ones block the implementation."
- May touch: tasks/112-vscode-undo-groups.md, crates/helm-editor/src/**, new files in crates/helm-editor/tests/, and new benchmark files in crates/helm-bench/benches/ with their [[bench]] entries.
- One council round on the tests, then wait for merge.

## Stage 3: the helm-editor chain, beside Phase 2

Run these one after another, each after the previous one merges:

1. T-112 implementation. Branch t3/t112-vscode-undo-groups, Claude Code with Claude Opus 5.5. Brief: "Implement tasks/112-vscode-undo-groups.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's quoted answers to its open questions below. [Paste them.]" Full council, then wait for merge.
2. T-113 spec. Same thread as Stage 1's Thread M. Use Thread N's Stage 2 brief with T-113's file names and ignore lines. One council round, then wait for merge.
3. T-113 implementation. Branch t3/t113-vim-char-args. Brief as in step 1, for tasks/113-vim-char-args.md. Full council, then wait for merge.

Once Khakha says the Phase 1 gate passes and opens Phase 2, start Phase 2's tasks from the merged task files in their After order. Run them beside this chain when they touch helm-ui and helm only. A Phase 2 task that changes helm-editor takes its turn in this chain. Each Phase 2 task follows the same loop: a spec PR with stubs and ignored tests, one council round, merge, then an implementation PR with the full council.

## What to tell Khakha as you go

- When a PR is ready for review, say which one, the council outcome, and whether it needs the approved-protected label.
- When Thread M, N or P reports, pass on its open questions.
- When Thread C reports, ask whether the gate passes and whether to open Phase 2.
- When a worker needs a change outside its task's files, stop that thread and pass the proposal to Khakha. Resume only on a written grant.
- When a thread is blocked by a failing test it thinks is wrong, stop that thread and tell Khakha. Never let a thread edit the test to get past it.
