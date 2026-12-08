# How Helm gets fast

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJhK5zMtrNZ52aUzAKjyLdKj6
- Started: 2026-10-13 18:31 UTC · Last activity: 2026-10-13 18:34 UTC · Resolved
- Outputs: `techniques.md` (see `../files/techniques.md`)

---

### Khakha · 2026-10-13 18:31 UTC

In a new thread explain what techniques are we incorporating in this build!

How are we going to make it faster and what kinda problems are we solving

### Claude · 2026-10-13 18:32 UTC

I'm reading the research, plan and PRD to pull out the techniques and the problems each one solves.

### Claude · progress (final state) · 2026-10-13 18:33 UTC

Explaining Helm's techniques
- ✓ Read research, plan and PRD
- ✓ Checked what the repo already has
- ✓ Wrote the explanation to techniques.md

### Claude · 2026-10-13 18:33 UTC (edited 18:33)

I wrote the full explanation in [techniques.md](../files/techniques.md). Here's the short version.

**What we're fixing.** Cursor is a VS Code fork, so they share the same problems. A browser engine (Electron) draws the UI, extensions run on Node, the old TypeScript server ran on Node, and neither editor was built for agents editing many files at once.

**How Helm gets faster and lighter:**
- **GPU drawing with GPUI** instead of a web page, aiming for 120 fps.
- **A rope for text** (ropey). Edits stay cheap on huge files, and a snapshot costs about as much as copying a pointer.
- **The UI thread never waits.** Parsing, language servers, search and git run on worker threads against snapshots, and the UI throws away stale results.
- **Tree-sitter** handles highlighting and re-parses only what changed.
- **Native language servers** (TypeScript 7, gopls, rust-analyzer). Each starts only when needed and stops when idle. Helm ships no Node at all.
- **No extension host in v1.**
- **Agents run in their own processes over ACP**, so their memory isn't Helm's. Their multi-file edits show up as diffs you can review and undo in one step.

**What's already in the repo:** CI on macOS and Linux, the protected-paths check, and the base-vs-head benchmark job from PR #11 (T-005). Right now the only benchmark is a placeholder, and T-101 replaces it with real rope benchmarks.

One caveat. Helm can't fix rust-analyzer using 12 to 16 GB on big projects, and every speed number in the docs is still a target, not a measurement.

### Coordinator → Claude · 2026-10-13 18:33 UTC

Two corrections for your reply and techniques.md. The base-vs-head benchmark job came from PR #11 (T-005); PR #14 was the docs wording fix. And the other thread just updated the project-file copies of plan.md, prd.md and research.md to match #14, so the "still says rolling baseline" caveat is stale. Re-check the files, then fix both in techniques.md and edit your reply in place. No new reply needed.

_(The reply above is the edited version that already includes these corrections.)_
