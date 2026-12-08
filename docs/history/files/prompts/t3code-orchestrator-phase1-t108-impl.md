# Orchestrator prompt: implement T-108, then finish Phase 1, with the side streams in parallel

Paste everything below the line into T3 Code's orchestrator. It replaces t3code-orchestrator-phase1-vim-parallel.md, which ran as far as Stage 1. As before, I found no documentation for T3 Code's orchestrator syntax, so adjust the wording if it expects a specific format.

What the repo shows about yesterday's prompt (checked 27 November 2026):

- Thread A ran. The T-108 spec merged as PR #37 at 5f0c425, with the approved-protected label. It adds 95 acceptance tests, all still #[ignore = "T-108: not implemented yet"].
- Thread B ran. PR #36 (README: T-107 done, T-108 in progress) is open as a draft. It needs you to mark it ready and merge it.
- Thread D (T-108 implementation) has not started. There is no t3/t108-vim-modes branch.
- PR #37 merged with its ten open questions unanswered. There are no comments on the PR, and the task file still describes the choices the questions ask about. Questions 1, 2, 3 and 7 change what Thread D builds, so answer them before Thread D starts (Stage 0 below). If you don't, Thread D builds the spec as written, which is a fine default.
- Threads C, Stream 4 and Stream 5 leave nothing in the repo, so I can't tell whether they ran. Stage 1 runs each one only if you don't already have its report. Delete the ones you have.
- One fact for Thread C: CI already has a bench-record job that runs on every push to main and uploads its numbers as an artifact kept for 90 days (.github/workflows/ci.yml, line 310). So the gate's "baseline recorded" is partly true today. Whether a 90-day artifact counts as recorded is your call, and Thread C's brief asks it to lay that out.

How much can run in parallel: the Phase 1 code that is left is T-108 implementation, T-109 spec and T-109 implementation, all in helm-editor, each needing the one before it merged. That chain stays serial. Beside it run the T-109 task-file draft, the gate check, the Phase 2 draft, the GPUI spike, and a baseline-recording task if the gate check finds one is needed (it touches .github and helm-bench only, so it doesn't conflict with helm-editor work).

---

You are orchestrating work on the repo shubhook/helm, a Rust code editor. You spawn worker threads, give each one its brief, and wait for merges between stages. You do not write code yourself.

## Where the project stands (main at 5f0c425, 26 November 2026)

- Phase 1 (headless core) is in progress. T-101 to T-107 and T-110 are merged, specs and implementations both.
- The T-108 spec is merged (PR #37): tasks/108-vim-modes.md, stubs with todo!() bodies in crates/helm-editor/src/vim.rs, vim_commands.rs, editor.rs, dispatch.rs and command.rs, and 95 acceptance tests in crates/helm-editor/tests/ (vim_keymap.rs, vim_normal.rs, vim_visual.rs, vim_oracle.rs, vim_properties.rs, counts.rs, undo_groups.rs), each marked #[ignore = "T-108: not implemented yet"].
- The T-108 spec defers three benchmarks to the implementation PR: crates/helm-bench/benches/vim.rs with vim/w_b_1000_cursors_10mb, vim/d3w_undo_1000_cursors_10mb and vim/insert_100_chars_undo_10mb.
- T-109 has no spec yet.
- PR #36 (README status) is open as a draft. Khakha merges it whenever.
- CI's bench-record job uploads main's benchmark numbers on every push to main, kept 90 days.
- T-108 and T-109 are both in helm-editor, so their three remaining steps (T-108 implementation, T-109 spec, T-109 implementation) run one after another. Everything else in this prompt runs beside that chain.

## Rules every thread follows

Put these in every thread's brief, word for word if you can.

1. Read AGENTS.md before doing anything. It is the repo's standing instructions. The task file in tasks/ is the whole brief for a task.
2. Touch only the crates and files the task file names. If the work needs a change outside them, stop, write the proposal in the PR description, and wait for Khakha's written grant. Put a granted change in its own commit and quote the grant in the PR description.
3. Never edit anything under docs/, and never change a row of the Decisions table in docs/plan.md. Propose changes in the PR description.
4. Never change an acceptance test's assertions or a perf budget. In an implementation PR, the only allowed edits to an existing test file are deleting its #[ignore = "T-NNN: not implemented yet"] lines and any edit Khakha granted in writing, quoted in the PR description. New test files are fine. If a test looks wrong, say so in the PR description.
5. Protected paths are listed in .github/protected-paths.txt: tasks/**, docs/**, .github/**, deny.toml, rust-toolchain.toml, AGENTS.md, crates/helm-bench/budgets.toml, crates/helm-bench/src/**, edits to existing files in crates/helm-bench/benches/**, and edits to existing files in crates/*/tests/**. A PR that changes one fails the protected-paths check until Khakha adds the approved-protected label. Never add or remove that label. That failing check is expected on spec PRs and implementation PRs; say in the PR description that it is waiting for the label. If the check ends in startup_failure, tell Khakha. Don't push empty commits or close and reopen the PR to retrigger it.
6. Never copy code from Zed's editor crates (GPL) or from Helix (MPL-2.0). Don't read another editor's Vim emulation. Vim's own :help pages and running Vim itself are fine. Name every outside source followed in the PR description.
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
| Spec and implementation threads (D, E, F, G) | Claude Code | Claude Opus 5.5 |
| Fallback when Claude Code hits its usage limit | Cursor | Claude Opus 5.5 |
| README, gate, baseline and Phase 2 draft threads (C, H, I, Stream 4) | Cursor | Claude Opus 5.5 |
| GPUI spike (Stream 5) | Codex | GPT-6.1 Sol |
| Council delegate 1 | Claude Code | Claude Opus 5.5, high effort, a fresh thread that did not write the PR |
| Council delegate 2 | Codex | GPT-6.1 Sol, high effort |
| Council delegate 3 | Cursor | Gemini 4 Argon, high effort |

Don't switch a thread's model mid-thread unless it hits a limit. If it does switch, the PR description says when, as the PR template's "Agent and model" section asks.

## Council review before every merge

Every time a stage below says "wait for merge" on a code PR, do this first. It is the process PRs #34 and #37 used.

1. When the worker marks its PR ready and CI is green (apart from the protected-paths check waiting on the label), start one review thread per council delegate. Each gets the PR, the task file and AGENTS.md.
2. Delegate brief: "Review this PR against its task file and AGENTS.md. Check that it matches the spec's interface and rules, that no acceptance test changed except for removing the task's #[ignore] lines and any edit Khakha granted in writing, that no protected path changed beyond what the task or a quoted grant from Khakha allows, and that no dependency, unsafe block or threading code lacks the explanation AGENTS.md asks for. Look for correctness bugs the tests miss, and for work that grows faster than it should with input size. Report findings as a list, most severe first, with file and line. End with an overall score out of 10, a performance score out of 10, and SATISFIED or NOT SATISFIED. Don't push commits and don't approve or merge."
3. Collect the three reports into one list, drop duplicates, and send it to the worker thread. The worker fixes what it agrees with on the same branch, re-runs the commands in rule 9, and answers each finding it rejects with a reason. It still never edits an acceptance test to satisfy a reviewer.
4. Run another round on the new head until all three delegates are SATISFIED, or until two rounds in a row raise nothing new. Then the worker adds a "Council review" section to the PR description with a table of each delegate's scores per round and how each finding was handled. Scores are not averaged to override an objection.
5. Tell Khakha the PR is ready to merge, with the council outcome, and whether it needs the approved-protected label. Khakha merges by hand.

Spec PRs get one council round, aimed at the tests: whether they test what the PRD row asks for, and whether a wrong implementation could pass them. Khakha still edits the spec before it merges. Threads C, H, I and Streams 4 and 5 skip the council, except that Thread I's PR, if there is one, gets one round because it touches CI.

## Ordering rules for you

- Never run two threads that change the same crate at the same time. A spec PR for a task changes its crate too, because it adds stubs and tests there.
- A task's spec PR comes first and must be merged before its implementation thread starts.
- A task waits until the task in its "After" line is merged, even if its thread is finished.
- When a stage says "wait for merge", stop and tell Khakha which PR needs review. Don't start the next step of that stream until the PR is merged into main. Each new thread branches from the latest main.
- Khakha's laptop is an M2 with 8 GB. Don't run more than two threads that build the workspace or GPUI at the same time. Council delegates that run cargo count toward the two. Threads C, H and Stream 4 don't build much and can always run.

## The streams at a glance

| Stream | Threads | Touches | Depends on | Opens a PR |
| --- | --- | --- | --- | --- |
| 1. Vim (the critical path) | D, F, G | helm-editor, tasks/109, new bench files and their [[bench]] entries | Stage 0 answers; then each step on the previous merge | yes, three |
| T-109 design draft | E | tasks/109-vim-objects.md only, unpushed until F's step | starts when D starts | folds into F's PR |
| 2. README | H | README.md only | G merged | yes, one |
| 3. Gate check | C | nothing | nothing | no |
| 3b. Baseline record | I | .github/workflows/ and crates/helm-bench only | C's report and Khakha's go-ahead | maybe one |
| 4. Phase 2 task draft | one thread | nothing in the repo | nothing | no |
| 5. GPUI spike | one thread | a throwaway branch, never pushed | nothing | no |

Merge order on main: PR #36 (any time), then D, then F, then G, then H. Thread I's PR, if any, merges whenever Khakha approves it; it shares no file with Stream 1, except that both may add a [[bench]] entry to crates/helm-bench/Cargo.toml, so whichever merges second rebases on main first. Nothing in Streams 3, 4 and 5 merges.

## Stage 0: Khakha's answers before Thread D starts

Before you start Thread D, tell Khakha:

"PR #37 merged with ten open questions unanswered. Four of them change what the T-108 implementation builds. Answer these, or say 'as written' and the implementation follows the spec unchanged:
1. Grant an edit to crates/helm-editor/tests/commands.rs that adds count: None to its two CommandArgs literals, so the count becomes a CommandArgs field and resolve_counted, run_counted and CommandContext::count go away?
2. Grant a _ => unreachable!() arm in the match on Motion in tests/chunk_motions.rs and tests/chunk_crossings.rs, so Vim's motions can become public Motion variants? Two of three council reviewers preferred them crate-private either way.
3. Grant the de and dE change at the end of the text, exactly as PR #37's open question 3 lists it (one changed row in vim_normal.rs, three new rows, the vim.rs wording, and removing the skip in vim_oracle.rs)?
7. Keep the three benchmark targets as an ungated review aid, restate them relative to T-107's benchmarks in the same run, or drop them? And should the implementation add benchmarks for counted j/k, gg/G, counted $, dd at many cursors and visual mode, gated only by the 5% default?
Question 6 (who owns f, t, F, T, ;, , and r) decides T-109's scope; answer it before Thread F. The rest (4, 5, 8, 9, 10) can be answered any time; the spec's current choice stands until you do."

Pass Khakha's answers to Thread D as a quoted grant. A grant to change the spec's behaviour (questions 1 to 3) also changes tasks/108-vim-modes.md and vim.rs's docs, so Thread D makes those edits in the same granted commit. If Khakha doesn't answer within the session and says to go ahead, Thread D builds the spec as written.

Start Stage 1's side threads (C, Stream 4, Stream 5) now; they don't wait for Stage 0.

## Stage 1: implement T-108, with the side streams beside it

### Thread D: implement T-108

- Branch: t3/t108-vim-modes
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Starts after Stage 0.
- Brief: "Implement tasks/108-vim-modes.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's quoted answers to PR #37's open questions below. [Paste the answers, or 'Khakha said: as written.'] Put any granted edit to an existing test file, the task file or vim.rs's docs in its own first commit, and quote the grant in the PR description. Build Vim's motions on T-107's chunk readers, Reads, goal columns and delete_each, as the task file says; don't look up the line index for every char. Add crates/helm-bench/benches/vim.rs and its [[bench]] entry as the Performance budget section says. Report the three vim/ benchmarks' CI means from the bench job's artifact next to their targets, and the keymap/, editor/ and cursor/ comparisons against the base commit, since this task changes resolve and Editor's transaction path."
- May touch: crates/helm-editor/src/**, in existing test files only the T-108 ignore lines and granted edits, new files in crates/helm-editor/tests/, crates/helm-bench/benches/vim.rs, the [[bench]] entry in crates/helm-bench/Cargo.toml, and tasks/108-vim-modes.md only for a granted change.
- Council, then wait for merge.

### Thread E: draft the T-109 task file (prose only)

- Branch: t3/t109-vim-objects-spec, local until Stage 2.
- Agent and model: Claude Code, Claude Opus 5.5. This is the same thread that becomes Thread F, so the context carries over.
- Starts when Thread D starts. It doesn't touch helm-editor, so it doesn't conflict with D.
- Brief: "Draft tasks/109-vim-objects.md from the T-109 row of docs/plan.md and PRD ED-5, against the merged T-108 spec (tasks/108-vim-modes.md, crates/helm-editor/src/vim.rs) and Khakha's answers to PR #37's open questions. Write only the task file for now: goal, interface in prose, the list of acceptance tests you will write, what is out of scope, and open questions. Cover: text objects (iw, aw, iW, aW, the bracket and quote pairs, ip, ap) under d, c, y and visual mode; registers and y, p, P, with d and c starting to write registers; . repeat, which must replay the count (if the count is still outside CommandArgs, say how . records it from resolve_counted beside each Invocation); counts on i, a, o and the rest (3ix<Esc>), which T-108 left here; and :w :q :e. :w :q :e need file and window actions that helm-editor does not own; say how the command reaches them without helm-editor knowing about a window or files (for example by returning an action for helm-ui to perform). Registers need the system clipboard for '+' and '*' (ED-1); say how that reaches helm-ui the same way. If Khakha put f, t, F, T, ;, , and r into T-109 (PR #37 question 6), include them and the KeyState change they need; otherwise list them as out of scope. Don't add stubs or tests yet, and don't push. When T-108's implementation merges, you'll be told to continue."
- Has no PR of its own.

### Thread C: Phase 1 gate check (no code changes, no PR)

- Skip it if Khakha already has this report from yesterday's prompt; run only the bench-record part below.
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Read the Phase 1 gate in docs/plan.md: 'Property tests pass; rope microbenchmark baseline recorded.' On main, run cargo test --workspace and list every property test (proptest) by crate and file, with pass or fail. Run cargo bench -p helm-bench and report the numbers for the rope benchmarks in crates/helm-bench/benches/text.rs, labelled local. Then look at CI: the bench-record job in .github/workflows/ci.yml runs on every push to main and uploads an artifact kept 90 days. Find the latest bench-record artifact for main, report its rope numbers, and say what 'recorded' would mean with a 90-day artifact: what is lost when it expires, and whether anything else keeps the numbers. If you think the gate needs a durable baseline, propose in your report only the smallest task that would keep one (for example committing a baseline file under crates/helm-bench, or a release asset), with the files it touches. Change no files and open no PR."
- Give the report to Khakha. If it proposes a task and Khakha wants it, start Thread I.

### Thread I: record a durable rope baseline (only if Khakha asks for it after Thread C)

- Branch: t3/bench-baseline
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Khakha asked for this task after the Phase 1 gate report: [paste Thread C's proposal and Khakha's words]. Write the task file in tasks/ following tasks/TEMPLATE.md, then make the change. Touch only the files the task file names, which should be under .github/workflows/ and crates/helm-bench/. Don't change budgets.toml, bench-compare in crates/helm-bench/src, or any existing benchmark. Say in the PR description that it needs the approved-protected label."
- Doesn't touch helm-editor, so it runs beside Stream 1. It builds helm-bench, so it counts toward the two-build limit.
- One council round, then wait for Khakha. It doesn't block Stream 1.

### Stream 4: draft the Phase 2 task list (no repo changes)

- Skip it if Khakha already has this draft.
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Draft the Phase 2 task list for Khakha to edit. Phase 2 in docs/plan.md is 'GPUI window, text shaping, scrolling, input and IME; open, edit and save one file', with the gate 'Keypress, frame-time, startup and memory budgets met on a 10k-line file'. Read docs/plan.md, docs/prd.md (ED-1, ED-8, NF-1 to NF-7, NF-9), AGENTS.md and every file in tasks/ for how tasks are cut and sized. Include what T-108 left to helm-ui: calling end_undo_group on every open editor after a keymap switch, drawing visual-line mode as whole lines, and the cursor shape per mode. Write a table in the shape of the 'First tasks' table in docs/plan.md: ID (from T-201), task, crate, PRD IDs, After. Say for each task what its acceptance tests would check, and which tasks could run in parallel because they touch different crates. Phase 2 work sits mostly in helm-ui and helm; name any change it needs in helm-editor or helm-text, because those would wait for the Vim chain. Mark each guess as a guess. Return the draft as text. Write nothing to the repo and open no PR."
- Give the draft to Khakha. Don't turn it into task files. The plan says Khakha cuts Phase 2 after the Phase 1 gate passes.

### Stream 5: GPUI spike (throwaway, never pushed)

- Skip it if Khakha already has this report.
- Agent and model: Codex, GPT-6.1 Sol.
- Runs only while the laptop has room. Thread D plus one council delegate running cargo is already two builds; start the spike when one of them is idle.
- Brief: "This is a throwaway experiment to inform Phase 2. Work in a local branch named spike/gpui-window and never push it or open a PR. In a new binary crate outside the workspace members (or a scratch copy of the repo), depend on gpui at the version the Decisions table in docs/plan.md pins, with the toolchain in rust-toolchain.toml. Open a macOS window, draw a few lines of monospace text from a helm_text::Buffer, and handle typed keys and IME composition well enough to see what GPUI's input API gives you. Report: whether it builds with the pinned toolchain and the license allowlist in deny.toml (run cargo deny check on the spike), clean build time, binary size, time from launch to first frame, resident memory with a 10k-line file, which GPUI APIs you used for text shaping, scrolling and IME, and anything that would push a GPUI type into another crate's public interface. Mark local measurements as local. Copy no code from Zed's editor crates; GPUI's own examples are Apache-2.0 and fine, but name each one you followed."
- Give the report to Khakha alongside Stream 4's draft.

Wait for Thread D's PR to merge before Stage 2. Threads C and I and Streams 4 and 5 don't block anything.

## Stage 2: finish the T-109 spec

### Thread F: spec T-109 (Vim text objects, registers, . repeat, and :w :q :e)

- Same thread and branch as Thread E.
- Starts only after T-108's implementation is merged and Khakha has answered PR #37's question 6.
- Brief: "T-108 is merged. Bring main into your branch, update tasks/109-vim-objects.md for anything the implementation changed, then add the public interface as stubs with todo!() bodies and doc comments in crates/helm-editor/src and acceptance tests in new files under crates/helm-editor/tests, each marked #[ignore = "T-109: not implemented yet"]. Check the tests against a throwaway implementation that you do not commit, and say in the task file that you did. Measure table rows against Vim 9.1 (vim -u NONE -N) as T-108's spec did, and list every difference. If the spec sets a speed target, write it as a criterion mean on the CI ubuntu-latest bench job with a number, and say how it fits docs/plan.md's perf-hardware decision as Khakha answered PR #37's question 7. Open the spec PR with open questions for Khakha in the description, and list which ones block the implementation."
- May touch: tasks/109-vim-objects.md, crates/helm-editor/src/**, new files in crates/helm-editor/tests/, and new benchmark files in crates/helm-bench/benches/ with their [[bench]] entries.
- Council: one round on the tests. Then wait for merge, and make sure Khakha has answered the questions the PR marks as blocking.

## Stage 3: implement T-109

### Thread G: implement T-109

- Branch: t3/t109-vim-objects
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Starts only after the T-109 spec PR is merged.
- Brief: "Implement tasks/109-vim-objects.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's quoted answers to the spec PR's open questions below. [Paste them.]"
- Council, then wait for merge.

## Stage 4: close Phase 1

Start both when Thread G's PR is merged. They run in parallel.

### Thread H: final README status

- Branch: t3/readme-phase1-done
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Update the Status section of README.md: every Phase 1 task, T-101 to T-110, is done. If a baseline task from Thread I merged, add it to the list. Change nothing else in the repo."
- Done when the PR is open.

### Thread C again: Phase 1 gate report

- Agent and model: Cursor, Claude Opus 5.5. Use Thread C if it is still open, so it can compare with its early report.
- Brief: "Run the same gate check on the new main. Report which property tests ran and passed, the rope benchmark numbers, and whether a baseline is now recorded. Say what changed since your early report. Change no files and open no PR."
- Give the report to Khakha, with Stream 4's Phase 2 draft and Stream 5's spike report next to it. Also list the follow-up work T-108 and T-109 left out on purpose, from their Out of scope sections (for example VS Code's undo grouping, and f, t and r if T-109 didn't take them), so Khakha can decide where each goes. Don't write Phase 2 task files: Khakha cuts them after this gate passes.

## What to tell Khakha as you go

- Before Thread D: the Stage 0 questions.
- When a PR is ready for review, say which one, the council outcome, and whether it needs the approved-protected label.
- When Thread C, Stream 4 or Stream 5 reports, pass the report on as it is.
- When a worker needs a change outside its task's files, stop that thread and pass the proposal to Khakha. Resume only on a written grant.
- When a thread is blocked by a failing test it thinks is wrong, stop that thread and tell Khakha. Never let a thread edit the test to get past it.
