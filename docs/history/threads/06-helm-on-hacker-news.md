# Helm on Hacker News

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJhJkFkkqvwe29TPHFX8jveLh
- Started: 2026-10-15 14:35 UTC · Last activity: 2026-10-15 14:36 UTC · Resolved
- Outputs: Show HN draft (for later), reproduced below

---

### Khakha · 2026-10-15 14:35 UTC

I wanna write a news about Helm in Hacker News?

Is this a good idea, if yes then draft a new for me.

### Claude · 2026-10-15 14:35 UTC

I'll check what's on main and what the plan says is shipped, then tell you whether a post makes sense now.

### Claude · draft card "Show HN draft (for later)" · 2026-10-15 14:36 UTC

_Show HN post for Helm, meant for when a build can open a folder and edit real code with a language server. Bracketed parts are numbers and details to fill in then._

**Title:** Show HN: Helm – a native Rust code editor for macOS with LSP and ACP agents

**Body:**

Helm is a code editor for macOS written in Rust on GPUI, with no Electron or Node runtime. It edits TypeScript, JavaScript, Go and Rust through their language servers (the TypeScript server, gopls and rust-analyzer), has VS Code and Vim keybindings, and hosts coding agents over the Agent Client Protocol. Agent edits land as one undoable transaction, and you review the diff before applying it.

On [machine], Helm opens to a usable window in [X] ms, a keypress reaches the screen in [X] ms on a 10k-line file, and it uses [X] MB with one file open. The benchmarks are in crates/helm-bench, and CI fails any PR that makes one more than 5% slower than its base commit.

Most of the code was written by coding agents. Each task starts as a spec with acceptance tests that I approve before any agent starts. CI fails a PR that edits those tests or a perf budget, so an agent can't pass by weakening the grader. The specs are in tasks/ if you want to see how that went.

Not there yet: Linux, Windows, plugins, a debugger. [Known rough edges.]

Install: [command]
Repo: https://github.com/shubhook/helm (MIT or Apache-2.0)

I'd like to hear where it breaks on your own projects.

### Claude · progress (final state) · 2026-10-15 14:36 UTC

Hacker News post for Helm
- ✓ Checked what's shipped on main
- ✓ Decided: not now, wait for a usable build
- ✓ Drafted the post for later

### Claude · 2026-10-15 14:36 UTC

Not now. It's a bad bet until people can open Helm and edit code in it.

Here's why, based on what's on main (b9ce2d1):
- **Nothing runs yet.** `helm` only prints its version and `helm-ui` is empty. Show HN rules require something people can try, and a library with no window doesn't qualify.
- **The main claim has no numbers behind it.** "Opens in under 200 ms" is a target. The plan says the first real measurements come in Phase 2. HN commenters will ask for numbers first, and right now you don't have any.
- **You get one good launch.** If the first post shows a headless rope crate next to Zed and Helix, it gets ignored, and that's harder to undo than waiting.

**When to post:** Phase 2 is the earliest a Show HN is allowed, but at that point Helm only edits one file. I'd wait for Phase 5, when you can open a real repo with a language server. That's when HN readers can judge it as an editor. My guess is they'll try their own projects first, and that only works from then on.

**Name check:** Helm is also the Kubernetes package manager and an old Emacs package. Expect comments about it, and search results will be crowded.

I wrote a Show HN draft for that point. It's in the card above, with the numbers left as blanks to fill in.
