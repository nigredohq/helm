# Write next orchestrator prompt with parallel work

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJhVsRmp7w4ZcvtRNc5wqXzSf
- Started: 2026-11-26 04:47 UTC · Last activity: 2026-11-26 05:08 UTC · Resolved
- Outputs: `prompts/t3code-orchestrator-phase1-vim-parallel.md` (see `../files/prompts/`)

---

### Khakha · 2026-11-26 04:47 UTC

Check the git repo and share the next prompt top use, consider all the work that can be run in parallel

### Claude · 2026-11-26 04:47 UTC

I'll compare the repo against the plan and the phase 1 prompt, then draft the next prompt.

### Claude · progress (final state) · 2026-11-26 04:50 UTC

Next orchestrator prompt
- ✓ Read plan, PRD and the phase 1 prompt
- ✓ Check the repo's current state against the plan
- ✓ Split the remaining work into parallel streams
- ✓ Write the prompt and save it to project files

### Claude · 2026-11-26 04:50 UTC

I've written the next prompt and saved it as [t3code-orchestrator-phase1-vim-parallel.md](../files/prompts/t3code-orchestrator-phase1-vim-parallel.md). The paste-ready text is in my next message.

**Where the repo is.** main is at `fce6dd7` (10 Nov). T-101 to T-107 and T-110 are merged, nothing is still `#[ignore]`d, and there are no open PRs. T-108 and T-109 have no spec yet. The README still says T-107 is in progress.

**How much can run in parallel.** Less than you might hope. What's left of Phase 1 is T-108 spec, T-108 impl, T-109 spec, T-109 impl. All four are in helm-editor, and each needs the previous one merged, so that chain stays serial under the plan's one-thread-per-crate rule. The prompt runs these beside it:

1. A README refresh, which can merge any time.
2. An early Phase 1 gate check. The rope half of the gate doesn't depend on Vim. CI only compares each PR with its base, so "baseline recorded" may not be true today. It's better to find that out now than after T-109.
3. A T-109 task-file draft, prose only, written while T-108 is being implemented. It turns into the T-109 spec PR once T-108 merges, which cuts one wait.
4. A Phase 2 task-list draft, returned as text.
5. A throwaway GPUI spike that is never pushed. It reports build time, startup, memory and the IME API.

Merge order: README any time, then T-108 spec, T-108 impl, T-109 spec, T-109 impl, final README. Streams 2, 4 and 5 never merge anything.

**Three things you should know:**
- Streams 4 and 5 go a little ahead of plan.md, which says Phase 2 tasks get cut after the gate. Neither commits anything. Delete them if you'd rather wait.
- I swapped the reviewer step for the council that PR #34 used (Opus in Claude Code, GPT-6.1 Sol in Codex, Gemini 4 Argon in Cursor, with scores and SATISFIED per round). That's my reading of the PR description, so check that the agents and models match what you actually run.
- From T-107, I added two rules. Spec threads must write speed targets as a CI criterion mean with a number, since "far under a millisecond" needed your clarification mid-PR. Workers must stop and ask for a written grant before going outside their crate. I also capped concurrent builds at two, because the PR says your laptop is an 8 GB M2.

### Claude · 2026-11-26 04:51 UTC

Paste everything inside the block into T3 Code's orchestrator.

_(The full paste-ready prompt, about 20 KB, followed here in a code block. It is the same text as the body of [t3code-orchestrator-phase1-vim-parallel.md](../files/prompts/t3code-orchestrator-phase1-vim-parallel.md), from "You are orchestrating work on the repo shubhook/helm" to the end. It was not duplicated in this transcript. Its outline: where the project stands (main at fce6dd7); 12 rules every thread follows; agents and models table (Claude Code on Opus 5.5 for spec/impl threads, Cursor on Opus 5.5 for README/gate/Phase 2 draft, Codex on GPT-6.1 Sol for the GPUI spike, council of Opus 5.5 / GPT-6.1 Sol / Gemini 4 Argon); council review before every merge; ordering rules (one thread per crate, max two building threads on the 8 GB M2); streams table; Stage 1 (Thread A T-108 spec, Thread B README, Thread C early gate check, Stream 4 Phase 2 draft, Stream 5 GPUI spike); Stage 2 (Thread D T-108 impl, Thread E T-109 task-file draft); Stage 3 (Thread F T-109 spec); Stage 4 (Thread G T-109 impl); Stage 5 (Thread H final README, Thread C gate report); what to tell Khakha.)_

### Khakha · 2026-11-26 05:08 UTC

In one line tell me what exactly are we building today?

### Claude · 2026-11-26 05:08 UTC

Today we write the T-108 Vim spec (modes, motions, operators, counts), with the README fix, an early gate check, a Phase 2 task draft and a throwaway GPUI spike running beside it.
