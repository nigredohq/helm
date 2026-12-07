# Orchestrator prompt: bring docs, agent instructions and task files up to date

Paste everything below the line into T3 Code's orchestrator. It runs beside the work in flight. It doesn't replace t3code-orchestrator-phase1-close-phase2-start.md.

What I checked (28 November 2026, 22:00 IST, main at 3566348):

- docs/ hasn't changed since 13 October. Its last commit is 5ebb3ae. The copies in the project folder (helm/plan.md, prd.md, research.md) match the repo exactly, so they're stale in the same ways.
- AGENTS.md, tasks/TEMPLATE.md and .github/pull_request_template.md haven't changed since 13 October either.
- Merged since then: T-006, T-101 to T-111, and T-114 (PR #45). README status was updated in PR #43, but it doesn't list T-114.
- Open: PR #46, the T-112 spec. It touches tasks/112-vscode-undo-groups.md and helm-editor.

What's out of date, file by file:

| File | What's stale |
| --- | --- |
| docs/plan.md, "First tasks" | The table stops at T-109. It has no row for T-006, T-110, T-111 or T-114, and none for the planned T-112 and T-113. Nothing says Phase 1's code is complete. |
| docs/plan.md, "How agents do the work" and "In T3 Code" | These describe the loop as it was on 13 October. Missing: the three-delegate council before merge; written grants for edits to protected tests, quoted in the PR; speed targets as ungated review aids, with only the 5% gate (your answer 7 on PR #37); bench-compare gating on the fastest of three medians; a controlled comparison before a regression is called noise; the committed baseline and its refresh script (T-006); and the Cursor fallback when Claude Code hits its limit. |
| docs/plan.md, Roadmap | No Phase 1 status. The Phase 2 task list goes in only after you say the gate passes and Stream P's task files merge, so that's a second, later edit. |
| docs/prd.md | I found nothing in the requirements that the work has contradicted. The thread checks and proposes only. It changes nothing in the PRD without a separate grant. |
| docs/research.md | Background notes. Leave it. |
| AGENTS.md, Commands | It says "CI runs the same ones", but CI also runs `cargo deny check` and passes `--locked` to clippy, test and bench. The rules also leave out practices every brief now repeats: written grants, the Vim-emulation reading ban, how to report benchmark numbers, and the baseline refresh. |
| tasks/TEMPLATE.md | It has no "Open questions" section and no "Choices made and rejected" section, but T-108 to T-114 all use both. |
| .github/pull_request_template.md | "Commands run" lists four commands and leaves out `cargo bench -p helm-bench`. There's no "Grants" section for quoted grants and no "Council review" section, though PRs #37 to #45 all added them. |
| tasks/108 and tasks/109 | Some open questions you answered still read as open. For example, T-108's questions 2 and 4 to 10, and T-109's questions 3 to 8. T-114 recorded question 6's change. |
| README.md | It doesn't list T-114. |

What I didn't treat as stale:
- **The Decisions table.** Nothing merged contradicts a row. The GPUI pin (0.2.2) is the one row the GPUI spike may have tested. If the spike found a reason to change it, that's your call, and it goes in as a proposal only.
- **The Phase 1 gate line.** I can't tell from the repo whether you've ruled on the gate, so the plan edit only says the gate passed if you put that in the grant.

How it runs beside the work in flight:
- **Two threads, no shared files.** Thread D1 edits plan.md, AGENTS.md and the two templates. Thread D2 edits task files 006 to 114 and the README.
- **No conflicts with what's open.** Neither touches tasks/112 (PR #46), tasks/113, tasks/2NN (Stream P) or any crate.
- **No builds.** Neither thread builds, so they don't count toward the two-build limit.
- **Merge order doesn't matter.** You can merge D1 and D2 in either order, and before or after #46.
- **The project folder copies.** Once D1 merges, I can copy the new plan.md over the copy in the project folder, so its threads read the current one.

The grant: AGENTS.md says agents never edit docs/ without your written grant, and docs/, tasks/, AGENTS.md and .github/ are protected. So Stage 0 holds the grant text, scoped to the changes above. Anything a thread finds outside that scope goes into its PR description as a proposal. Edit the grant before you paste if you want it narrower. In particular, delete the "Phase 1 gate passed" line if you haven't ruled on the gate.

---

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
