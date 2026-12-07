# Orchestrator prompt: implement T-112, prepare T-115 and T-113, settle the docs proposals, and ask about the Phase 1 gate

Paste everything below the line into T3 Code's orchestrator. It replaces t3code-orchestrator-phase1-close-phase2-start.md and t3code-orchestrator-docs-and-tasks-refresh.md. Everything those two prompts opened is merged, so this one starts from main at 23b1862.

What the repo shows (checked 29 November 2026, 13:00 IST):

- **Merged since the last prompts:** PR #45 (T-114, 28 November), PR #46 (the T-112 spec, with Khakha's seven answers recorded in tasks/112-vscode-undo-groups.md), PR #47 (task files' answered questions) and PR #48 (plan.md, AGENTS.md and the two templates). PRs #46 to #48 merged at 08:22 IST today.
- **Open PRs:** none.
- **CI on main at 23b1862:** test (macOS and Ubuntu), cargo-deny and bench-record all passed.
- **Ignored tests:** the 39 T-112 acceptance tests, in typing_groups.rs, vscode_undo.rs and typing_group_properties.rs. Nothing else is ignored.
- **Not on GitHub:** tasks/113 (Vim f, t, F, T, ;, , and r), the forward-search follow-up Khakha asked for on PR #45, and the Phase 2 task files. The T-113 and Phase 2 drafts were kept local, so this prompt asks those threads to report first.
- **docs/plan.md** lists T-112 as planned and has no row for T-113. Every other Phase 1 task is marked done.
- **README.md** lists T-114 as done. It doesn't list T-112. Its "Building and testing" block has `cargo deny check --all-features --locked`, which PR #48 reports as a usage error with cargo-deny 0.20.2.
- **crates/helm-bench/baselines/main.toml** is from 7638344 (PR #44). It predates T-114's cap and has no typing/ benchmarks, since those arrive with T-112.

Three things I found that change the plan:

1. **The forward-search follow-up changes an existing test.** crates/helm-editor/tests/vim_t114.rs, `a_bracket_object_with_no_pair_out_keeps_the_selection`, pins Helm's current rule with two rows (`va(a(a(d` and `vi(i(i(d` in `f(a(b|c)d)e`). Its comment says Vim 9.1 differs. Following Vim changes those two expected results, so the task needs Khakha's written grant naming that test.
2. **It also breaks a benchmark.** `vim_objects/di_paren_no_pair_10mb` puts its cursor on the middle `// 中文注释` line, and the next line holds `println!("{café} 😀 done")`. With Vim's forward search, `di(` there finds that pair and deletes its inside, and the benchmark's `assert_eq!(set.version(id), version, "di( finds no pair and edits nothing")` fails. That file is protected. The thread proposes the benchmark change, and Khakha grants it, before anything is written.
3. **The IDs.** T-113 stays the char-argument task, as the earlier prompts named it. I call the forward-search follow-up T-115. Both IDs are my labels until a task file merges.

Calls only Khakha can make, all in Stage 0:

- **Does Phase 1's gate pass?** No one has said so. Stream P's Phase 2 PR, and every Phase 2 thread, waits on this answer. Thread C's report from the previous prompt is the evidence; if it never arrived, Thread C runs it again now.
- **The T-115 grant.** A draft is in Stage 0. Edit it before pasting.
- **The PR #47 and #48 proposals.** PR #48 made 14 and PR #47 made 4, none applied. My recommendation for each is in Stage 0. The ones you accept go to Thread D3 or into T-115.
- **T-106 and T-107's four still-open questions** (PR #47). Thread V checks them against VS Code's public docs first, so you don't need to answer them today.

What runs in parallel now, and what waits:

| Now, in parallel | Waits for |
| --- | --- |
| Thread I: T-112 implementation (helm-editor, a new helm-bench file) | nothing |
| Thread F: T-115 measurements against Vim 9.1, task-file draft and benchmark proposal, kept local | pushes only after T-112 merges |
| Thread M: T-113 draft, kept local | spec PR after T-115 merges |
| Thread V: check T-106 and T-107's open questions against VS Code's docs, report only | nothing |
| Thread D3: process-file proposals Khakha accepts (AGENTS.md, PR template, README, plan.md, tasks/107) | Khakha's Stage 0 answers |
| Thread C: gate report, if the earlier one is missing | nothing |
| Stream P: report its Phase 2 table, kept local | PR after Khakha says the gate passes |

In helm-editor, one PR at a time: T-112 implementation, then T-115, then the T-113 spec, then the T-113 implementation. Phase 2's helm-ui and helm work runs beside that chain once the gate passes and P's task files merge. The real limit is builds: two at a time on the M2, and a GPUI build counts as two.

---

You are orchestrating work on the repo shubhook/helm, a Rust code editor. You spawn worker threads, give each one its brief, and wait for merges between stages. You do not write code yourself.

## Where the project stands (main at 23b1862, 29 November 2026)

- Every Phase 1 task in docs/plan.md's "First tasks" table is merged except T-112. The T-112 spec merged as PR #46, with its 39 acceptance tests ignored and Khakha's seven answers quoted in tasks/112-vscode-undo-groups.md.
- No PR is open.
- Planned in helm-editor, in this order: T-112 implementation, T-115 (follow Vim 9.1's forward search for bracket objects within T-114's 1 MiB cap), T-113 (f, t, F, T, ;, , and r). T-113's draft is local in Thread M.
- Phase 2: Stream P has local drafts of tasks/2NN-*.md. Khakha has not ruled on Phase 1's gate. Don't say or write anywhere that it passed.
- PRs #47 and #48 left proposals and still-open questions for Khakha, answered in Stage 0.

## Rules every thread follows

Put these in every thread's brief, word for word if you can.

1. Read AGENTS.md before doing anything. It is the repo's standing instructions. The task file in tasks/ is the whole brief for a task, together with Khakha's answers and grants quoted in your brief.
2. Touch only the crates and files your brief and task file name. If the work needs a change outside them, stop, write the proposal in the PR description (or your report, if you have no PR yet), and wait for Khakha's written grant. Put a granted change in its own commit and quote the grant word for word in the PR description's "Grants" section.
3. Never edit anything under docs/ without a quoted grant, and never change a row of the Decisions table in docs/plan.md. Propose changes instead.
4. Never change an acceptance test's assertions or a perf budget. In an implementation PR, the only allowed edits to an existing test file are deleting its #[ignore = "T-NNN: not implemented yet"] lines and edits Khakha granted in writing. New test files are fine. If a grant would need an assertion to change that it doesn't name, stop and ask. If a test looks wrong, say so in the PR description.
5. Protected paths are listed in .github/protected-paths.txt: tasks/**, docs/**, .github/**, deny.toml, rust-toolchain.toml, AGENTS.md, crates/helm-bench/budgets.toml, crates/helm-bench/src/**, edits to existing files in crates/helm-bench/benches/**, and edits to existing files in crates/*/tests/**. A PR that changes one fails the protected-paths check until Khakha adds the approved-protected label. Never add or remove that label. Say in the PR description that the check waits on it. If the check ends in startup_failure, tell Khakha. Don't push empty commits or close and reopen a PR to retrigger it.
6. Never copy code from Zed's editor crates (GPL) or from Helix (MPL-2.0). Don't read another editor's Vim emulation, and don't read Vim's source. Vim's :help pages, running Vim 9.1 yourself (vim -u NONE -N -i NONE -n, as PR #45 did), VS Code's public documentation, and GPUI's own Apache-2.0 examples are fine. Name every outside source in the PR description.
7. Add no new dependency without the reason in the PR description. Every unsafe block gets a // SAFETY: comment.
8. Speed claims come from measurements. CI numbers come from the bench job's artifact or summary, with the run. Local numbers are labelled local and never stand in for CI numbers. Say whether a number is a criterion mean or bench-compare's fastest of three medians. A benchmark over the 5% gate gets a controlled comparison (base and head from the same benchmark file, run alternately on one machine, instructions counted or compiled code compared, as PR #42 did) before anyone calls it noise.
9. Before marking a PR ready, run and report the commands in AGENTS.md:
   cargo build --workspace
   cargo test --workspace --locked
   cargo fmt --all --check
   cargo clippy --workspace --all-targets --locked -- -D warnings
   cargo deny --all-features --locked check
   cargo bench -p helm-bench --locked
10. Open a draft PR with .github/pull_request_template.md filled in. Mark it ready when CI is green apart from a protected-paths check that waits only on Khakha's label.
11. Commit messages: one short subject in the repo's style, an optional body, and a last line "Refs: T-NNN, <PRD IDs>". Refs is the last line. If your tool appends a trailer after it (Cursor adds "Co-authored-by: Cursor"), rebuild the commit without it before pushing.
12. Never merge a PR. Khakha merges.
13. Only helm-ui may use GPUI or know a window exists. No GPUI type appears in another crate's public interface. The UI thread never blocks (NF-9).
14. Refer to Khakha by name, not by a pronoun.

## Agents and models

| Role | Agent | Model |
| --- | --- | --- |
| Spec and implementation threads (I, F, M, and Phase 2 spec and implementation threads) | Claude Code | Claude Opus 5.5 |
| Fallback when Claude Code hits its usage limit | Cursor | Claude Opus 5.5 |
| Report, docs and task-file threads (V, D3, C, P, L) | Cursor | Claude Opus 5.5 |
| Council delegate 1 | Claude Code | Claude Opus 5.5, high effort, a fresh thread that did not write the PR |
| Council delegate 2 | Codex | GPT-6.1 Sol, high effort |
| Council delegate 3 | Cursor | Gemini 4 Argon, high effort |

Don't switch a thread's model mid-thread unless it hits a limit. If it does, the PR's "Agent and model" section says when, and which commits each agent wrote.

## Council review before every merge

Every time a stage says "wait for merge" on a code PR, do this first.

1. When the worker marks its PR ready and CI is green (apart from the protected-paths check waiting on the label), start one review thread per council delegate. Each gets the PR, the task file and AGENTS.md.
2. Delegate brief: "Review this PR against its task file and AGENTS.md. Check that it matches the spec's interface and rules, that no acceptance test changed except for removing the task's #[ignore] lines and any edit Khakha granted in writing, that no protected path changed beyond what the task or a quoted grant from Khakha allows, and that no dependency, unsafe block or threading code lacks the explanation AGENTS.md asks for. Look for correctness bugs the tests miss, and for work that grows faster than it should with input size. Report findings as a list, most severe first, with file and line. End with an overall score out of 10, a performance score out of 10, and SATISFIED or NOT SATISFIED. Don't push commits and don't approve or merge."
3. Collect the three reports into one list, drop duplicates, and send it to the worker thread. The worker fixes what it agrees with on the same branch, re-runs rule 9's commands, and answers each finding it rejects with a reason. It never edits an acceptance test to satisfy a reviewer.
4. Run another round on the new head until all three delegates are SATISFIED, or until two rounds in a row raise nothing new. Then the worker adds a "Council review" section to the PR description: a table of each delegate's scores per round, and how each finding was handled.
5. Only then tell Khakha the PR is ready to merge, with the council outcome and whether it needs the approved-protected label. If Khakha merges before the council finishes, collect the open findings and tell Khakha which ones need a follow-up task.

Spec PRs get one council round, aimed at the tests: whether they test what the PRD row asks for, and whether a wrong implementation could pass them. Threads V, D3, C, P and L skip the council.

## Ordering rules for you

- Never run two threads that push changes to the same crate at the same time. A spec PR changes its crate too, because it adds stubs and tests. Local drafts that aren't pushed don't count.
- A task's spec PR merges before its implementation thread starts. A follow-up task (T-115) puts its task file and its work in one PR.
- A task waits until the task in its After line is merged. Each new branch starts from the latest main, and a thread that drafted locally merges main into its branch before pushing.
- When a stage says "wait for merge", stop and tell Khakha which PR needs review.
- Khakha's laptop is an M2 with 8 GB. Don't run more than two threads that build the workspace at the same time. Council delegates that run cargo count toward the two. A GPUI build counts as two. When builds compete, the PR in council goes first, then the next PR in the helm-editor chain, then local drafts.

## The streams at a glance

| Stream | Threads | Touches | Depends on | Opens a PR |
| --- | --- | --- | --- | --- |
| 1. helm-editor chain | I (T-112 impl), then F (T-115), then M (T-113 spec and impl) | helm-editor, new helm-bench files, their task files, and granted test and bench edits | each on the previous merge | yes, four |
| 2. Reports | V, C | nothing | nothing | no |
| 3. Docs | D3 | AGENTS.md, .github/pull_request_template.md, README.md, docs/plan.md, tasks/107-vscode-keymap.md, and docs/prd.md only if granted | Khakha's Stage 0 answers | yes, one |
| 4. Phase 2 task files | P | tasks/2NN-*.md only | Khakha says the gate passes | yes, one |
| 5. Phase 2 work | one thread per task | helm-ui, helm, and the crates each task names | P merged; each task's After line | yes, two per task |
| 6. After T-112 merges | L (baseline refresh) | crates/helm-bench/baselines/main.toml | T-112 merged, its bench-record artifact | yes, one |

Merge order: in helm-editor, T-112 implementation, T-115, T-113 spec, T-113 implementation. D3, P and L can merge in any order relative to the chain, since they touch no crate source. Phase 2 PRs run beside the chain when they don't touch helm-editor or helm-text.

## Stage 0: Khakha's answers and grants

Khakha edits these blocks before pasting. Pass each to the thread named, quoted.

### 0.1 The Phase 1 gate (to you, the orchestrator)

Khakha's answer: "[Write one: 'Phase 1's gate passes, <date>.' / 'Not yet. Hold Phase 2.' / 'Show me Thread C's report first.']"

If the answer is "passes", Stage 2 runs. Otherwise P and every Phase 2 thread hold, and the rest of this prompt runs anyway.

### 0.2 Grant for T-115, to Thread F

"Grant from Khakha for T-115, 29 November 2026:
1. Follow Vim 9.1's forward search for bracket objects: when no pair encloses the cursor (in visual mode, the selection's start), take the next pair after it, including on later lines, as Vim 9.1 does when measured. Both brackets of that pair must lie in the same 1 MiB window T-114 uses, [start - 1 MiB, start + 1 MiB). A pair outside it counts as no pair. Quote objects, word objects and paragraph objects don't change.
2. In crates/helm-editor/tests/vim_t114.rs, the test a_bracket_object_with_no_pair_out_keeps_the_selection may change its two expected results to what Vim 9.1 gives, measured and quoted in the PR. Its name and comment may change to match. Put this in its own commit. No other assertion in any existing test file changes. If another one would, stop and tell me which.
3. crates/helm-bench/benches/vim_objects.rs: propose, before writing it, how di_paren_no_pair_10mb should change now that a pair exists after its cursor. Give the exact diff and what the benchmark will measure. Don't edit that file until I grant the diff.
4. In crates/helm-editor/src/vim.rs's 'Measured against Vim', remove the forward-search difference and list any case where Helm still differs from Vim 9.1.
5. [Delete this item if you don't want it.] PR #47's proposals 1 to 3: replace the stale comments at crates/helm-editor/src/vim.rs lines 263 and 264 and line 340, and at the top of crates/helm-editor/tests/vim_harness/mod.rs (lines 13 to 17), with the wording in PR #47's 'Proposals outside the grant'. Put them in one commit of their own, and change nothing else in vim_harness/mod.rs.
If a case such as counts (2di( with no pair), a visual selection, several cursors, or . repeat behaves in Vim 9.1 in a way this grant doesn't settle, list it as an open question with Vim's measured result before implementing it."

### 0.3 Answers to PR #48's and PR #47's proposals, to Thread D3

My recommendation is beside each. Khakha keeps, edits or deletes each line.

"Answers from Khakha to the proposals in PRs #47 and #48, 29 November 2026. Thread D3 may make these edits and no others:
- PR #48 proposal 1 (accept): AGENTS.md 'How a task works' step 4, and docs/plan.md 'In T3 Code' item 2, take PR #48's proposed wording: a PR is marked ready when CI is green apart from a protected-paths check that waits only on Khakha's label.
- PR #48 proposal 2 (accept): AGENTS.md step 1 and docs/plan.md 'In T3 Code' item 1 take PR #48's clause about an orchestrator's brief adding Khakha's answers and grants.
- PR #48 proposal 3 (accept): AGENTS.md 'Commit messages' gets PR #48's paragraph about trailers after Refs.
- PR #48 proposal 4 (accept): .github/pull_request_template.md's Commands run block matches AGENTS.md's six commands and flags.
- PR #48 proposal 5 (accept): README.md's 'Building and testing' block uses cargo deny --all-features --locked check.
- PR #48 proposal 6 (accept, since PRs #37, #40 and #45 already follow it): AGENTS.md's Vim rule adds 'Don't read Vim's source either.'
- PR #48 proposal 8, the Decisions table's Perf hardware row (Khakha's call; I recommend accepting, because it describes how CI already runs and doesn't change the decision): [accept / reject].
- PR #48 proposals 10 to 14, docs/prd.md (Khakha's call, row by row): [for each of 10 ED-5 acceptance, 11 ED-5 requirement listing f t F T ; , and r, 12 NF-1 single-key target, 13 NF intro, 14 NF-7 row: accept / reject / edit]. I recommend 10, 11, 13 and 14, which describe what merged. 12 changes a target, so it's a product decision.
- PR #47 proposal 4 (accept): tasks/107-vscode-keymap.md's Performance budget gets PR #47's sentence recording Khakha's 500 µs acceptance from PR #34. No other change to that file.
Proposals 7 and 9 of PR #48 need nothing: 7 was done in PR #47, and 9 proposed no change. PR #47's proposals 1 to 3 go to T-115 (0.2, item 5)."

### 0.4 Still-open questions (no answer needed today)

PR #47 left four: T-106's broken chord (keep dropping the breaking key, as VS Code does, or resolve it on its own), and T-107's 39 bindings, WordRight at a line end, and cmd-backspace from column 0 of an indented line. Thread V checks the last three against VS Code's public docs. Give Khakha V's report with the four questions. Khakha's answers become a follow-up task, T-116, that joins the helm-editor chain after T-113 unless Khakha moves it.

## Stage 1: start these now, in parallel

### Thread I: T-112 implementation (helm-editor)

- Branch: t3/t112-vscode-undo-groups, from main at 23b1862.
- Agent and model: Claude Code, Claude Opus 5.5. If Claude Code hits its usage limit, continue in Cursor with Claude Opus 5.5 and note the switch in the PR.
- Brief: "Implement tasks/112-vscode-undo-groups.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's seven answers quoted in its 'Open questions for Khakha' section. The only allowed change to typing_groups.rs, vscode_undo.rs and typing_group_properties.rs is deleting the #[ignore = \"T-112: not implemented yet\"] lines. Delete each #[expect(..., reason = \"T-112 interface stub; ...\")] once its stub is filled. Every T-101 to T-114 test must still pass unchanged. Add crates/helm-bench/benches/typing.rs and its [[bench]] entry in crates/helm-bench/Cargo.toml, as the spec's Performance budget section describes, and change no existing benchmark file. Report from the CI bench job: the typing/ benchmarks' criterion means (head-only in this PR), and bench-compare's result for editor/, cursor/, amend/, vim/, vim_objects/ and keymap/, which must stay within 5%. Don't edit docs/plan.md or README.md; another thread marks T-112 done after the merge."
- May touch: crates/helm-editor/src/**, the three T-112 test files (ignore lines only), crates/helm-bench/benches/typing.rs (new), crates/helm-bench/Cargo.toml (one [[bench]] entry).
- Needs the approved-protected label, because deleting ignore lines edits existing test files. Khakha checks the diff of the three test files before adding it.
- Full council, then wait for merge.

### Thread F: T-115 preparation, kept local (helm-editor)

- Branch: t3/t115-bracket-forward-search, from main. Don't push until T-112 merges.
- Agent and model: Claude Code, Claude Opus 5.5.
- Brief, part 1 (now): "Khakha asked on PR #45 for a follow-up task to follow Vim 9.1's forward search for bracket objects within T-114's 1 MiB cap. Here is Khakha's grant: [paste 0.2]. Read AGENTS.md, tasks/109-vim-objects.md, tasks/114-t109-followups.md (its measurements and the cap), and PR #45's description. Measure in Vim 9.1 (vim -u NONE -N -i NONE -n, binary, noeol, keys fed with feedkeys(..., \"xt\"), as PR #45 did): di( da( and the other bracket objects with no enclosing pair and a pair later on the same line, on a later line, and only before the cursor; with a count; in visual mode, including va(a(a( and vi(i(i( in f(a(b|c)d)e; at several cursors; with . repeat; and with the next pair partly or wholly outside 1 MiB. Draft tasks/115-bracket-forward-search.md from tasks/TEMPLATE.md (task ID T-115, PRD ED-5 and NF-1, After: T-114 and T-112), with the measured tables. Write new tests in crates/helm-editor/tests/vim_t115.rs that fail on main. List every existing test and benchmark that would change, with the exact diff. Write the proposal grant item 3 asks for. Then send me your open questions, the list of changed tests and the benchmark proposal for Khakha. You may implement locally to check the tests, but build only when the orchestrator says a build slot is free, and don't push."
- Brief, part 2 (after T-112 merges and Khakha answers): "T-112 is merged. Merge main into your branch, fold in Khakha's answers [paste them] and any granted benchmark diff [paste it], finish the change, and open the draft PR with the task file and the work together. Put each granted change to an existing file in its own commit and quote its grant. Report di_paren_no_pair_10mb (or its granted replacement) and every vim_objects/ benchmark's CI criterion means against base."
- May touch: tasks/115-bracket-forward-search.md (new), crates/helm-editor/src/**, crates/helm-editor/tests/vim_t115.rs (new), and only the granted lines of vim_t114.rs, vim_harness/mod.rs and benches/vim_objects.rs.
- Full council, then wait for merge.

### Thread M: T-113 draft, kept local

- Ask Thread M: "Report whether your tasks/113 draft (Vim f, t, F, T, ;, , and r) is finished, its open questions for Khakha, and any assumption that T-114 or the T-112 spec (now on main, with UndoGrouping on Keymap and dispatch setting the grouping) makes wrong. T-112's implementation will change Keymap, Dispatcher and Editor, and T-115 will change the bracket object code, so plan to rebase once both merge. Don't push. Don't build while Threads I and F hold the build slots."
- If Thread M never started, start it with its brief from t3code-orchestrator-phase1-t109-impl-close.md, with T-109 and T-114 now on main.
- Pass its open questions to Khakha now, so the answers are ready when its turn comes.

### Thread V: VS Code checks for T-106 and T-107's open questions, report only

- Agent and model: Cursor, Claude Opus 5.5. No build.
- Brief: "Read AGENTS.md, tasks/106-commands-keymap.md, tasks/107-vscode-keymap.md, crates/helm-editor/src/vscode.rs, and PR #47's 'Still open' list. Using only VS Code's public documentation on code.visualstudio.com (the default keybindings reference for macOS and the 'Key bindings' page), check: (1) each of the 39 bindings against VS Code's published macOS default, as a table of key, Helm command, VS Code command and match or differ; (2) what the docs say WordRight (cursorWordEndRight) does at a line end; (3) what they say deleteAllLeft does from column 0 of an indented line; (4) what they say about a chord broken by a key that isn't part of it. Where the docs don't say, write 'docs don't say'. Don't guess from memory, and don't read VS Code's source. Change no files and open no PR."
- Give the report to Khakha with the four questions from 0.4.

### Thread D3: process-file proposals

- Start only after Khakha has filled in 0.3. If Khakha rejects every line, skip it.
- Branch: t3/docs-proposals-refresh, from main.
- Agent and model: Cursor, Claude Opus 5.5.
- Brief: "Read AGENTS.md and the 'Proposals outside the grant' sections of PRs #47 and #48. Make exactly the edits Khakha's answers allow: [paste 0.3]. Use the proposals' wording unless Khakha edited it. Quote the answers in a 'Grants' section. Don't touch any crate, test, benchmark, tasks/112, tasks/113, tasks/115 or tasks/2NN file, or any row of docs/plan.md's 'First tasks' table. Run cargo fmt --all --check and cargo build --workspace once and report them. Open the draft PR. It needs the approved-protected label. No council."
- May touch: AGENTS.md, .github/pull_request_template.md, README.md, docs/plan.md (the 'In T3 Code' items and, if granted, the Decisions table's Perf hardware row), docs/prd.md (granted rows only), tasks/107-vscode-keymap.md (the one sentence).

### Thread C: Phase 1 gate report

- If Thread C's report from the previous prompt reached Khakha, skip this.
- Otherwise: "Run the Phase 1 gate check on main at 23b1862. Report which property tests ran and passed, by crate and file, and the rope benchmark numbers from bench-record's artifact on 23b1862, with the run. Say whether crates/helm-bench/baselines/main.toml is current (it is from 7638344, before T-114). Say whether you think the gate passes, with your reasons. The 39 ignored T-112 tests are a planned follow-up's, not a Phase 1 gate item; say whether you agree. Change no files and open no PR."
- Give the report to Khakha with 0.1.

### Stream P: report the Phase 2 task files' state

- Ask Stream P: "Report the table of Phase 2 task files you've drafted (ID, task, crates, PRD IDs, After), their open questions for Khakha, and the note on what Phase 1 left to helm-ui. Make sure the note has: feedback for a put refused by the 1 GiB limit (PR #42), helm-ui calling Editor::set_time before each key (T-112), and the GPUI version check PR #48's proposal 9 asks for in the first helm-ui task. Mark any task that changes helm-editor or helm-text, since it joins the helm-editor chain. Don't push yet."
- If it never started, start it with its Stage 1 brief from t3code-orchestrator-phase1-close-phase2-start.md.
- Give the table to Khakha next to Thread C's report.

## Stage 2: when Khakha says the gate passes

### Stream P: open the Phase 2 task files as a PR

- Brief: "Khakha says Phase 1's gate passes: [quote 0.1]. Fold in Khakha's edits and answers: [paste them]. Push t3/phase2-tasks and open a PR that adds only the tasks/2NN-*.md files. Say in the description that it needs the approved-protected label. Change nothing else."
- No council. Khakha reviews and merges.

### Phase 2 tasks, once P merges

- Start every Phase 2 task whose After line is met, one thread per task: spec PR (stubs with todo!() and doc comments, acceptance tests marked #[ignore = "T-2NN: not implemented yet"], a throwaway check you don't commit), one council round, merge, then the implementation PR with the full council.
- Run two Phase 2 tasks at once only if they touch different crates. A Phase 2 task that changes helm-editor or helm-text joins the helm-editor chain at the next free slot. Tell Khakha where it went.
- Phase 2's gate is the keypress, frame-time, startup and memory budgets on a 10k-line file (NF-1 to NF-7). The task that adds those benchmarks says how they run on CI's runners and what the GPUI spike measured locally, labelled local. It may not change budgets.toml without Khakha's written grant.
- Spec thread brief: "Write the spec PR for tasks/2NN-<name>.md. Read AGENTS.md, the task file, docs/prd.md for its PRD IDs, and the GPUI spike's report. Keep every GPUI type inside helm-ui. The UI thread never blocks; parsing, file IO and anything slow run on workers against snapshots. Check the tests against a throwaway implementation you don't commit. Open the spec PR with open questions for Khakha, marking which ones block the implementation."
- Implementation thread brief: "Implement tasks/2NN-<name>.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's quoted answers to its open questions below. [Paste them.]"

## Stage 3: the helm-editor chain

Run these one after another, each after the previous one merges:

1. T-112 implementation (Thread I, Stage 1).
2. T-115 (Thread F, part 2). Full council, then wait for merge.
3. T-113 spec. Thread M: "T-112 and T-115 are merged. Merge main into your branch, update tasks/113-vim-char-args.md for what changed, and fold in Khakha's answers: [paste them, or 'none yet']. Add the interface as stubs with todo!() bodies and doc comments in crates/helm-editor/src, and acceptance tests in new files under crates/helm-editor/tests, each marked #[ignore = \"T-113: not implemented yet\"]. Check them against a throwaway implementation you don't commit, and say in the task file that you did. Measure every row against Vim 9.1. Open the spec PR with open questions, marking which ones block the implementation." One council round, then wait for merge.
4. T-113 implementation. Branch t3/t113-vim-char-args. "Implement tasks/113-vim-char-args.md. Read AGENTS.md first. The spec is the whole brief, together with Khakha's quoted answers to its open questions below. [Paste them.]" Full council, then wait for merge.
5. T-116, if Khakha's answers to 0.4 change behaviour: a follow-up task with its task file and work in one PR.

## Stage 4: housekeeping after merges

- **Thread L, after T-112 merges.** Branch t3/baseline-t112. "Check that bench-record finished on main at T-112's merge commit. Run crates/helm-bench/baselines/refresh.sh <that commit's full sha>, as tasks/006-bench-baseline.md says, and commit the new main.toml. Check it as the task file's acceptance section says. Change nothing else. In the PR description, name the artifact and run, list the benchmarks new since 7638344's baseline (typing/ at least), and say the file records one run's numbers, not a target." No council.
- **plan.md and README rows.** When T-112, T-115 or T-113 merges, its row in docs/plan.md and the README's Status list are stale. Ask Khakha for a grant like this, and give it to a short Cursor thread: "Mark T-112 done, and add T-113 and T-115 rows to docs/plan.md's 'First tasks' table, each with crate, PRD IDs and After from its task file, done or planned as main shows. Make the same change to README.md's Status list. Change nothing else." If D3 is still open when the grant comes, D3 can take it instead.

## What to tell Khakha as you go

- Now: 0.1's gate question with Thread C's report and Stream P's table; 0.2 and 0.3 to fill in; Thread M's open questions; Thread V's report when it lands.
- When Thread F sends its measurements, changed-test list and benchmark proposal, pass them on word for word. F doesn't edit an existing test or benchmark until Khakha grants the exact change.
- When a PR is ready for review, say which one, the council outcome, and whether it needs the approved-protected label.
- When a benchmark goes over the 5% gate, say what the controlled comparison found before anyone calls it noise.
- When a worker needs a change outside its task's files, stop that thread and pass the proposal to Khakha. Resume only on a written grant.
- When a thread is blocked by a failing test it thinks is wrong, stop that thread and tell Khakha. Never let a thread edit the test to get past it.
