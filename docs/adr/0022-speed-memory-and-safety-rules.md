# 0022. Speed, memory and safety rules for agents

- Status: Accepted
- Date: 2026-12-14
- Decided by: Khakha

## Context

Khakha reviewed RSCode (https://github.com/rokartur/rscode), a Rust/GPUI port of VS Code, on 14 December 2026. Its `AGENTS.md` holds five rules about speed, memory, `unsafe` and docs, and its `port/results/benchmark.md` measures editors from outside with more metrics than Helm's `bench/compare/` had: ready time, CPU until ready, peak memory, idle CPU and quit time, opening a real folder. Helm's AGENTS.md had one related rule: every `unsafe` block gets a `// SAFETY:` comment.

## Decision

Khakha approved adopting these ideas in Helm's own words with "Run a Thread for these new updates". AGENTS.md gains a "Speed, memory and safety" section:

- Speed and memory are the product. A change that makes a measured number worse names the number and why in its PR.
- On the UI thread, a hot path (per keystroke, per frame) does no disk or network I/O and no work that grows with the whole document. A hot-path change reports its benchmark numbers from before and after.
- Before writing a piece that is new to Helm from scratch, read how 2 or 3 open-source projects do it, and log the choice and the projects in [docs/decisions.md](../decisions.md). The rules against copying GPL or MPL editor code and against reading another editor's Vim emulation still hold.
- `unsafe` appears only in the crates [docs/unsafe.md](../unsafe.md) names, each block under a `// SAFETY:` comment that names the fact it relies on, and every file with `unsafe` is a row in that inventory. The list of crates starts empty, and only Khakha adds to it. Clippy with `-D warnings` stays the gate.
- Docs cite code by path and symbol name, never by line number.

`bench/compare/` gains the metrics above, a large-folder scenario (`golang/go` at `go1.24.0`), alternating rounds and automatic high-variance flags, described in `bench/compare/METHOD.md`.

## Consequences

- PRs that touch hot paths carry before and after numbers, which adds a benchmark run to those PRs.
- `docs/decisions.md` and `docs/unsafe.md` sit under the protected `docs/**` path, so a PR that adds a row needs the `approved-protected` label. AGENTS.md's rule against editing `docs/` now names these two files as the exception that agents may propose.
- Which crates may use `unsafe` is still open. `helm-terminal` (PTY) and `helm-ui` (platform calls) are the likely first ones. Each needs Khakha's decision.
- Not done in this change, and left as follow-ups: a script that fails CI when a doc cites a line number, and a script that checks docs/unsafe.md against the files that contain `unsafe`.

## Sources

- PR #71 and the thread that asked for it, 14 December 2026.
- RSCode's `AGENTS.md`, `port/tools/bench` and `port/results/benchmark.md` (Apache-2.0).
