# Write next orchestrator prompt from repo state

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJh37MLRmgzjEnmyqh6VmytsP
- Started: 2026-11-27 05:49 UTC · Last activity: 2026-11-28 16:31 UTC · Resolved
- Outputs: prompts `t3code-orchestrator-phase1-t108-impl.md`, `t3code-orchestrator-t109-draft-and-baseline.md`, `t3code-orchestrator-phase1-t108-fixes-t109.md`, `t3code-orchestrator-phase1-t109-impl-close.md`, `t3code-orchestrator-phase1-close-phase2-start.md`, `t3code-orchestrator-docs-and-tasks-refresh.md` (see `../files/prompts/`)

---

### Khakha · 2026-11-27 05:49 UTC

Check the git repo and share the next prompt top use, consider all the work that can be run in parallel

Attached: t3code-orchestrator-phase1-t108-impl.md, t3code-orchestrator-t109-draft-and-baseline.md, t3code-orchestrator-phase1-t108-fixes-t109.md, t3code-orchestrator-phase1-t109-impl-close.md, t3code-orchestrator-phase1-close-phase2-start.md, t3code-orchestrator-docs-and-tasks-refresh.md

### Claude · 2026-11-27 05:49 UTC

Reading the repo and plan to see what's done, then splitting what's left into parallel tracks.

### Claude · progress · 2026-11-27 05:49 UTC

Next orchestrator prompt
- ✱ Read repo state (commits, PRs, branches, tasks/)
- ○ Compare against plan.md and prd.md
- ○ Check whether the last parallel prompt ran
- ○ Write the next prompt with parallel lanes
- ○ Save to helm/prompts/ and share

### Claude · progress · 2026-11-27 05:52 UTC

Next orchestrator prompt
- ✓ Read repo state (commits, PRs, branches, tasks/)
- ✓ Compare against plan.md and prd.md
- ✓ Check whether the last parallel prompt ran
- ✓ Write the next prompt with parallel lanes
- ✓ Save to helm/prompts/ and share

### Claude · 2026-11-27 05:52 UTC

The next prompt is ready in [t3code-orchestrator-phase1-t108-impl.md](/mnt/project-files/helm/prompts/t3code-orchestrator-phase1-t108-impl.md). Paste everything below its `---` line into T3 Code. It replaces yesterday's prompt.

**How far yesterday's prompt got.** The T-108 spec merged as #37, and main is at `5f0c425` with 95 Vim tests still ignored. The README PR #36 is still a draft, so you need to mark it ready and merge it. The T-108 implementation hasn't started. I can't tell whether the gate check, the Phase 2 draft or the GPUI spike ran, because they leave nothing in the repo. The prompt skips each one you already have a report for.

**Answer this before the implementation starts.** #37 merged with its 10 open questions unanswered. Questions 1, 2, 3 and 7 change what the T-108 implementation builds: the count in `CommandArgs`, Vim motions as `Motion` variants, `de` at the end of the text, and the benchmark targets. The prompt has the orchestrator ask you these first. Reply "as written" and it builds the spec unchanged. Question 6 (`f`/`t`/`r`) decides T-109's scope and can wait until T-109's spec.

**What runs in parallel.** The T-108 implementation, T-109 spec and T-109 implementation are all in helm-editor and each needs the previous one merged, so they run one after another. These run beside them:

1. The T-109 task-file draft, written while T-108 is being implemented.
2. The gate check.
3. The Phase 2 draft.
4. The GPUI spike.
5. A new optional baseline task in .github and helm-bench.

**About the baseline.** CI already has a `bench-record` job that stores main's numbers for 90 days (`ci.yml:310`), so "baseline recorded" is partly true today. The gate check reports what that leaves out. The optional task runs only if you want a baseline that doesn't expire.

### Coordinator → Claude · 2026-11-27 06:18 UTC

The user pasted the orchestrator's Stage 0 questions (attached). Read PR #37's questions and the reviewer notes, then give a recommended answer for each of the four questions plus question 6 (f/t/F/T/;/,/r for T-109). Give a short reason for each, and add a ready-to-paste reply for T3 Code.

### Claude · 2026-11-27 06:19 UTC

My recommended answers: grant 1 and 3, decline 2, keep the targets as review aids and add the extra benchmarks, and give `f`/`t`/`r` their own task after T-109.

**1. Count in `CommandArgs`: grant, but wider than the question says.** All three reviewers flagged that `resolve` drops counts without any sign. T-109's `.` repeat also needs the count stored with each invocation, and the field gives it that for free. I checked the tests, and the change touches more than `commands.rs`. The `resolve_counted` and `run_counted` calls in `counts.rs` and `vim_normal.rs:720,730` would also need edits. So grant call-site edits in those three files with no assertion changes, and have the worker stop if any other assertion would have to move.

**2. Motions as `Motion` variants: decline.** Two of three reviewers would keep them crate-private even with the grant. As public variants, they'd need T-107 meanings in `move_cursors`, `extend_selections` and `delete_to` that nothing calls. The tests reach them only through keys and command ids, so declining costs nothing now, and you can revisit it later.

**3. `de`/`dE` at end of text: grant.** The author measured Vim 9.1 deleting the last char. ED-5 asks for Vim behaviour, and the row moves toward Vim, so the test gets stricter, not weaker. The change is already written out exactly in #37.

**7. Benchmarks: keep the three targets as ungated review aids, and add the extra benchmarks.** Restating them relative to T-107 means changing the gate logic in `crates/helm-bench/src`, which is protected and sits close to the perf-hardware decision. The extra benchmarks are the only thing that would catch a break in the spec's per-cursor cost rules, such as `999999j` costing what `j` does. Today only review checks those rules. They add CI bench time, and I haven't measured how much.

**6. `f` `t` `F` `T` `;` `,` `r`: a separate task after T-109, not T-109.** ED-5 doesn't list them, so the Phase 1 gate doesn't need them. They need `KeyState` to read the next key as an argument, which is a keymap-engine change, and T-109 is already large. My guess is you'll want them before a week of daily Vim use, so cut a task for them. Ask T-109's spec to design `.` repeat so that a char argument can be added later.

Ready to paste into T3 Code:

```text
Stage 0 answers from Khakha for Thread D (quote them in the PR as the grant):

1. Granted. Move the count into CommandArgs as a field; remove resolve_counted, run_counted and CommandContext::count. You may edit crates/helm-editor/tests/commands.rs (add count: None to the two CommandArgs literals at lines 266 and 288) and change the resolve_counted / run_counted call sites in crates/helm-editor/tests/counts.rs and crates/helm-editor/tests/vim_normal.rs (lines 720 and 730) to the new API. No assertion may change. If any other existing assertion would have to change, stop and tell me. Update tasks/108-vim-modes.md and the doc comments to match, in the same first commit.
2. Not granted. Keep Vim's motions as command ids with a crate-private enum, as the spec says. Don't touch tests/chunk_motions.rs or tests/chunk_crossings.rs.
3. Granted, exactly as PR #37's open question 3 lists it: change the row ("foo ba|r", "de", "foo ba|r") to ("foo ba|r", "de", "foo b|a") in vim_normal.rs db_and_de; add the rows ("foo ba|r", "dE", "foo b|a"), ("foo ba|r", "ceX<esc>", "foo ba|X") and ("a |b", "de", "a| "); replace the vim.rs Operators wording as proposed; remove the skip in vim_oracle.rs's delete for that case. Put this in the same granted commit as answer 1, or its own commit.
7. Keep the three vim/ targets as ungated review aids, unchanged; report their CI means against them. Also add new benchmarks to benches/vim.rs, gated only by the default 5%: counted j and k (999999j then 999999k) at 1,000 cursors, gg then G at 1,000 cursors, a counted $ at 1,000 cursors, dd then u at 1,000 cursors, and a visual v + w + d then u at 1,000 cursors. Report their CI means; they have no target.
6. f, t, F, T, ;, , and r are not in T-109. List them as out of scope there and design . repeat so a char argument can be added later. They will be their own task after T-109.

Questions 4, 5, 8, 9 and 10: keep the spec's current choices for now.
```

I didn't answer 4, 5, 8, 9 and 10, and the spec's current choices are fine for now.

### Coordinator → Claude · 2026-11-27 07:41 UTC

The user wants a ready-to-paste T3 Code orchestrator prompt that starts two side streams now, while PR #38 (T-108 impl, draft at 6a4527e) is in council: (1) the T-109 task-file draft, with Stage 0 answer 6 baked in (f/t/F/T/;/,/r out of scope, design . repeat so a char argument can be added later), and (2) the optional permanent baseline task in .github and helm-bench. The gate check, Phase 2 draft and GPUI spike are already running in their own worktrees, so leave them out. Pull the two task sections from t3code-orchestrator-phase1-t108-impl.md and make them standalone. Save the prompt under helm/prompts/ and reply with the file and the paste text.

### Claude · 2026-11-27 07:42 UTC

The prompt for the two side streams is in [t3code-orchestrator-t109-draft-and-baseline.md](/mnt/project-files/helm/prompts/t3code-orchestrator-t109-draft-and-baseline.md). Paste everything below its `---` line. The paste text is also in my next message.

It starts two threads now, beside PR #38's council:

1. **The T-109 task-file draft.** It's prose only and stays local. It drafts against #38's branch, not main, because the count only lives in `CommandArgs` there (`e08e0d6`). Your answer 6 is built in: `f`/`t`/`F`/`T`/`;`/`,`/`r` are out of scope, and `.` must record changes in a form that can take a char argument later. When #38 merges, the same thread turns the draft into the T-109 spec PR.
2. **The permanent baseline task.** It writes its own task file and opens a draft PR, then waits for the gate check's report. If that report says the 90-day `bench-record` artifact is enough, close the PR.

Two things to check:
- I numbered the baseline task T-006 because it extends T-005's bench harness. That's my guess, so change it if you want another number.
- The baseline thread builds helm-bench. The prompt holds it while two other threads are building, which could be #38's council plus the GPUI spike.

### Claude · 2026-11-27 07:43 UTC

Paste everything inside the block into T3 Code's orchestrator.

````text
You are orchestrating work on the repo shubhook/helm, a Rust code editor. You spawn worker threads, give each one its brief, and wait for merges between stages. You do not write code yourself.

## Where the project stands (27 November 2026)

- main is at 5f0c425. T-101 to T-107 and T-110 are merged, and so is the T-108 spec (PR #37).
- PR #38, the T-108 implementation on branch t3/t108-vim-modes (head 6a4527e), is in council review. It is the only open work in helm-editor. Don't start any thread that changes helm-editor until it merges.
- Khakha's Stage 0 answers to PR #37's open questions, as applied on PR #38: the count moved into CommandArgs (resolve_counted, run_counted and CommandContext::count are gone); Vim's motions stay command ids with a crate-private enum, not Motion variants; de and dE at the end of the text delete the last char; the three vim/ benchmark targets stay as ungated review aids, with extra benchmarks gated only by the default 5%; and f, t, F, T, ;, , and r are not in T-109, but T-109's . repeat must be designed so a char argument can be added later. They will be their own task after T-109.
- CI's bench-record job (.github/workflows/ci.yml, line 310) runs cargo bench on every push to main with --save-baseline main and uploads the criterion directory as the artifact criterion-<sha>, kept 90 days. Nothing keeps those numbers longer.
- A Phase 1 gate check, a Phase 2 task draft and a GPUI spike are already running in other threads. Leave them alone.

## Rules every thread follows

Put these in every thread's brief, word for word if you can.

1. Read AGENTS.md before doing anything. It is the repo's standing instructions. The task file in tasks/ is the whole brief for a task.
2. Touch only the crates and files the task file names. If the work needs a change outside them, stop, write the proposal in the PR description, and wait for Khakha's written grant. Put a granted change in its own commit and quote the grant in the PR description.
3. Never edit anything under docs/, and never change a row of the Decisions table in docs/plan.md. Propose changes in the PR description.
4. Never change an acceptance test's assertions or a perf budget. In an implementation PR, the only allowed edits to an existing test file are deleting its #[ignore = "T-NNN: not implemented yet"] lines and any edit Khakha granted in writing, quoted in the PR description. New test files are fine. If a test looks wrong, say so in the PR description.
5. Protected paths are listed in .github/protected-paths.txt: tasks/**, docs/**, .github/**, deny.toml, rust-toolchain.toml, AGENTS.md, crates/helm-bench/budgets.toml, crates/helm-bench/src/**, edits to existing files in crates/helm-bench/benches/**, and edits to existing files in crates/*/tests/**. A PR that changes one fails the protected-paths check until Khakha adds the approved-protected label. Never add or remove that label. Say in the PR description that the check is waiting for the label. If the check ends in startup_failure, tell Khakha. Don't push empty commits or close and reopen the PR to retrigger it.
6. Never copy code from Zed's editor crates (GPL) or from Helix (MPL-2.0). Don't read another editor's Vim emulation. Vim's own :help pages and running Vim itself are fine. Name every outside source followed in the PR description.
7. Add no new dependency without the reason in the PR description. Every unsafe block gets a // SAFETY: comment.
8. Speed claims come from measurements. Report CI numbers from the bench job's artifact when the task sets a target. Local numbers are labelled local.
9. Before marking a PR ready, run and report:
   cargo build --workspace
   cargo test --workspace
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo bench -p helm-bench
10. Open a draft PR with .github/pull_request_template.md filled in. Mark it ready only when CI is green except for the protected-paths check waiting on the label.
11. Commit messages: one short subject in the repo's style, an optional body, and a last line "Refs: T-NNN, <PRD IDs>".
12. Never merge a PR. Khakha merges.

## Ordering rules for you

- Never run two threads that change the same crate at the same time. Thread E writes only tasks/109-vim-objects.md until PR #38 merges, so it doesn't conflict with PR #38. Thread I touches .github/ and crates/helm-bench only.
- Khakha's laptop is an M2 with 8 GB. Don't run more than two threads that build the workspace or GPUI at the same time. PR #38's council delegates and the GPUI spike count toward the two. Thread E doesn't build until Stage 2. Thread I builds helm-bench, so start it only when no more than one other thread is building, and hold it otherwise.
- When a stage says "wait for merge", stop and tell Khakha which PR needs review.

## Agents and models

| Role | Agent | Model |
| --- | --- | --- |
| Thread E, then F (T-109) | Claude Code | Claude Opus 5.5 |
| Thread I (baseline) | Cursor | Claude Opus 5.5 |
| Fallback when Claude Code hits its usage limit | Cursor | Claude Opus 5.5 |
| Council delegate 1 | Claude Code | Claude Opus 5.5, high effort, a fresh thread that did not write the PR |
| Council delegate 2 | Codex | GPT-6.1 Sol, high effort |
| Council delegate 3 | Cursor | Gemini 4 Argon, high effort |

If a thread switches model, its PR description says when.

## Council review

Thread F's spec PR and Thread I's PR each get one council round. Start one review thread per delegate, each with the PR, its task file and AGENTS.md, and this brief: "Review this PR against its task file and AGENTS.md. Check that it matches the spec's interface and rules, that no existing acceptance test or budget changed, that no protected path changed beyond what the task allows, and that no dependency, unsafe block or threading code lacks the explanation AGENTS.md asks for. For a spec PR, check whether the tests test what the PRD row asks for and whether a wrong implementation could pass them. For a CI change, check that it can't change any PR's pass or fail result. Report findings as a list, most severe first, with file and line. End with an overall score out of 10, a performance score out of 10, and SATISFIED or NOT SATISFIED. Don't push commits and don't approve or merge." Collect the three reports, drop duplicates, and send them to the worker. The worker fixes what it agrees with, answers each finding it rejects with a reason, and adds a "Council review" table to the PR description. Then tell Khakha the PR is ready, with the outcome and whether it needs the approved-protected label.

## Stage 1: start both now

### Thread E: draft the T-109 task file (prose only)

- Branch: t3/t109-vim-objects-spec, created from the head of t3/t108-vim-modes (PR #38). Keep it local; don't push until Stage 2.
- Agent and model: Claude Code, Claude Opus 5.5. The same thread continues as Thread F in Stage 2, so the context carries over.
- Brief: "Draft tasks/109-vim-objects.md from the T-109 row of docs/plan.md and PRD ED-5 in docs/prd.md, following tasks/TEMPLATE.md and the shape of tasks/108-vim-modes.md. Draft against PR #38's branch (t3/t108-vim-modes), not main: read tasks/108-vim-modes.md, crates/helm-editor/src/vim.rs, vim_commands.rs, command.rs and dispatch.rs there. On that branch the count is a field of CommandArgs. Write only the task file for now: goal, interface in prose, the list of acceptance tests you will write, what is out of scope, and open questions for Khakha.

Cover these:
- Text objects (iw, aw, iW, aW, the bracket and quote pairs, ip, ap) under d, c, y and in visual mode.
- Registers and y, p and P, with d and c starting to write registers, which T-108 left out.
- . repeat. It replays the last change with its count, which comes for free now that the count is in CommandArgs. Design what . records so that a char argument can be added later without changing its shape: f, t, F, T, ;, , and r are not in T-109 (Khakha's answer to PR #37 question 6) and will be their own task. Say in the task file how that later task would add the argument.
- Counts on i, a, o and the rest (3ix<Esc>), which T-108 left to T-109.
- :w, :q and :e. helm-editor owns no files or windows. Say how the command reaches those actions without helm-editor knowing a window or a file exists, for example by returning an action for helm-ui to perform.
- The system clipboard for the + and * registers (ED-1). Say how that reaches helm-ui in the same way.
- Cost rules per cursor, as T-108's spec has them, and any speed target written as a criterion mean on the CI ubuntu-latest bench job with a number. Per Khakha's answer to question 7, such a target is an ungated review aid, and new benchmarks are gated only by the default 5%.

List f, t, F, T, ;, , and r under Out of scope, along with anything else you leave out. Don't add stubs or tests yet, don't push, and open no PR. When you're done, report the draft and its open questions. When PR #38 merges, you'll be told to continue."
- Has no PR of its own in this stage. Pass the draft's open questions to Khakha when it reports.

### Thread I: keep a durable rope baseline (T-006)

- Branch: t3/bench-baseline, from main.
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "The Phase 1 gate in docs/plan.md says 'rope microbenchmark baseline recorded'. Today CI's bench-record job (.github/workflows/ci.yml, line 310) saves main's criterion results as the artifact criterion-<sha>, which GitHub deletes after 90 days. Nothing keeps the numbers longer. Write tasks/006-bench-baseline.md following tasks/TEMPLATE.md, with the task ID T-006 and PRD NF-7, then make the change in the same PR.

The task keeps a copy of main's benchmark numbers that doesn't expire, at least for the rope benchmarks in crates/helm-bench/benches/text.rs. Pick the smallest design that works and say in the task file which ones you rejected and why. Two candidates: (a) a committed file under a new directory such as crates/helm-bench/baselines/, holding each benchmark id's mean and its confidence interval, the commit, the runner and the CI run that produced it, with a documented way to refresh it from a bench-record artifact; or (b) a change to bench-record that also stores the numbers somewhere permanent, such as a release asset. The design must not change any PR's pass or fail result. bench-compare still compares each PR with its base commit on the same runner, as the perf-hardware decision in docs/plan.md requires. Don't change crates/helm-bench/budgets.toml, crates/helm-bench/src/**, or any existing benchmark. If the design needs a change to crates/helm-bench/src, stop and propose it in the PR description instead.

If you commit numbers, take them from a CI bench-record artifact for a named main commit, never from a local run, and say which artifact. Acceptance: say in the task file how a reviewer checks the file against that artifact, and add a test or a CI step only if it is cheap and can't fail a PR. Open a draft PR. Say in the description that it needs the approved-protected label for tasks/ (and .github/ if you change CI), and that Khakha will compare it with the Phase 1 gate report before merging."
- May touch: tasks/006-bench-baseline.md, new files under crates/helm-bench/ outside src/ and benches/, and .github/workflows/ci.yml only for option (b).
- One council round, then tell Khakha it is ready, and that it waits for the gate report. Don't push it to ready before then. It doesn't block anything else.

## Stage 2: when PR #38 merges, finish the T-109 spec

### Thread F: spec T-109 (Vim text objects, registers, . repeat, counts on insert, and :w :q :e)

- Same thread and branch as Thread E.
- Starts only after PR #38 is merged into main.
- Brief: "PR #38 is merged. Rebase or merge your branch onto the latest main, update tasks/109-vim-objects.md for anything that changed in PR #38 after you drafted, and fold in Khakha's answers to your draft's open questions: [paste them, or 'none yet']. Then add the public interface as stubs with todo!() bodies and doc comments in crates/helm-editor/src, and acceptance tests in new files under crates/helm-editor/tests, each marked #[ignore = "T-109: not implemented yet"]. Check the tests against a throwaway implementation that you do not commit, and say in the task file that you did. Measure the table rows against Vim 9.1 (vim -u NONE -N) as T-108's spec did, and list every difference. Open the spec PR with open questions for Khakha in the description, and mark which ones block the implementation."
- May touch: tasks/109-vim-objects.md, crates/helm-editor/src/**, new files in crates/helm-editor/tests/, and new benchmark files in crates/helm-bench/benches/ with their [[bench]] entries.
- One council round on the tests, then wait for merge.

## What to tell Khakha as you go

- When Thread E reports, pass on the draft's open questions.
- When Thread I's PR is open, say that it waits for the gate report and needs the approved-protected label.
- When Thread F's PR is ready, give the council outcome and say it needs the approved-protected label.
- When a worker needs a change outside its task's files, stop that thread and pass the proposal to Khakha. Resume only on a written grant.
````

### Coordinator → Claude · 2026-11-27 09:23 UTC

The user asked again (attached), about 1h40m after the last prompt. Re-check the repo: PR #38's state, whether the T-109 draft or baseline PR exist, and any reports from the gate check, Phase 2 draft and GPUI spike. Write the next orchestrator prompt covering everything that can run in parallel now, skipping what's already running or done. Save it under helm/prompts/ and reply with a short summary plus the full paste text.

### Claude · 2026-11-27 09:25 UTC

The next prompt is in [t3code-orchestrator-phase1-t108-fixes-t109.md](/mnt/project-files/helm/prompts/t3code-orchestrator-phase1-t108-fixes-t109.md). It replaces the last two. The paste text is in my next message.

**What changed since the last prompt:** #38 (T-108) and #39 (the durable baseline) both merged, and all 475 tests pass with none ignored. But #38 merged before its council round finished. Two of three reviewers were NOT SATISFIED, and its description lists 9 open findings. Three of them are correctness bugs in the Vim undo-group and selection code, which T-109's `.` repeat will replay. `vim/w_b` also missed its 500 µs target on CI, at about 606 µs.

**What starts now, in parallel:**
1. A T-108 fix task. I called it T-111, which is a guess. Each bug first gets a failing test, then the fix. This is the critical path.
2. The T-109 task-file draft. It's prose only. If that thread is already running, the prompt keeps it going.
3. A README refresh on PR #36, which is stale.
4. A report-only measurement of the transaction clone that finding 8 flagged. It's in helm-text, so it doesn't touch helm-editor.

After that, the order is the T-109 spec, then the T-109 implementation. Then three things run in parallel to close Phase 1: the final README, a baseline refresh from the last commit (the current one predates T-108), and the gate re-run.

**One choice is yours:** I put the T-108 fixes before the T-109 spec. Both change helm-editor, and T-109 builds on the code those bugs are in. Swapping them is a one-line change in the header. I left the gate check, Phase 2 draft and GPUI spike alone. They're still running, and I can't see their reports.

### Claude · 2026-11-27 09:26 UTC

Paste everything inside the block into T3 Code's orchestrator.

````text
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
````

### Coordinator → Claude · 2026-11-27 13:09 UTC

The user pasted the orchestrator's status (attached). Read draft PR #41 and PR #40. Recommend answers to: finding 4 (grant/decline moving setup out of the timed routine), finding 7 (for each of the five measured differences, document or match Vim), and PR #40's two implementation decisions (CommandArgs test-literal edits; update pinned keymap lists vs a separate keymap/registry), plus what to do about the keymap/resolve_10k_keys_300_bindings bench flag. Give short reasons, then one ready-to-paste reply for T3 Code. Keep it brief.

### Claude · 2026-11-27 13:10 UTC

My recommendations: grant finding 4, keep all five finding 7 differences documented, and on PR #40 grant both test edits (option 2a). The keymap bench flag is already fixed.

**PR #41, finding 4: grant.** The change moves the selection reset out of the timed code, so those three benchmarks time only the commands. IDs and budgets stay the same. It can only make the numbers faster, so the PR's own gate can't fail on it.

**PR #41, finding 7: keep all five as documented differences.** Every one is an edge case at the end of the text, on the first line, or on a blank-only line:
- Kind 3 (`e`/`E` with no next run) would contradict the operator sentence you approved in answer 3.
- Kind 2's `cc`/`c$` half would need the mode-switch request that T-108 rejected for `cj`/`ck`.
- Matching any kind means editing `vim_oracle.rs`. That's churn in a protected test for cases you may never hit. If one bites during daily use, cut a task for it then.
- The harness didn't run visual-mode `d` and `c`, so those stay unmeasured.

**PR #40, question 1: grant `..CommandArgs::default()`.** No assertion changes. After this edit, `register` now and the char argument for `f`/`t`/`r` later need no more grants. Without it, the register has to travel outside `CommandArgs`, and `.` has to record it separately.

**PR #40, question 2: choose (a), the `vim_keymap.rs` edits.** The tests only pin counts, and T-108's 115 documented rows stay unchanged. Option (b) adds a parallel keymap and registry, and every later Vim task would add another one.

**The keymap bench flag is already fixed.** The `bench` check passed on #40's head `7dedad4` (run 45978475961) after the `#[inline]` hint brought the inlining back. The implementation fills in the `todo!()` arm, so it has to re-check this. It must not raise the budget.

For #40's questions 3 to 8, the stubbed defaults are fine. Merge #41 before #40. #36 can merge any time.

Paste this into T3 Code:

```text
Khakha's answers. Quote them in the PRs as written grants.

PR #41 (T-111):
- Finding 4: Granted. Change counted_j_k, gg_G and counted_dollar in crates/helm-bench/benches/vim.rs exactly as proposed in PR #41's description: the setup builds the editor with editor_at(&selections), the routine returns it, and each benchmark's `let mut editor = editor_at(&selections);` line goes. No other benchmark, id, assertion or budget changes. Put it in its own commit with this grant quoted.
- Finding 7: Keep all five kinds as listed differences in vim.rs's "Measured against Vim", as the PR has them now. Don't change the code or tests/vim_oracle.rs. Note in the task file that visual-mode d and c were not measured.
- Then finish findings 5 and 6, run the full rule 9 commands, mark the PR ready, and run the full council.

PR #40 (T-109 spec):
- Question 1: Granted. In crates/helm-editor/tests/commands.rs, replace `count: None` with `..CommandArgs::default()` in the two CommandArgs literals (lines 266 and 289). No assertion changes. Add CommandArgs::register.
- Question 2: Option (a), granted. Edit crates/helm-editor/tests/vim_keymap.rs so ALL is 107, the registry is 143, and the mode and binding tests describe the full keymap. T-108's 115 documented binding rows stay unchanged. Add the T-109 ids, bindings and commands to ALL, vim::keymap() and with_vim_commands(), and update tests/vim_harness/mod.rs to match.
- Questions 3 to 8: keep the defaults as stubbed.
- Make the two grants in their own commit on the spec branch, quoting this, after PR #41 merges and the branch has main merged in. Re-run rule 9 and check that the bench job still passes keymap/resolve_10k_keys_300_bindings.
- Implementation thread: the todo!() arm for Action::Register changes resolve's size again. Check keymap/resolve_10k_keys_300_bindings on CI. If it regresses, fix the code. Never touch the budget.

Merge order: #36 any time, then #41, then #40, then the T-109 implementation.
```

### Coordinator → Claude · 2026-11-27 15:45 UTC

Khakha asks again for the next orchestrator prompt from the repo's current state, covering all work that can run in parallel. Re-check main and open PRs (36, 40, 41 and anything newer) first, since things may have merged since your last prompt. Post the full paste text in the thread.

### Claude · 2026-11-27 15:48 UTC

The next prompt is in [t3code-orchestrator-phase1-t109-impl-close.md](/mnt/project-files/helm/prompts/t3code-orchestrator-phase1-t109-impl-close.md). The paste text is in my next message.

**Where the repo is.** #36, #41 and #40 all merged, main is at `01f24e2`, and there are no open PRs. T-111 fixed the three bugs, and `vim/w_b` now meets its target at about 487 µs. The T-109 implementation is the last Phase 1 task, and 73 tests are still ignored.

**Check this before you paste.** #40 merged with its two blocking grants not applied. `commands.rs` still has the `count: None` literals, and `vim_keymap.rs` still pins 55/91/115. The prompt's Stage 0 uses the answers from my last reply: grant `..CommandArgs::default()`, option (a), defaults for questions 3 to 8. Edit that block if you answered differently.

**What starts now, in parallel:**
1. T-109 implementation, with the grants as its first commit. This is the critical path.
2. A task-file draft for VS Code undo grouping. It's prose only and stays local.
3. A task-file draft for `f`/`t`/`r`. Also prose only and local.
4. Phase 2 task files built from the Stream 4 draft and the GPUI spike. They stay local until the gate passes.

**When T-109 merges:** the README update, the baseline refresh, the gate report and the T-112 spec run together. After that, the helm-editor follow-ups run one at a time. Phase 2's helm-ui and helm tasks run beside them once you say the gate passes.

**Three guesses for you to check:**
- I put VS Code undo grouping before `f`/`t`/`r`. Without grouping, every VS Code-mode undo takes back one keystroke.
- The IDs T-112 and T-113 are mine.
- Drafting Phase 2 task files now goes slightly ahead of plan.md. Delete Stream P if you'd rather wait.

### Claude · 2026-11-27 15:49 UTC

Paste everything inside the block into T3 Code's orchestrator.

````text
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
````

### Coordinator → Claude · 2026-11-28 11:45 UTC

Khakha wants the next orchestrator prompt again from the current repo state, with all parallelizable work. Since your last prompt, PR 42 (T-109 implementation) was a draft at b46325c with three benchmarks over the 5% gate (counted $ 7.59%, counted j/k 5.53%, insert+undo 5.19%), and thread G was running a controlled comparison to separate regression from runner noise. Recheck PR 42 and anything else that changed, then write the prompt as a file like before.

### Claude · 2026-11-28 11:47 UTC

The next prompt is in [t3code-orchestrator-phase1-close-phase2-start.md](/mnt/project-files/helm/prompts/t3code-orchestrator-phase1-close-phase2-start.md). The paste text is in my next message.

**Where the repo is:**
- #42 (T-109) merged this morning, so all of Phase 1's code is in. 565 tests pass, none are ignored, and there are no open PRs.
- The three benchmarks that were over the gate on `b46325c` passed on the final head, all between +1.5% and +3%. The PR traced the earlier numbers to code layout: the compiled instructions were identical.
- All three council reviewers were SATISFIED in round 3.

**What starts now, in parallel:**
1. README update.
2. Baseline refresh from the T-109 merge. The current baseline predates T-108.
3. Gate report, which then asks you whether Phase 1's gate passes.
4. T-114, a small helm-editor task for #42's open questions. It's the first step of the helm-editor chain.
5. Status checks on the T-112 and T-113 drafts and the Phase 2 task files. Their branches were kept local, so I can't see how far they got.

Once you say the gate passes, the Phase 2 task files open as a PR, and Phase 2's helm-ui and helm work runs beside the helm-editor chain (T-114, then T-112, then T-113).

**Confirm these answers to #42's questions (Stage 0) before you paste:**
- **Cap the no-pair bracket scan at 1 MiB.** It measured 3.95 to 7.98 ms on CI, which is over NF-1's 5 ms on most runs.
- **Repeated `va(a(` grows to the outer pair**, as Vim does.
- **Escaped quotes use backslash parity**, as Vim does. Otherwise `"C:\\"` is misread.
- **Keep the silent 1 GiB put limit** until Phase 2's UI can show feedback.

The IDs T-112, T-113 and T-114, and their order, are my guesses.

### Claude · 2026-11-28 11:48 UTC

Paste everything inside the block into T3 Code's orchestrator.

````text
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
````

### Coordinator → Claude · 2026-11-28 16:28 UTC

Khakha says the docs and tasks in the repo are out of date and wants a T3 orchestrator prompt for updating them. My reading: check docs/ (plan.md, the PRD and the like) and tasks/ against what has merged (T-109, PRs 43–46, T-112 to T-115, Phase 1 close), list what's stale, and write a prompt that brings them up to date. The prompt must respect the repo's rule that agents never edit docs/ without Khakha's written grant, so build in the grant text he'd paste. Also say whether this can run beside the work in flight. Write it to helm/prompts/ like before.

### Claude · 2026-11-28 16:30 UTC

The docs and tasks prompt is in [t3code-orchestrator-docs-and-tasks-refresh.md](/mnt/project-files/helm/prompts/t3code-orchestrator-docs-and-tasks-refresh.md). The paste text is in my next message. It runs beside the work in flight and doesn't replace the current prompt.

**What's stale on main (`3566348`).** `docs/`, `AGENTS.md`, `tasks/TEMPLATE.md` and the PR template haven't changed since 13 October:
- **plan.md:** the task table stops at T-109, and the process section has none of the council, grants or benchmark rules you've used since.
- **AGENTS.md:** it says "CI runs the same ones" but leaves out `cargo deny` and `--locked`.
- **PR template:** it leaves out `cargo bench` and has no Grants or Council sections.
- **TEMPLATE.md:** it has no Open questions section.
- **T-108 and T-109 task files:** several questions you've answered still read as open.
- **README:** it doesn't list T-114.
- **PRD:** I found nothing that contradicts it, so the thread only proposes changes there.

**How it runs.** Two Cursor threads that share no files:
- **D1:** plan.md, AGENTS.md and the two templates.
- **D2:** task files 006 to 114 and the README.

Neither touches PR #46's files, T-113's, Stream P's or any crate, and neither builds. Merge them in either order.

**You need to grant it before you paste.** AGENTS.md bars agents from editing `docs/` without your written grant. So the prompt's Stage 0 holds a grant scoped to exactly these changes, and anything outside it comes back as a proposal. The Decisions table stays untouched. Delete the "gate passed" line from the grant if you haven't ruled on the gate yet.

Once D1 merges, I can copy the new plan.md into the project folder. The copy there is just as stale.

### Claude · 2026-11-28 16:31 UTC

Paste everything inside the block into T3 Code's orchestrator. Check Stage 0's grant first.

````text
You are orchestrating work on the repo shubhook/helm, a Rust code editor. You spawn worker threads, give each one its brief, and wait for merges. You do not write code yourself. This prompt adds two documentation threads beside the work already in flight. Don't pause or change any other thread for them.

## Where the project stands (main at 3566348, 28 November 2026)

- Merged: T-006, T-101 to T-111, and T-114 (PR #45). README status was updated in PR #43, but it doesn't list T-114.
- Open: PR #46, the T-112 spec (tasks/112-vscode-undo-groups.md and helm-editor). T-113 is being drafted locally. Stream P is drafting Phase 2 task files (tasks/2NN-*.md) locally.
- docs/plan.md, AGENTS.md, tasks/TEMPLATE.md and .github/pull_request_template.md are unchanged since 13 October 2026 and describe the process as it was then.

## Rules both threads follow

Put these in both briefs, word for word if you can.

1. Read AGENTS.md before doing anything.
2. Edit only the files your brief names, and only within Khakha's grant in Stage 0. Anything else you think is stale goes into the PR description as a proposal, with the exact text you would write. Don't edit it.
3. Never change a row of the Decisions table in docs/plan.md. Never change a requirement, ID or acceptance column in docs/prd.md. Don't edit docs/research.md.
4. Describe only what the repo shows. Every fact you add cites the file, commit or PR it comes from, in the PR description if not in the text. Don't describe plans as done. Planned tasks are marked planned.
5. Write in the plain style the existing files use: short sentences, no em dashes, the same table shapes.
6. Don't touch tasks/112-*.md, tasks/113-*.md, tasks/2NN-*.md, any crate, any test, any benchmark, budgets.toml, or .github/workflows/. PR #46 and other threads own those.
7. These PRs change protected paths, so the protected-paths check fails until Khakha adds the approved-protected label. Say so in the PR description. Never add or remove that label.
8. Quote Khakha's Stage 0 grant in a "Grants" section of the PR description.
9. No council: these PRs change documentation only. Run cargo fmt --all --check and cargo build --workspace once to show nothing else changed, and report the results.
10. Commit messages: one short subject in the repo's style (for example "docs: record Phase 1's tasks and the review process in plan.md"), an optional body, and a last line "Refs: T-004" for process files or "Refs: none" otherwise.
11. Open a draft PR with .github/pull_request_template.md filled in. Mark it ready when CI is green apart from the protected-paths check. Never merge. Khakha merges.

## Agents and models

Both threads: Cursor, Claude Opus 5.5. Neither builds much, so neither counts toward the two-build limit.

## Stage 0: Khakha's grant

Pass this block to both threads, quoted. Khakha may have edited it before pasting:

"Grant from Khakha for the documentation refresh, 28 November 2026:
- Thread D1 may edit docs/plan.md, AGENTS.md, tasks/TEMPLATE.md and .github/pull_request_template.md. Thread D2 may edit tasks/006-bench-baseline.md, tasks/101-*.md to tasks/111-*.md, tasks/114-*.md and README.md.
- In docs/plan.md: add rows to 'First tasks' for T-006, T-110, T-111 and T-114 as done, and for T-112 and T-113 as planned, each with crate, PRD IDs and After from its task file; update the paragraph above the table so it says the table now covers Phase 1 and its follow-ups. Add a short status line under the Roadmap table: Phase 1's code is complete, with every task listed merged. [Keep the next sentence only if I have ruled on the gate:] Phase 1's gate passed on <date>. Update 'How agents do the work' and 'In T3 Code' to describe the process as it now runs: the three-delegate council and when it applies, written grants for edits to protected files, quoted in the PR; speed targets as ungated review aids with only budgets.toml's gate; bench-compare's fastest of three medians; a controlled comparison before a regression is called noise; the committed baseline in crates/helm-bench/baselines/ and its refresh script; and the agent fallback when one hits its usage limit. Don't change the Decisions table.
- In AGENTS.md: make the Commands section match .github/workflows/ci.yml (including cargo deny check and --locked), and add rules for written grants, not reading another editor's Vim emulation, reporting benchmark numbers (CI artifact, labelled local, mean or fastest median named), and refreshing the baseline. Keep every existing rule.
- In tasks/TEMPLATE.md: add 'Choices made and rejected' and 'Open questions for Khakha' sections, as T-108 to T-114 use them.
- In .github/pull_request_template.md: add cargo bench -p helm-bench to Commands run, and add 'Grants' and 'Council review' sections.
- In tasks/ files: where an open question has an answer recorded in a merged PR's description or a later task file, mark it answered and quote or cite the answer. Don't change any task's interface, rules, acceptance tests or budget text.
- In README.md: add T-114 to the Status list.
Anything else goes into the PR description as a proposal."

## Start both now, in parallel

### Thread D1: plan, agent instructions and templates

- Branch: t3/docs-process-refresh, from main.
- Brief: "Read AGENTS.md, docs/plan.md, docs/prd.md, tasks/TEMPLATE.md, .github/pull_request_template.md, .github/workflows/ci.yml, .github/protected-paths.txt, every file in tasks/, and the descriptions of merged PRs #34 to #45, which show how the process ran. Make the edits Khakha's grant allows for docs/plan.md, AGENTS.md, tasks/TEMPLATE.md and .github/pull_request_template.md. [Paste Stage 0's block.] For each claim about the process, cite the PR or file it comes from in the PR description. Then read docs/prd.md against what merged and list, as proposals only, any requirement whose wording the work showed to be unclear or wrong. Examples to check: ED-5's 'Vim test suite' against the 'Measured against Vim' lists in crates/helm-editor/src/vim.rs, and NF-1 against T-114's 1 MiB bracket cap. Also say whether anything merged bears on the GPUI pin in the Decisions table, as a proposal only. Open the draft PR."
- May touch: docs/plan.md, AGENTS.md, tasks/TEMPLATE.md, .github/pull_request_template.md.

### Thread D2: task files and README

- Branch: t3/tasks-answers-refresh, from main.
- Brief: "Read AGENTS.md, every file in tasks/ except 112, 113 and 2NN, README.md, and the descriptions of merged PRs #37 to #45. For each task file from tasks/006 to tasks/114, list every open question, choice held for Khakha, or 'Khakha decides' item. Find where it was answered: a PR description quoting Khakha, a granted commit, or a later task file such as tasks/111 or tasks/114. Make the edits Khakha's grant allows. [Paste Stage 0's block.] Where a question is answered, add the answer beside it with its source (PR number and quote, or task file). Where you find no answer, leave it open and list it in the PR description as still open. Change nothing else in a task file. Add T-114 to README.md's Status list. Open the draft PR. Its description has a table: task, question, answer or 'still open', and source."
- May touch: tasks/006-bench-baseline.md, tasks/101-*.md to tasks/111-*.md, tasks/114-*.md, README.md.

## After they merge

- Tell Khakha both PRs are merged, and pass on D1's PRD and Decisions proposals and D2's list of questions still open.
- When Stream P's Phase 2 task files merge, start one more short thread on the same terms: "Add a 'Phase 2 tasks' table to docs/plan.md, in the shape of 'First tasks', from the merged tasks/2NN-*.md files." It needs its own grant from Khakha. Ask for it then.
- When T-112 or T-113 merges, the thread that merges it also changes that task's row in docs/plan.md from planned to done, under the same grant. If Khakha doesn't extend the grant, tell Khakha the row is stale.

## What to tell Khakha as you go

- When each PR is ready, say so, and that it needs the approved-protected label.
- Pass on every proposal the threads make outside the grant, word for word.
````
