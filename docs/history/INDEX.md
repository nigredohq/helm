# Helm project export: index

Everything from the claude.ai project "Helm", exported on 2026-12-07. It covers Oct 13 to Dec 7, 2026: 15 work threads, the full project chat, every project file, every published artifact and every upload. Times are UTC.

Use this file as the entry point. Point Claude Code or T3 Code at this folder (or copy it into the repo as `context/` or similar, outside `docs/`, since AGENTS.md protects `docs/`).

## Layout

| Path | What it holds |
| --- | --- |
| `INDEX.md` | This file: thread summaries, decisions, open questions, current state |
| `README.md` | How to import and use the export |
| `project-chat/project-chat.md` | The full top-level chat between Khakha and the coordinator, in order |
| `threads/NN-*.md` | One file per thread: title, dates, and every question, answer, progress note and output in order |
| `files/` | Project files: `research.md`, `prd.md`, `plan.md`, `techniques.md`, `diagrams/*.excalidraw` |
| `files/prompts/` | The 11 T3 Code orchestrator prompts, in full |
| `artifacts/` | The 4 published artifacts (research, plan, PRD, blog post) as Markdown |
| `uploads/` | 11 screenshots Khakha uploaded, with a table matching each to its message |
| `project-settings.md` | What could be read of the project's settings |

Long orchestrator prompts appear once, in `files/prompts/`. Thread and chat files link to them instead of repeating them.

## Threads

| # | Thread | Dates | Summary |
| --- | --- | --- | --- |
| 01 | [Fast Rust editor research](threads/01-fast-rust-editor-research.md) | Oct 13 | Research on why VS Code is heavy and how a Rust editor can be fast: GPU rendering (GPUI), a rope with cheap snapshots, a UI thread that never blocks, native language servers (TS 7, gopls, rust-analyzer), ACP for agents, and CI perf budgets. Output: the research doc. |
| 02 | [Helm implementation plan](threads/02-helm-implementation-plan.md) | Oct 13 | Khakha answered eleven decisions (macOS first, GPUI, ropey, MIT OR Apache-2.0, public repo, VS Code and Vim keymaps, ACP only, no agent benchmarking in v1). Produced the PRD with requirement IDs and the eight-phase plan with the Phase 0 and 1 task list. |
| 03 | [Review repo setup, pick next step](threads/03-review-repo-setup-pick-next-step.md) | Oct 13 to 15 | The longest thread. Phase 0 (T-001 to T-005: workspace, CI, protected paths, AGENTS.md, bench harness) and early Phase 1: ready-to-paste agent prompts, PR reviews, the cargo-deny wildcard fix, required checks, the base-vs-head bench design, and the README. |
| 04 | [How Helm gets fast](threads/04-how-helm-gets-fast.md) | Oct 13 | Plain explanation of the speed techniques. Output: `files/techniques.md`. |
| 05 | [Helm progress for a tweet](threads/05-helm-progress-for-a-tweet.md) | Oct 14 to 15 | Two drafts of tweets and threads about progress. |
| 06 | [Helm on Hacker News](threads/06-helm-on-hacker-news.md) | Oct 15 | A Show HN draft, with the advice to wait until there's a window to show. |
| 07 | [Helm development blog](threads/07-helm-development-blog.md) | Oct 15 | The "Building Helm" blog post covering the first three days, rewritten in Khakha's first-person voice. Output: `artifacts/building-helm.md`. |
| 08 | [Helm lines of code](threads/08-helm-lines-of-code.md) | Oct 15 | Line counts and a projected v1 size, reviews of PRs #30 (T-106) and #31 (T-110), bench tables, and the T-107 spec written as PR #32. |
| 09 | [Helm architecture diagrams](threads/09-helm-architecture-diagrams.md) | Oct 21 | Two Excalidraw diagrams: crate architecture and system design. Output: `files/diagrams/`. |
| 10 | [Next step and T3 Code orchestrator prompt](threads/10-next-step-and-t3-code-orchestrator-prompt.md) | Nov 9 | First orchestrator prompt for running Phase 1 in T3 Code with parallel threads and a three-model council review. |
| 11 | [Faster CI](threads/11-faster-ci.md) | Nov 9 | Sharded the bench job to cut CI time. Output: PR #35, merged. |
| 12 | [Set CI time limit for 1,000-cursor benchmarks](threads/12-set-ci-time-limit-for-1000-cursor-benchmarks.md) | Nov 9 to 26 | Set a 500 µs target for T-107's 1,000-cursor benchmarks (PR #34) and approved adding `TextBuffer::chunk_at` to helm-text. |
| 13 | [Write next orchestrator prompt with parallel work](threads/13-write-next-orchestrator-prompt-with-parallel-work.md) | Nov 26 | Orchestrator prompt for T-108 (Vim modes) with parallel streams. |
| 14 | [Write next orchestrator prompt from repo state](threads/14-write-next-orchestrator-prompt-from-repo-state.md) | Nov 27 to 28 | Six orchestrator prompts and many grant answers covering T-108, its council fixes (T-111), T-109, T-114, closing Phase 1 and the docs refresh (PRs #47, #48). |
| 15 | [Write next parallel orchestrator prompt](threads/15-write-next-parallel-orchestrator-prompt.md) | Nov 29 | Prompts for the T-112 implementation and T-115 draft, the follow-up after PR #49, and the reply after PRs #50 and #51. |

The project chat ([project-chat.md](project-chat/project-chat.md)) holds everything between threads: onboarding, routing, short Q&A (including one on cloud credits on Oct 15), Khakha's pasted orchestrator reports from Nov 27 to 29, the coordinator's paste-ready grant replies, and the export request on Dec 7.

## Key decisions

From the plan's Decisions table (Oct 13), unchanged since:

- macOS first (macOS 14+, Apple silicon), Linux second. Headless crates are tested on Linux CI too.
- UI toolkit is GPUI, pinned. Only `helm-ui` may use it.
- License MIT OR Apache-2.0. Public repo from the start. No code copied from Zed's editor (GPL) or Helix (MPL-2.0).
- Text buffer is ropey behind Helm's own trait.
- Both a VS Code keymap and a Vim keymap, switchable in settings.
- Agents only through ACP, each in its own process.
- No agent benchmarking in v1. No screen reader support in v1. No plugins in v1.
- No dedicated benchmark machine. Benchmarks run in CI.

Made later, in threads and the chat:

- **Benchmarks compare base against head** in one CI job, three alternating rounds, fastest of three medians, with a 5% budget. This replaced the plan's "rolling baseline" idea (thread 03). The bench job was sharded in PR #35 (thread 11).
- **Every task goes through a spec PR then an implementation PR.** Tests merge first, marked `#[ignore]`. Protected paths need Khakha's `approved-protected` label, and any change to a protected file needs a written grant quoted in the PR.
- **1,000-cursor benchmarks have a 500 µs target** (thread 12). `TextBuffer::chunk_at` was granted in helm-text.
- **Council review:** each implementation PR is reviewed by three models (Opus 5.5, GPT-6.1 Sol, Gemini 4 Argon) before it's marked ready (threads 10 to 15).
- **T-108 Vim differences:** five measured differences from Vim stay documented rather than matched (chat, Nov 27).
- **T-109 answers:** bracket scans capped at 1 MiB each way, repeated `a(`/`i(` grow outward, escaped quotes by odd backslash count, silent 1 GiB put limit (chat, Nov 28).
- **Vim's forward search for bracket objects** goes in a follow-up task, T-115, not in PR #45.
- **T-112 VS Code undo grouping:** 1 s typing pause, every cursor move ends the step, Enter starts a step that following typing joins, and the keymap carries the grouping (chat, Nov 28).
- **Editor task order:** T-114, then T-112, then T-115, then T-117, then T-113.

## Current state (last activity Nov 29, 2026)

- **Merged:** Phase 0 (T-001 to T-006), Phase 1 tasks T-101 to T-111, T-114, the T-112 spec and implementation (PR #49), and the docs refresh (PRs #47, #48). Phase 1's code is complete.
- **PR #51** (baseline refresh) was ready to merge with every check green.
- **PR #50** (T-112 in plan.md and README) failed bench on three `text/` benchmarks with no code change. The coordinator judged it runner noise and wrote a reply granting a fix to the stale `docs/plan.md` line 92.
- **Claude Code hit its weekly limit on Nov 29.** Threads and council delegate 1 moved to Cursor with Claude Opus 5.5 until it reset.
- Nothing in this export says what happened in the repo after Nov 29. Check `git log` and open PRs before acting on anything here.

## Open questions (as of Nov 29)

1. **Phase 1 gate ruling.** Khakha hasn't ruled whether Phase 1's gate passes. Phase 2 (the first window) waits on it, and the plan.md "gate passed on <date>" sentence waits too.
2. **T-115 (Vim forward search), part 2.** Needs answers to Thread F's five questions, a choice of how to change the `di_paren_no_pair_10mb` benchmark (it must still measure a no-pair scan inside the 1 MiB window), and which agent runs it.
3. **T-117.** Which findings from T-112's post-merge council go in it. The coordinator recommended 1 and 2, and 3 optionally.
4. **PR #49's description.** Replace "Council review: None yet" with the council table (the coordinator recommended yes).
5. **T-113 (`f`, `t`, `F`, `T`, `;`, `,`, `r`).** Its spec waits for T-115 and T-117 to merge.
6. **The 18 proposals from PRs #47 and #48.** Recommendations are in section 0.3 of `files/prompts/t3code-orchestrator-t112-impl-t115-parallel.md`.
7. **NF-1's single-key target.** A product call with no recommendation.
8. **Pronoun in `tasks/109-vim-objects.md`.** It calls Khakha "he" twice. Khakha's call whether to change it.
9. **T-110 large-selection copy.** Claude's T-110 review found each keystroke after typing over a large selection copies the replaced text (1.45 ms per key at 10 MB). The blog post says the fix is "on my list". This export doesn't show whether a task was cut for it.

## Working model

Khakha said on Dec 7 they want to take a bigger part than pasting prompts and delegate only implementation. The split the coordinator suggested: Khakha owns the PRD, the task breakdown, module interfaces, and review of every PR's diff. Agents write the implementation against those. In practice that means writing each `tasks/NNN-*.md` spec yourself (using `tasks/TEMPLATE.md`) rather than having an orchestrator prompt generate it.
