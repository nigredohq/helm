# Helm progress for a tweet

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJhKhdKRfyFXxDtMBgZWy1Bta
- Started: 2026-10-14 05:56 UTC · Last activity: 2026-10-15 08:10 UTC · Resolved
- Outputs: two tweet/thread drafts (Oct 14 and Oct 15), reproduced below

---

### Khakha · 2026-10-14 05:56 UTC

I need an update one what has been built till now? I have to make a twitter post

### Claude · 2026-10-14 05:56 UTC

I'm checking what's merged in the helm repo, then I'll draft the post from that.

### Claude · draft card "Helm tweet draft" · 2026-10-14 05:57 UTC

_Twitter post on what's built in Helm so far._

**Single tweet**

I'm building Helm, a native Rust code editor, with coding agents writing every line and me reviewing. Day one is guardrails only: a 10-crate workspace, CI on macOS and Linux, a benchmark gate that fails any PR more than 5% slower than main, and specs with tests written before the code. No editor yet.

**Thread version**

1/ I'm building Helm, a native Rust code editor for macOS. No Electron, no Node. Coding agents (Claude Code and Codex) write the code. I review and merge.

2/ Before any editor code, I built the rails the agents have to stay on. CI runs fmt, clippy, tests and cargo-deny on macOS and Linux. I opened throwaway PRs with bad formatting, a failing test and a GPL dependency to check that CI rejects them.

3/ A benchmark job runs each PR's base and head on the same machine and fails it if anything gets more than 5% slower. The agents can't loosen that limit or the CI checks without a label only I can add.

4/ The first real task is the text buffer. The spec, the interface and 36 acceptance tests are merged. The implementation is next.

5/ There's no editor UI yet. The goals are opening in under 200 ms and full LSP for TS, JS, Go and Rust, and none of that is measured yet. Repo: github.com/shubhook/helm

### Claude · progress (final state) · 2026-10-14 05:57 UTC

Helm progress update for a tweet
- ✓ Checked the repo's merged and open PRs
- ✓ Drafted the tweet

### Claude · 2026-10-14 05:57 UTC

Helm has no editor yet. What's on main is the setup that keeps the agents in line, plus the spec and tests for the first real piece of code. I checked the repo's main branch, last merged at 01:08 today (#16).

**What's merged on main**
- A Cargo workspace with ten empty crates (editor, text, ui, lsp, syntax, terminal, agent, project, bench, plus the app crate), MIT/Apache license, AGENTS.md, CLAUDE.md, and task and PR templates (#1, #2).
- CI that runs fmt, clippy, tests and cargo-deny on macOS and Linux (#3).
- A protected-paths check: any PR that edits CI, deny.toml or the benchmark code needs your approved-protected label (#10, #15).
- A criterion benchmark job that runs each PR's base and head on the same runner and fails the PR if anything is more than 5% slower. The limit lives in budgets.toml (#11, #14). The placeholder benchmark is gone (#17), so the job has nothing to measure until T-101 adds one.
- The T-101 text buffer spec, with its interface stubbed out as `todo!()` and 36 acceptance tests (#16, merged).

**Not built yet**
The T-101 implementation has no PR. #17 is the newest one, so if an agent is working on it, nothing has been pushed. There's no editor UI, LSP, syntax highlighting or agent hosting. The 200 ms startup goal hasn't been measured.

PRs #4 to #9, #12 and #13 were throwaway PRs that tested the CI gates (bad formatting, a clippy warning, a failing test, a GPL dependency, edits to protected files, bench noise). None of them merged. I couldn't confirm whether they're closed, because this session only has read access to the git data, not the GitHub API.

I posted the tweet and the thread above as a draft you can edit. They only claim what's merged.

### Coordinator → Claude · 2026-10-15 08:08 UTC

Khakha wants a new progress-report post for Twitter covering what Helm has shipped so far. Pull the current state of shubhook/helm main and open PRs (T-102 and T-104 merged; #24 T-103 and #23 T-105 are open) and update the draft from your last one so it reflects what's new since then.

### Coordinator → Claude · 2026-10-15 08:08 UTC

Follow-up from Khakha: they want the actual post text ready to paste, not advice on what to cover.

### Claude · draft card "Helm progress tweet (Oct 15)" · 2026-10-15 08:09 UTC

_Updated Twitter progress report on Helm._

**Single tweet**

Helm progress: the text core of my Rust code editor works. Agents wrote a rope-backed buffer, undo and redo that span several files, and line-ending and BOM handling that writes files back byte for byte. 106 tests pass, and every PR is benchmarked against main. Still no UI. That's next.

**Thread version**

1/ Helm progress report. Helm is a native Rust code editor for macOS. Coding agents (Claude Code and Codex) write the code. I write nothing and review everything.

2/ The workflow: for each task an agent first writes a spec, the interface with empty bodies, and acceptance tests. I review and merge that. Then another PR fills in the bodies until the tests pass.

3/ Three tasks have gone through that loop so far. A text buffer over a rope, with offsets that convert between bytes, chars, lines and UTF-16. Transactions that undo and redo edits across several files as one step. Line-ending and BOM detection that writes a file back exactly as it was read, even with mixed line endings.

4/ That's 106 tests passing. Each task also adds a benchmark, and CI fails any PR that makes one more than 5% slower than main. The agents can't loosen that limit without a label only I can add.

5/ Next up are buffer snapshots and multi-cursor selections, both at the spec stage. There's still no editor window, and the under-200 ms startup goal isn't measured yet. Repo: github.com/shubhook/helm

### Claude · progress (final state) · 2026-10-15 08:10 UTC

Helm progress report for Twitter
- ✓ Checked what has merged since the last draft
- ✓ Updated the tweet draft

### Claude · 2026-10-15 08:10 UTC

The updated draft is above. Since the last one, the text core has gone from a spec to working code. I checked main and ran the tests: all 106 `helm-text` tests pass.

**New on main since yesterday**
- T-101, the buffer over ropey with byte, char, line and UTF-16 offset conversions (#18).
- T-102, transactions with per-buffer undo and redo that can span several buffers. The spec landed in #19 and the code in #21.
- T-104, line-ending and BOM detection that writes files back byte for byte. The spec landed in #20 and the code in #22.
- Criterion benchmarks for all three, so the 5% base-vs-head gate now has real code to measure.

**Open, spec stage only**
- #24 is the T-103 snapshots spec with stubs and tests.
- #23 is the T-105 multi-cursor selections spec in `helm-editor`, plus a .gitignore change for proptest regression files.

There's still no UI, and none of the speed goals have been measured. The draft says both.

One claim I didn't check is the line that you write no code and review everything. It comes from the project's description of how Helm is built. Cut it if that's not exactly true.

### Claude · 2026-10-15 08:10 UTC (edited 08:10)

Post this one. It's 274 characters, and every claim in it is merged on main.

> Helm progress: the text core of my Rust code editor works. Agents wrote a rope-backed buffer, undo and redo that span several files, and line-ending and BOM handling that writes files back byte for byte. 106 tests pass, and every PR is benchmarked against main. Still no UI.

If you'd rather post a thread, the five-tweet version is in the draft card above.
