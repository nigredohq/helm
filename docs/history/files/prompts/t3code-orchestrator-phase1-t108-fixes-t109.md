# Orchestrator prompt: fix T-108's open council findings, then T-109, with the side work in parallel

Paste everything below the line into T3 Code's orchestrator. It replaces t3code-orchestrator-t109-draft-and-baseline.md and the stages of t3code-orchestrator-phase1-t108-impl.md that haven't run. As before, I found no documentation for T3 Code's orchestrator syntax, so adjust the wording if it expects a specific format.

What the repo shows (checked 27 November 2026, 14:53 IST):

- PR #38 (T-108 implementation) merged as 4e92574. All 475 tests pass with none ignored, so T-108 is done.
- PR #38 merged before its council round finished. Its description lists nine open findings, and two of the three reviewers were NOT SATISFIED. Findings 1 to 3 are correctness bugs in crates/helm-editor/src/editor/vim.rs, in the undo-group and selection paths that T-109's . repeat will replay. vim/w_b_1000_cursors_10mb also missed its ungated 500 µs target on the final head (about 606 µs on CI).
- PR #39 (T-006, the durable baseline) merged as 11010ce. crates/helm-bench/baselines/main.toml holds the numbers from main at 5f0c425, which is before T-108.
- PR #36 (README) is still an open draft and is out of date. It says T-108 is in progress, and it doesn't list T-006.
- No T-109 branch is on GitHub. That's expected, because the draft thread works locally. I can't tell whether it started.
- The gate check, Phase 2 draft and GPUI spike leave nothing in the repo or the project folder, so I can't see their reports. This prompt leaves them running and doesn't restart them.

Decisions I made that you may want to change:

- **The T-108 fixes come before the T-109 spec.** Both change helm-editor, so they can't run at the same time, and the fixes are smaller. T-109's . repeat depends on the undo-group code that findings 1 to 3 are about. If you'd rather not wait, swap Stage 1's Thread J and Stage 2's Thread F. The fixes then rebase on the T-109 spec.
- **The fix task gets the ID T-111.** That's my guess. The f, t and r task gets a number later.
- **The fix task is one PR**, with the task file, new regression tests and the fix together, the way T-006 did it. It doesn't get a separate spec PR, because the tests come straight from the findings.
- **Finding 8 (a clone in grouped transactions) is report-only.** Fixing it may need a helm-text API change. Stream K measures it first, in helm-text, so it doesn't touch helm-editor.

---

You are orchestrating work on the repo shubhook/helm, a Rust code editor. You spawn worker threads, give each one its brief, and wait for merges between stages. You do not write code yourself.

## Where the project stands (main at 11010ce, 27 November 2026)

- Phase 1 (headless core) is nearly done. T-101 to T-108, T-110 and T-006 are merged. T-109 is the last Phase 1 task. It has no spec on main yet.
- PR #38 (T-108) merged before its council round finished. Its description, under "Council review", lists nine open findings. Two of three reviewers were NOT SATISFIED.
- f, t, F, T, ;, , and r are out of T-109's scope (Khakha's answer to PR #37 question 6). They will be their own task after T-109. CommandArgs now carries the count, and a later char argument can be another field.
- crates/helm-bench/baselines/main.toml (T-006) records main's benchmark numbers at 5f0c425. crates/helm-bench/baselines/refresh.sh <sha> rebuilds it from a bench-record artifact.
- PR #36 (README status) is an open draft and out of date.
- A Phase 1 gate check, a Phase 2 task draft and a GPUI spike are already running in other threads. Leave them alone, and pass on their reports when they arrive.

## Rules every thread follows

Put these in every thread's brief, word for word if you can.

1. Read AGENTS.md before doing anything. It is the repo's standing instructions. The task file in tasks/ is the whole brief for a task.
2. Touch only the crates and files the task file names. If the work needs a change outside them, stop, write the proposal in the PR description, and wait for Khakha's written grant. Put a granted change in its own commit and quote the grant in the PR description.
3. Never edit anything under docs/, and never change a row of the Decisions table in docs/plan.md. Propose changes in the PR description.
4. Never change an acceptance test's assertions or a perf budget. In an implementation PR, the only allowed edits to an existing test file are deleting its #[ignore = "T-NNN: not implemented yet"] lines and any edit Khakha granted in writing, quoted in the PR description. New test files are fine. If a test looks wrong, say so in the PR description.
5. Protected paths are listed in .github/protected-paths.txt: tasks/**, docs/**, .github/**, deny.toml, rust-toolchain.toml, AGENTS.md, crates/helm-bench/budgets.toml, crates/helm-bench/src/**, edits to existing files in crates/helm-bench/benches/**, and edits to existing files in crates/*/tests/**. A PR that changes one fails the protected-paths check until Khakha adds the approved-protected label. Never add or remove that label. Say in the PR description that the check is waiting for the label. If the check ends in startup_failure, tell Khakha. Don't push empty commits or close and reopen the PR to retrigger it.
6. Never copy code from Zed's editor crates (GPL) or from Helix (MPL-2.0). Don't read another editor's Vim emulation. Vim's own :help pages and running Vim itself are fine. Name every outside source followed in the PR description.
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
| Fix, spec and implementation threads (J, E, F, G) | Claude Code | Claude Opus 5.5 |
| Fallback when Claude Code hits its usage limit | Cursor | Claude Opus 5.5 |
| README, measurement and baseline threads (B, K, L, H) | Cursor | Claude Opus 5.5 |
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
5. Only then tell Khakha the PR is ready to merge, with the council outcome and whether it needs the approved-protected label. If Khakha merges before the council finishes, as happened on PR #38, collect the open findings from the PR description and tell Khakha which ones need a follow-up task.

Spec PRs get one council round, aimed at the tests: whether they test what the PRD row asks for, and whether a wrong implementation could pass them. Thread J's PR gets the full council. Threads B, H, K and L skip the council.

## Ordering rules for you

- Never run two threads that change the same crate at the same time. A spec PR changes its crate too, because it adds stubs and tests there.
- A task's spec PR comes first and must be merged before its implementation thread starts.
- When a stage says "wait for merge", stop and tell Khakha which PR needs review. Each new thread branches from the latest main.
- Khakha's laptop is an M2 with 8 GB. Don't run more than two threads that build the workspace or GPUI at the same time. Council delegates that run cargo, and the GPUI spike, count toward the two. Threads B, E, H and L don't build much and can always run.

## The streams at a glance

| Stream | Threads | Touches | Depends on | Opens a PR |
| --- | --- | --- | --- | --- |
| 1. Vim (critical path) | J, then F, then G | helm-editor, tasks/111 and 109, bench files | each on the previous merge | yes, three |
| T-109 draft | E | tasks/109-vim-objects.md only, local | nothing; folds into F | no |
| 2. README | B now, H at the end | README.md only | H after G merges | yes (B updates PR #36) |
| 3. Amend clone measurement | K | nothing in the repo | nothing | no |
| 4. Close Phase 1 | L, then the gate re-run | crates/helm-bench/baselines/main.toml | G merged | yes, one |

Merge order on main: PR #36 (any time), J, F, G, then H and L in either order.

## Stage 1: start these four now, in parallel

None of them share a file.

### Thread J: fix T-108's open council findings (T-111)

- Branch: t3/t111-t108-fixes, from main.
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Brief: "PR #38 (T-108) merged before its council round finished. Its description, under 'Council review', lists nine open findings. Write tasks/111-t108-fixes.md following tasks/TEMPLATE.md (task ID T-111, PRD ED-5 and NF-1, After: T-108), then make the fixes in the same PR, as T-006 did.

For each finding, first try to reproduce it. A correctness finding gets a new test, in a new file crates/helm-editor/tests/vim_fixes.rs, that fails on main and passes after the fix. If you can't make a finding fail, say so in the task file and leave the code alone.
- Finding 1: editor/vim.rs:493 closes the insert undo group before it checks for an unknown buffer.
- Finding 2: editor/vim.rs:512 can change selections and clear goal columns after the first undo or redo step is blocked.
- Finding 3: editor/vim.rs:290 and :488 can record the original selection for undo and restore the cursor to its start, and the change path can normalize selections twice.
- Finding 7: motion/vim.rs:647 has multiline delete differences. Measure each case against Vim 9.1 (vim -u NONE -N), then fix it or add it to vim.rs's 'Measured against Vim' list. Khakha decides which in the PR.
- Findings 4, 5 and 6 are about speed. vim/w_b_1000_cursors_10mb missed its ungated 500 µs target on CI (about 606 µs on PR #38's final head). Look at the per-cursor work finding 5 names (editor/vim.rs:107, motion/vim.rs:385, :453, :549 and :697). Make only the changes that measurably help, and report CI means from the bench job's artifact. Finding 4 says benches/vim.rs:188, :201 and :214 time selection resets. Editing an existing benchmark file is protected, so propose that change in the PR description and wait for Khakha's grant.
- Finding 8 (editor.rs:642 clones grouped transactions) may need a helm-text API. Leave it to Stream K and don't touch helm-text.
- Finding 9: apply the two task-file sentences proposed in PR #38's description to tasks/108-vim-modes.md, in their own commit, and say that it needs the label.

Behaviour that existing tests pin must not change. If a fix would change a pinned row, stop and ask Khakha."
- May touch: tasks/111-t108-fixes.md, tasks/108-vim-modes.md (finding 9 only), crates/helm-editor/src/**, new files in crates/helm-editor/tests/, and crates/helm-bench/benches/vim.rs only with a grant.
- Full council, then wait for merge.

### Thread E: draft the T-109 task file (prose only)

- If this thread is already running from the last prompt, keep it going and send it the note at the end of this brief. Otherwise start it.
- Branch: t3/t109-vim-objects-spec, from main (11010ce). Keep it local until Stage 2.
- Agent and model: Claude Code, Claude Opus 5.5. The same thread continues as Thread F, so the context carries over.
- Brief: "Draft tasks/109-vim-objects.md from the T-109 row of docs/plan.md and PRD ED-5 in docs/prd.md, following tasks/TEMPLATE.md and the shape of tasks/108-vim-modes.md. T-108 is merged on main, so read tasks/108-vim-modes.md and crates/helm-editor/src (vim.rs, vim_commands.rs, command.rs, dispatch.rs, editor/vim.rs, motion/vim.rs) there. The count is a field of CommandArgs. Write only the task file for now: goal, interface in prose, the list of acceptance tests you will write, what is out of scope, and open questions for Khakha.

Cover these:
- Text objects (iw, aw, iW, aW, the bracket and quote pairs, ip, ap) under d, c, y and in visual mode.
- Registers and y, p and P, with d and c starting to write registers.
- . repeat, replaying the last change with its count. Design what . records so that a char argument can be added later without changing its shape. f, t, F, T, ;, , and r are not in T-109, so say how their later task would add the argument.
- Counts on i, a, o and the rest (3ix<Esc>).
- :w, :q and :e. helm-editor owns no files or windows, so say how the command reaches those actions without helm-editor knowing they exist, for example by returning an action for helm-ui to perform.
- The system clipboard for the + and * registers (ED-1), reaching helm-ui the same way.
- Cost rules per cursor, as T-108's spec has them. Write any speed target as a criterion mean on the CI ubuntu-latest bench job with a number, as an ungated review aid. New benchmarks are gated by the default 5% only.

List f, t, F, T, ;, , and r under Out of scope. Don't add stubs or tests, don't push, and open no PR. Report the draft and its open questions when you're done.

Note: a separate task, T-111 (Thread J), is fixing T-108's open council findings in the undo-group and selection code of editor/vim.rs right now. Where . repeat depends on that code, write down what you assume, and check it against T-111 once it merges."
- Has no PR of its own in this stage. Pass the draft's open questions to Khakha when it reports.

### Thread B: bring the README up to date (PR #36)

- Branch: t3/readme-t107-done (PR #36's branch).
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "PR #36 is an open draft and out of date. Merge main into its branch. Then make the Status section of README.md match main: T-101 to T-108 and T-110 are done, T-109 is in progress, and T-006 (main's benchmark baseline in crates/helm-bench/baselines/) is done. Retitle the PR to say so, and mark it ready. Change nothing else in the repo."
- May touch: README.md only.
- Done when the PR is ready. It changes no protected path. Khakha merges it whenever.

### Stream K: measure the grouped-transaction clone (no repo changes)

- Agent and model: Cursor, Claude Opus 5.5.
- It builds helm-editor and helm-bench locally, so count it toward the two-build limit. Hold it while two other threads are building.
- Brief: "PR #38's council found that crates/helm-editor/src/editor.rs:642 clones a grouped transaction on each edit while an undo group is open, and that removing the clone may need a change to helm-text's BufferSet API. Work in a scratch worktree and push nothing. Measure what the clone costs: per keystroke in vim/insert_100_chars_undo_10mb and editor/type_undo_1000_cursors_10mb, and how that grows with the group's length (try 1,000 and 10,000 typed chars in one group). Label every number as local. Then say whether a helm-text change would remove it: which method, what its signature would be, and which existing helm-text tests it touches. Recommend a task only if the cost grows with the group's length or is a large share of a keystroke. Change no files in the repo and open no PR."
- Give the report to Khakha. A helm-text task from it can run beside Stream 1, because it's a different crate. Its helm-editor half waits for Stream 1.

Wait for Thread J's PR to merge before Stage 2. Threads B, E and K don't block anything.

## Stage 2: finish the T-109 spec

### Thread F: spec T-109

- Same thread and branch as Thread E.
- Starts only after T-111 (Thread J) is merged.
- Brief: "T-111 is merged. Bring main into your branch. Update tasks/109-vim-objects.md for anything T-111 changed, and check the assumptions you wrote down about the undo-group code. Fold in Khakha's answers to your draft's open questions: [paste them, or 'none yet']. Then add the public interface as stubs with todo!() bodies and doc comments in crates/helm-editor/src, and acceptance tests in new files under crates/helm-editor/tests, each marked #[ignore = "T-109: not implemented yet"]. Check the tests against a throwaway implementation that you don't commit, and say in the task file that you did. Measure the table rows against Vim 9.1 (vim -u NONE -N) as T-108's spec did, and list every difference. Open the spec PR with open questions for Khakha in the description, and mark which ones block the implementation."
- May touch: tasks/109-vim-objects.md, crates/helm-editor/src/**, new files in crates/helm-editor/tests/, and new benchmark files in crates/helm-bench/benches/ with their [[bench]] entries.
- One council round on the tests, then wait for merge.

## Stage 3: implement T-109

### Thread G: implement T-109

- Branch: t3/t109-vim-objects
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Starts only after the T-109 spec PR is merged and Khakha has answered the questions it marks as blocking.
- Brief: "Implement tasks/109-vim-objects.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's quoted answers to the spec PR's open questions below. [Paste them.]"
- Full council, then wait for merge.

## Stage 4: close Phase 1

Start all three when Thread G's PR is merged. They run in parallel.

### Thread H: final README status

- Branch: t3/readme-phase1-done
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Update the Status section of README.md: every Phase 1 task (T-101 to T-111) and T-006 is done. Change nothing else in the repo."
- Done when the PR is open.

### Thread L: refresh the benchmark baseline at the end of Phase 1

- Branch: t3/baseline-phase1-done
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Wait until CI's bench-record job has finished on main's latest commit, the T-109 merge. Then run crates/helm-bench/baselines/refresh.sh <that commit's full sha>, as tasks/006-bench-baseline.md says, and commit the new crates/helm-bench/baselines/main.toml. Check it as the task file's acceptance section says. Change nothing else. In the PR description, name the artifact and run, and list the vim/ benchmarks that are new since the 5f0c425 baseline."
- It needs gh signed in with read access and jq 1.7 or later.
- Done when the PR is open.

### The Phase 1 gate report

- Send it to the gate-check thread that is already running, if it is still open, so it can compare with its early report. Otherwise start a new thread, Cursor with Claude Opus 5.5.
- Brief: "Run the Phase 1 gate check on the new main. Report which property tests ran and passed, the rope benchmark numbers, and whether the baseline in crates/helm-bench/baselines/main.toml is current (Thread L refreshes it). Say what changed since your early report. Change no files and open no PR."
- Give the report to Khakha, with the Phase 2 draft and the GPUI spike report next to it. Also list the work T-108, T-109 and T-111 left out on purpose: f, t, F, T, ;, , and r; VS Code's undo grouping; Stream K's recommendation; and each task's Out of scope list. Don't write Phase 2 task files. Khakha cuts them after this gate passes.

## What to tell Khakha as you go

- When a PR is ready for review, say which one, the council outcome, and whether it needs the approved-protected label.
- When Thread E, Stream K, the gate check, the Phase 2 draft or the GPUI spike reports, pass the report on as it is.
- When a worker needs a change outside its task's files, stop that thread and pass the proposal to Khakha. Resume only on a written grant.
- When a thread is blocked by a failing test it thinks is wrong, stop that thread and tell Khakha. Never let a thread edit the test to get past it.
