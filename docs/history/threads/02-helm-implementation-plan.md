# Helm implementation plan

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJhXaH9kv79GdYeyyVv7ov3XV
- Started: 2026-10-13 05:31 UTC · Last activity: 2026-10-13 08:32 UTC · Resolved
- Outputs: artifacts "Helm implementation plan" (https://claude.ai/code/artifact/f49faa8e-fcaa-47e1-8175-b434cd7b1834) and "Helm v1 PRD" (https://claude.ai/code/artifact/e34bb8dd-5642-4aaf-944d-821d1fca6ef1), files `prd.md`, `plan.md`, `research.md` (see `../files/`)

---

### Khakha · 2026-10-13 05:31 UTC

Draw a plan for the implementation of @Helm: making a fast, light Rust editor

I know this is going to be big project and I'm not in a hurry and even tho we are not going to write code by hand, most of those work will be deligated to AI, I'm here to make decisions that matter.

### Claude · 2026-10-13 05:31 UTC

Reading the research doc first, then building the plan around the decisions you'll need to make.

### Claude · progress (final state) · 2026-10-13 05:35 UTC

Helm implementation plan
- ✓ Read the research doc and thread
- ✓ Wrote the decisions table and goals
- ✓ Wrote the agent workflow and risks
- ✓ Drew the architecture and roadmap

### Claude · 2026-10-13 05:35 UTC

The plan is in [Helm implementation plan](https://claude.ai/code/artifact/f49faa8e-fcaa-47e1-8175-b434cd7b1834). You can edit it inline or leave comments.

Five decisions block the first phase, because agents will build on them from the first commit:
1. **First OS.** I recommend only the one you code on every day. Which is it?
2. **UI toolkit.** I recommend GPUI, pinned to a version. I believe its crate is Apache-2.0 while Zed itself is GPL, but that needs checking before you commit to it.
3. **Helm's license.** I recommend MIT/Apache-2.0, with a rule that agents copy no code from Zed or Helix.
4. **Public or private repo.** I recommend private until v1, because public code ends up in training data and would leak the held-out benchmark tasks.
5. **How agents are compared.** I recommend head-to-head runs on about one task in four, not all of them. Running every task through every agent multiplies your review time.

Five more decisions can wait until a later phase. Each has a recommendation in the doc's table.

The roadmap runs from a headless text core (Phase 1) to an agent panel (Phase 7). Each phase has a gate to pass, and v1 is done when you've used Helm instead of VS Code for a week.

### Khakha · 2026-10-13 07:44 UTC (edited 07:54)

1. I use MacOS as my primary device and a Linux device as a secondary device.

2. Nah, screen reader support is not needed for v1
3. It's going to be a public repo from the beginning
4. Agent comparison is not needed from the start; I will tell you when we implement it.
5. We will use dual licensing both MIT and Apache-2.0
6. GPUI is fine

### Claude · 2026-10-13 07:45 UTC

Got it. I'll update the plan with these six decisions and check GPUI's license first.

### Claude · 2026-10-13 07:46 UTC (edited 07:54)

I've put your decisions into [Helm implementation plan](https://claude.ai/code/artifact/f49faa8e-fcaa-47e1-8175-b434cd7b1834). Nothing open blocks Phase 0 now.

GPUI checks out. Its crate is Apache-2.0 and published on crates.io, so Helm can depend on it without taking on Zed's GPL.

The license is recorded as MIT OR Apache-2.0, so users can pick either one. [Edit: updated after you confirmed MIT and Apache-2.0.]

Two consequences of your choices are now in the plan:
- With a public repo, the benchmark tasks you hold back for testing new agent versions will need a private repo once comparison starts.
- v1 targets macOS, but tests for the parts of Helm that don't need a window run on Linux CI from the start. That makes the Linux port later mostly about the window, fonts and input.

Five decisions are still open, and none is needed before Phase 1: editing keys, text buffer, benchmark hardware, v1 scope and agent protocol. Each has my recommendation in the doc.

### Khakha · 2026-10-13 08:12 UTC

1. Editing model: Both
2. Text Buffer: Ropey
3. Benchmark is a future add-on it's not what it sounds like (I have different plans for it) - Not in v1
4. Go with your recommendation
5. Go with your recommendation

### Claude · 2026-10-13 08:12 UTC

Understood: both editing models, ropey, agent benchmarking out of v1, and my picks for scope and ACP. Updating the plan now.

### Claude · 2026-10-13 08:13 UTC

[Helm implementation plan](https://claude.ai/code/artifact/f49faa8e-fcaa-47e1-8175-b434cd7b1834) now records all eleven decisions, and none is open. I removed agent benchmarking from the plan entirely.

Two choices of mine to check:
- **Vim keys for the modal mode.** You said both editing models, and I picked Vim over Helix-style keys because more people know Vim. Its key handling is built without a window in Phase 1, alongside the VS Code keys. Tell me if you meant Helix.
- **I kept the speed checks in CI.** These are different from your benchmark add-on. They make CI fail a change that slows typing, scrolling or startup past the limits in the plan, and that speed is the reason for building Helm. They run on standard CI machines, with no dedicated hardware in v1. Say so if you want them out of v1 too.

### Coordinator → Claude · 2026-10-13 08:24 UTC

The user approved the plan in the project chat and asked for a final plan plus a PRD. They'll orchestrate the coding agents with T3 Code, so shape both for that. Their message is attached.

### Claude · 2026-10-13 08:25 UTC

Drafting the PRD now, then I'll finalize the plan with a T3 Code workflow and a first task backlog.

### Claude · progress (final state) · 2026-10-13 08:27 UTC

Final plan and PRD
- ✓ Wrote the PRD
- ✓ Checked how T3 Code runs agents
- ✓ Finalized the plan for T3 Code

### Claude · 2026-10-13 08:27 UTC

Both are ready: [Helm v1 PRD](https://claude.ai/code/artifact/e34bb8dd-5642-4aaf-944d-821d1fca6ef1) and the final [Helm implementation plan](https://claude.ai/code/artifact/f49faa8e-fcaa-47e1-8175-b434cd7b1834).

Two defaults I picked need a check from you:
- **v1 targets macOS 14 or later on Apple silicon**, and Intel Macs go untested. Tell me if your Mac is older or Intel.
- **v1 release builds are unsigned.** Signing and notarizing need a paid Apple developer account, and you're the only user for now.

The PRD gives every requirement an ID, such as ED-5 for Vim mode, along with the test that proves it. The plan now covers how to run tasks in T3 Code, one thread per task. It also has the first 14 tasks for Phases 0 and 1, in order, ready to start as threads.

### Coordinator → Claude · 2026-10-13 08:30 UTC

The user wants every doc as a .md file because agents will read them. Please write the PRD and the final plan as Markdown files under /mnt/project-files/helm/, and attach them with attached_outputs. Also convert the research doc from the research thread (https://claude.ai/code/artifact/770f6871-5b61-4f26-8792-053363292830) into the same folder, since that thread is done. Their message is attached.

### Claude · 2026-10-13 08:30 UTC

Writing the PRD, the final plan and the research doc as .md files in the shared helm folder now.

### Claude · 2026-10-13 08:32 UTC

The three docs are now Markdown files in the shared helm folder:
- [prd.md](../files/prd.md)
- [plan.md](../files/plan.md)
- [research.md](../files/research.md)

The files link to each other by relative path, so they still work once copied into the repo. I made three changes so agents can read them:
- Diagrams are now plain-text trees and tables.
- Files that say "you" now state who that means.
- I cut agent benchmarking from the research file and added a header saying the plan and PRD override it.

From now on, I'll treat the .md files as the source and stop updating the online docs.
