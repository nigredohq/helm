# Orchestrator prompt: T-109 task-file draft and a durable bench baseline, beside PR #38's council

Paste everything below the line into T3 Code's orchestrator. It starts two threads while PR #38 (the T-108 implementation, draft at 6a4527e) is in council. The gate check, the Phase 2 draft and the GPUI spike are already running, so this prompt leaves them out. It doesn't replace t3code-orchestrator-phase1-t108-impl.md; it pulls Thread E (and its follow-on, Thread F) and Thread I out of it as standalone briefs.

Three notes before you paste it:

- PR #38's branch already has the Stage 0 grants applied: the count is a field of CommandArgs (e08e0d6), and de and dE at the end of the text delete the last char (4da2a7b). Thread E drafts against that branch, not against main, because main still has resolve_counted and run_counted.
- The baseline thread was meant to start after the gate check reports. The gate check is still running, so this brief has the thread open a draft PR and wait. Compare it with the gate report before you merge it, and close it if the report says a 90-day artifact is enough.
- I gave the baseline task the ID T-006, because it extends T-005's bench harness. That is my guess. Change it if you want another ID, for example if T-111 is already meant for f, t and r.

---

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
