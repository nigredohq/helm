# Orchestrator prompt: close Phase 1, open Phase 2, and keep the helm-editor follow-ups going beside it

Paste everything below the line into T3 Code's orchestrator. It replaces t3code-orchestrator-phase1-t109-impl-close.md. Stage 1 of that prompt is done, and this one picks up at its Stage 2.

What the repo shows (checked 28 November 2026, 17:15 IST):

- PR #42 (T-109) merged as 7638344 at 11:29 IST. The three benchmarks that were over the 5% gate on b46325c all passed on the final head, 825d5a9 (counted_dollar +2.95%, counted_j_k +2.35%, insert_100_chars_undo +1.51%). The PR traced the b46325c numbers to code layout, not instructions: every function those benchmarks reach compiled to the same x86_64 instructions as before. All three council reviewers were SATISFIED in round 3.
- Every Phase 1 task is merged: T-101 to T-111 and T-006. 565 tests pass and none is ignored. There are no open PRs.
- The README still says T-109 is in progress and doesn't list T-111.
- crates/helm-bench/baselines/main.toml is still from 5f0c425, before T-108. It has none of the vim/ or vim_objects/ benchmarks.
- No branch for T-112, T-113 or the Phase 2 task files is on GitHub. Those drafts were meant to stay local, so I can't tell how far they got. This prompt asks each thread to report its state first.

PR #42 left five questions for you. My recommendations are in Stage 0. They go into a small follow-up task, T-114, that runs before T-112:

1. **Question 6, the no-pair bracket scan.** I recommend capping it at 1 MiB each way, as the spec suggested. On CI, `di(` with no pair in a 10 MB file measured 3.95 to 7.98 ms across runs. That's above NF-1's 5 ms keypress budget on most runs, and NF-1 is a Must. The cost is that a pair more than 1 MiB away isn't found. Vim has no such cap, so it becomes a listed difference.
2. **Repeated visual bracket objects (`va(a(`).** I recommend growing to the next pair out, as Vim does. It's how you select an outer expression. The spec didn't say which pair to grow to, so this fills a gap in the spec rather than reversing a decision.
3. **Escaped quotes.** I recommend counting backslash parity, as Vim does. Under the current rule, a string ending in an escaped backslash, such as `"C:\\"`, is misread. That's common in real code. The spec's rule was literal, not chosen for this case, and no existing test pins it.
4. **The 1 GiB put limit, refused without feedback.** I recommend keeping it for now. Feedback needs a new error variant or a message in helm-ui, which fits Phase 2's UI work better.
5. **Stale "How this compiles without the two pending grants" text** in tasks/109-vim-objects.md. Fix it in T-114.

Two other calls are yours:

- **Does the Phase 1 gate pass?** The tests and property tests pass. The baseline is recorded, but it predates T-108 until Thread L refreshes it. The prompt asks Thread C for its report and asks you before opening Phase 2.
- **The task IDs T-112, T-113 and T-114 are my guesses.** So is the order T-114, then T-112, then T-113. T-114 goes first because it's small and fixes how real code is read.

What can run in parallel now: the README update, the baseline refresh and the gate report each touch different files. Opening the Phase 2 task files touches only tasks/. In helm-editor, only one thread runs at a time: T-114, then T-112, then T-113. Once you say the gate passes, Phase 2's helm-ui and helm work runs beside that chain, because those are different crates.

---

You are orchestrating work on the repo shubhook/helm, a Rust code editor. You spawn worker threads, give each one its brief, and wait for merges between stages. You do not write code yourself.

## Where the project stands (main at 7638344, 28 November 2026)

- Every Phase 1 task is merged: T-101 to T-111 and T-006. 565 tests pass, none ignored. There are no open PRs.
- PR #42 (T-109) left open product questions, answered in Stage 0 below.
- crates/helm-bench/baselines/main.toml holds main's numbers at 5f0c425, before T-108. crates/helm-bench/baselines/refresh.sh <sha> rebuilds it from a bench-record artifact.
- The README's Status section is out of date.
- Work after Phase 1 in helm-editor: T-114 (T-109 follow-ups, below), T-112 (VS Code undo grouping) and T-113 (f, t, F, T, ;, , and r). Threads N (T-112) and M (T-113) were drafting their task files locally.
- Phase 2: Stream P was turning Stream 4's Phase 2 draft into tasks/2NN-*.md files locally, using the GPUI spike's report. Phase 2 starts only when Khakha says Phase 1's gate passes.
- Reports in T3 threads: Thread C (Phase 1 gate check), Stream 4 (Phase 2 draft), Stream 5 (GPUI spike), Stream K (no clone task needed).

## Rules every thread follows

Put these in every thread's brief, word for word if you can.

1. Read AGENTS.md before doing anything. It is the repo's standing instructions. The task file in tasks/ is the whole brief for a task.
2. Touch only the crates and files the task file names. If the work needs a change outside them, stop, write the proposal in the PR description, and wait for Khakha's written grant. Put a granted change in its own commit and quote the grant in the PR description.
3. Never edit anything under docs/, and never change a row of the Decisions table in docs/plan.md. Propose changes in the PR description.
4. Never change an acceptance test's assertions or a perf budget. In an implementation PR, the only allowed edits to an existing test file are deleting its #[ignore = "T-NNN: not implemented yet"] lines and any edit Khakha granted in writing, quoted in the PR description. New test files are fine. If a test looks wrong, say so in the PR description.
5. Protected paths are listed in .github/protected-paths.txt: tasks/**, docs/**, .github/**, deny.toml, rust-toolchain.toml, AGENTS.md, crates/helm-bench/budgets.toml, crates/helm-bench/src/**, edits to existing files in crates/helm-bench/benches/**, and edits to existing files in crates/*/tests/**. A PR that changes one fails the protected-paths check until Khakha adds the approved-protected label. Never add or remove that label. Say in the PR description that the check is waiting for the label. If the check ends in startup_failure, tell Khakha. Don't push empty commits or close and reopen the PR to retrigger it.
6. Never copy code from Zed's editor crates (GPL) or from Helix (MPL-2.0). Don't read another editor's Vim emulation. Vim's own :help pages, VS Code's public documentation, GPUI's own Apache-2.0 examples, and running Vim or VS Code yourself are fine. Name every outside source followed in the PR description.
7. Add no new dependency without the reason in the PR description. Every unsafe block gets a // SAFETY: comment.
8. Speed claims come from measurements. Report CI numbers from the bench job's artifact when the task sets a target. Local numbers are labelled local. bench-compare's tables show the fastest of three medians, not a mean; say which one you quote. A benchmark over the 5% gate gets a controlled comparison (rerun, and compare the compiled code as PR #42 did) before anyone calls it noise.
9. Before marking a PR ready, run and report:
   cargo build --workspace
   cargo test --workspace
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo bench -p helm-bench
10. Open a draft PR with .github/pull_request_template.md filled in. Mark it ready only when CI is green except for the protected-paths check waiting on the label.
11. Commit messages: one short subject in the repo's style, an optional body, and a last line "Refs: T-NNN, <PRD IDs>".
12. Never merge a PR. Khakha merges.
13. Only helm-ui may use GPUI or know a window exists. No GPUI type appears in another crate's public interface. The UI thread never blocks (NF-9).

## Agents and models

| Role | Agent | Model |
| --- | --- | --- |
| Spec and implementation threads (Q, N, M, and Phase 2 spec and implementation threads) | Claude Code | Claude Opus 5.5 |
| Fallback when Claude Code hits its usage limit | Cursor | Claude Opus 5.5 |
| README, baseline, gate and task-file threads (H, L, C, P) | Cursor | Claude Opus 5.5 |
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
- A task waits until the task in its After line is merged.
- When a stage says "wait for merge", stop and tell Khakha which PR needs review. Each new thread branches from the latest main.
- Khakha's laptop is an M2 with 8 GB. Don't run more than two threads that build the workspace or GPUI at the same time. Council delegates that run cargo count toward the two. A GPUI build is heavy, so while a Phase 2 thread builds GPUI, count it as both.

## The streams at a glance

| Stream | Threads | Touches | Depends on | Opens a PR |
| --- | --- | --- | --- | --- |
| 1. Close Phase 1 | H, L, C | README.md; crates/helm-bench/baselines/main.toml; nothing | nothing | yes, two |
| 2. helm-editor chain | Q (T-114), then N (T-112), then M (T-113) | helm-editor, their task files, new bench files | each on the previous merge | yes, five |
| 3. Phase 2 task files | P | tasks/2NN-*.md only | Khakha says the gate passes | yes, one |
| 4. Phase 2 work | one thread per task | helm-ui, helm, and the crates each task names | P merged; each task's After line | yes, two per task |

Merge order: H and L any time. In helm-editor: T-114, then T-112 spec and implementation, then T-113 spec and implementation. Phase 2 PRs run beside that chain when they don't touch helm-editor.

## Stage 0: Khakha's answers to PR #42's open questions

Pass this to Thread Q as a quoted grant. Edit it first if Khakha answers differently:

"Answers to PR #42's open questions, from Khakha:
1. Question 6 (no-pair bracket scan): cap the scan at 1 MiB in each direction from the cursor, and treat a capped scan as no pair. List it in vim.rs's 'Measured against Vim' as a difference.
2. Repeated visual bracket objects (va(a(, vi(i(): grow to the next pair out, as Vim does.
3. Escaped quotes: a quote is escaped only when an odd number of backslashes come right before it, as Vim does.
4. The 1 GiB put limit: keep it, refused silently, for now. Feedback for a refused put is a later helm-ui task.
5. Update the stale 'How this compiles without the two pending grants' section of tasks/109-vim-objects.md to describe what merged.
If any of 1 to 3 would change an assertion in an existing test, stop and tell me which one."

## Stage 1: start these now, in parallel

### Thread H: README status

- Branch: t3/readme-phase1-done
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Update the Status section of README.md to match main: every Phase 1 task, T-101 to T-111, and T-006 is done. Say Phase 1's code is complete and its gate is under review. Change nothing else in the repo."
- Done when the PR is open. No protected path, no label, no council.

### Thread L: refresh the benchmark baseline

- Branch: t3/baseline-phase1-done
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Check that CI's bench-record job finished on main at 7638344 (the T-109 merge). Then run crates/helm-bench/baselines/refresh.sh 76383445740de2939e326cca9a0aafb783312f51, as tasks/006-bench-baseline.md says, and commit the new crates/helm-bench/baselines/main.toml. Check it as the task file's acceptance section says. Change nothing else. In the PR description, name the artifact and run, list the benchmarks new since the 5f0c425 baseline, and note that bench-record runners vary (PR #42 saw base times differ by up to 1.8x between runs), so the file records one run's numbers, not a target."
- Needs gh signed in with read access and jq 1.7 or later.
- Done when the PR is open.

### Thread C: Phase 1 gate report

- Use Thread C, so it can compare with its early report.
- Brief: "Run the Phase 1 gate check on main at 7638344. Report which property tests ran and passed, by crate and file, and the rope benchmark numbers from the latest bench-record artifact. Say whether crates/helm-bench/baselines/main.toml is current. Thread L is refreshing it, so check again once its PR merges. Say what changed since your early report, and whether you think the gate passes, with your reasons. Change no files and open no PR."
- Give the report to Khakha. Ask whether the gate passes and whether to open Phase 2. Don't start Stage 2's Phase 2 work until Khakha says yes.

### Thread Q: T-114, the T-109 follow-ups (helm-editor)

- Branch: t3/t114-t109-followups, from main.
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Brief: "Write tasks/114-t109-followups.md following tasks/TEMPLATE.md (task ID T-114, PRD ED-5 and NF-1, After: T-109), then make the change in the same PR, as T-111 did. Khakha's answers to PR #42's open questions: [paste Stage 0's block]. For answers 2 and 3, measure the cases against Vim 9.1 (vim -u NONE -N) first, and add tests in a new file, crates/helm-editor/tests/vim_t114.rs, that fail on main and pass after the change. For answer 1, add a test with a pair just inside and just outside 1 MiB. Then report vim_objects/di_paren_no_pair_10mb's CI criterion means, which should drop. Also cover the nonblocking round 3 notes from PR #42's council: fix EditorId's doc comment about the strong reference, fix the put comment about moving bytes in place, and add the missing CRLF test for normal linewise p below a last line with no line break. Behaviour that existing tests pin must not change. If it would, stop and ask Khakha."
- May touch: tasks/114-t109-followups.md, tasks/109-vim-objects.md (answer 5 only), crates/helm-editor/src/**, new files in crates/helm-editor/tests/.
- Full council, then wait for merge.

### Threads N and M: report the drafts' state

- Ask Thread N (T-112, VS Code undo grouping) and Thread M (T-113, f, t and r): "T-109 has merged. Report whether your task-file draft is finished, its open questions for Khakha, and any assumption about T-109's code that turned out wrong now that it's on main. Update the draft for what T-109 changed. Don't push and don't open a PR yet. T-114 runs in helm-editor first."
- If either thread never started, start it with its Stage 1 brief from the previous prompt (t3code-orchestrator-phase1-t109-impl-close.md), with T-109 now on main.
- Pass their open questions to Khakha.

### Stream P: report the Phase 2 task files' state

- Ask Stream P: "Report the table of Phase 2 task files you've drafted (ID, task, crates, PRD IDs, After), their open questions for Khakha, and the note on what Phase 1 left to helm-ui. Add one item to that note: feedback for a put refused by the 1 GiB limit (PR #42). Don't push yet."
- If it never started, start it with its Stage 1 brief from the previous prompt.
- Give the table to Khakha next to Thread C's gate report.

## Stage 2: when Khakha says the gate passes, open Phase 2

### Stream P: open the Phase 2 task files as a PR

- Brief: "Khakha says Phase 1's gate passes. Fold in Khakha's edits and answers: [paste them]. Push t3/phase2-tasks and open a PR that adds only the tasks/2NN-*.md files. Say in the description that it needs the approved-protected label. Change nothing else."
- No council, because it adds task files only. Khakha reviews and merges.

### Phase 2 tasks, once P merges

- Start every Phase 2 task whose After line is met, one thread per task, in the usual loop: spec PR (task file update if needed, stubs with todo!() and doc comments, acceptance tests marked #[ignore = "T-2NN: not implemented yet"], a throwaway check), one council round, merge, then the implementation PR with the full council.
- Run two Phase 2 tasks at the same time only if they touch different crates. A Phase 2 task that changes helm-editor or helm-text waits its turn in the helm-editor chain, or is split so its helm-editor half joins the chain.
- Phase 2's gate is keypress, frame-time, startup and memory budgets on a 10k-line file (NF-1 to NF-7). The task that adds those benchmarks must say how they run on CI's runners and what the GPUI spike measured locally, and it may not change budgets.toml without Khakha's written grant.
- Brief for each spec thread: "Write the spec PR for tasks/2NN-<name>.md. Read AGENTS.md, the task file, docs/prd.md for its PRD IDs, and the GPUI spike's report. Keep every GPUI type inside helm-ui. The UI thread never blocks; parsing, file IO and anything slow run on workers against snapshots. Check the tests against a throwaway implementation that you don't commit. Open the spec PR with open questions for Khakha, marking which ones block the implementation."
- Brief for each implementation thread: "Implement tasks/2NN-<name>.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's quoted answers to its open questions below. [Paste them.]"

## Stage 3: the helm-editor chain, beside Phase 2

Run these one after another, each after the previous one merges:

1. T-114 (Thread Q, Stage 1).
2. T-112 spec. Thread N: "T-114 is merged. Bring main into your branch, update tasks/112-vscode-undo-groups.md for anything that changed, and fold in Khakha's answers: [paste them, or 'none yet']. Add the interface as stubs with todo!() bodies and doc comments in crates/helm-editor/src, and acceptance tests in new files under crates/helm-editor/tests, each marked #[ignore = "T-112: not implemented yet"]. Check them against a throwaway implementation that you don't commit, and say in the task file that you did. Open the spec PR with open questions, marking which ones block the implementation." One council round, then wait for merge.
3. T-112 implementation. Branch t3/t112-vscode-undo-groups. "Implement tasks/112-vscode-undo-groups.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's quoted answers to its open questions below. [Paste them.]" Full council, then wait for merge.
4. T-113 spec. Thread M, with step 2's brief using T-113's file names and ignore lines. One council round, then wait for merge.
5. T-113 implementation. Branch t3/t113-vim-char-args, with step 3's brief for tasks/113-vim-char-args.md. Full council, then wait for merge.

If a Phase 2 task needs a helm-editor change (for example an API helm-ui calls for the cursor shape per mode, or a hook for a keymap switch), insert it into this chain at the next free slot, and tell Khakha where it went.

## What to tell Khakha as you go

- Now: the Stage 0 answers to confirm, Thread C's gate report with Stream P's table, and Threads N and M's open questions.
- When a PR is ready for review, say which one, the council outcome, and whether it needs the approved-protected label.
- When a benchmark goes over the 5% gate, say what the controlled comparison found before anyone calls it noise.
- When a worker needs a change outside its task's files, stop that thread and pass the proposal to Khakha. Resume only on a written grant.
- When a thread is blocked by a failing test it thinks is wrong, stop that thread and tell Khakha. Never let a thread edit the test to get past it.
