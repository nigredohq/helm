# Next step and T3 Code orchestrator prompt

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJhPVjKgq45SkP4JKgERPJrXG
- Started: 2026-11-09 12:56 UTC · Last activity: 2026-11-09 12:59 UTC · Resolved
- Outputs: `prompts/t3code-orchestrator-phase1.md` (see `../files/prompts/`)

---

### Khakha · 2026-11-09 12:56 UTC

Read the repo and tell me what is next step that we have to do also share the prompt for t3code, with orchestrator v2 we can tell a single agent and it will spawn threds for us and so create one orcestrator prompt for muliple thread

### Claude · 2026-11-09 12:56 UTC

I'll read what's on main and the open PRs first, then work out the next step and write the orchestrator prompt.

### Claude · progress (final state) · 2026-11-09 12:58 UTC

Next step and T3 Code prompt
- ✓ Read main, open PRs and tasks/
- ✓ Work out the next step and what can run in parallel
- ✓ Write the orchestrator prompt

### Claude · 2026-11-09 12:58 UTC

The next step is the T-107 implementation, the VS Code keymap and cursor motions. Its spec merged in #32 with 57 ignored tests and `todo!()` stubs, nobody has started the code, and there are no open PRs. T-101 to T-106 and T-110 are done.

Not much of this can run in parallel. T-107, T-108 and T-109 are all in `helm-editor`, and T-108 reuses T-107's `Motion` enum, so they go one after another, each as a spec PR and then an implementation PR. The one thing that can run alongside T-107 is a README fix, because its status list is stale (it says T-103 and T-105 are in progress and T-106 hasn't started).

The prompt in [t3code-orchestrator-phase1.md](../files/prompts/t3code-orchestrator-phase1.md) has five stages:
1. T-107 implementation and the README fix, in parallel.
2. T-108 spec.
3. T-108 implementation.
4. T-109 spec, then T-109 implementation.
5. A read-only check of the Phase 1 gate.

It includes the AGENTS.md rules, the protected paths and the `approved-protected` label. It tells the orchestrator to stop at every merge, because only you merge and add that label.

I couldn't find any documentation for an orchestrator in T3 Code's README or user docs. That means I wrote the prompt as plain instructions without checking its syntax.

You have one decision to make. Keystroke grouping (typing undoes as one step, using T-110's `amend`) has no task number yet. Vim's insert-mode undo probably needs it, but that's my guess. The prompt asks the T-108 spec thread to say whether grouping should come first.

### Coordinator → Claude · 2026-11-09 12:58 UTC

Khakha added tooling details for the orchestrator prompt (attached). Fold them in: which models do the work, and a final review stage by the named reviewers before Khakha merges manually.

_(Khakha's attached message is in the project chat; see `../project-chat/project-chat.md`.)_

### Claude · 2026-11-09 12:58 UTC

I updated [t3code-orchestrator-phase1.md](../files/prompts/t3code-orchestrator-phase1.md) with two new sections:
- **Agents and models.** Worker threads run Opus 5.5, through Claude Code or through Cursor. If a thread switches models partway, the PR description says when, as your PR template asks.
- **Review before every merge.** When a spec or implementation PR is ready and CI is green, the orchestrator starts three review threads: Composer, Opus and Astra. It merges their findings into one list and sends that to the worker thread. The worker fixes what it agrees with and explains what it rejects. Then the orchestrator tells you the PR is ready to merge by hand. Reviewers can't push, approve or merge, and nobody can edit a test because a reviewer asked for it.

The setup works with two caveats:
- **Opus reviewing Opus:** this is the least independent of the three reviews. It shares blind spots with the model that wrote the code. Astra and Composer are the independent checks.
- **Cursor support:** T3 Code's README lists Claude Code and Codex but not Cursor. I haven't checked whether it can drive Cursor or Astra as threads. If it can't, those reviews will have to run outside T3 Code.

### Khakha · 2026-11-09 12:59 UTC

You have to mention the models too

### Khakha · 2026-11-09 12:59 UTC

in th prompt

### Claude · 2026-11-09 12:59 UTC

The prompt now names a model for every thread in [t3code-orchestrator-phase1.md](../files/prompts/t3code-orchestrator-phase1.md). There's a table near the top, and each thread also has its own "Agent and model" line.

- **Specs and implementations** (T-107, T-108, T-109) run in Claude Code on Opus 5.5. A thread moves to Cursor on Opus 5.5 only if Claude Code hits its usage limit.
- **README fix and Phase 1 gate check** run in Cursor on Opus 5.5.
- **Reviewers** are Composer in Cursor, Opus 5.5 in Cursor and Astra in ChatGPT. The Opus reviewer runs in a fresh thread, so it isn't the one that wrote the PR.

How the threads are split between Claude Code and Cursor is my choice, so change it if you'd rather split them differently.
