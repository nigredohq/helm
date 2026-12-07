@AGENTS.md

# How Claude Code works on Helm

AGENTS.md, imported above, holds the rules for every agent. This file adds how Khakha and Claude Code split the work from 7 December 2026. Where the two disagree, AGENTS.md wins until Khakha changes it.

## Project history

Read [docs/history/INDEX.md](docs/history/INDEX.md) before any task that depends on an earlier decision. It is the export of the claude.ai project: thread summaries, decisions, open questions and the state of the repo up to 29 November 2026, with every transcript, prompt and diagram behind them. For anything later, read `git log`, the open PRs and [docs/decisions.md](docs/decisions.md). Where the history and the repo disagree, the repo is newer.

Never edit anything under `docs/history/`. It is a record.

## Who does what

Khakha writes the task specs (`tasks/NNN-*.md`, from [tasks/TEMPLATE.md](tasks/TEMPLATE.md)) and makes the design calls. Claude Code implements.

1. Implement only a task that has a spec in `tasks/` that Khakha wrote or approved. If asked for work with no spec, say so and offer a draft spec for Khakha to edit. Write no code for it.
2. Before writing code, post a plan and wait for Khakha's go-ahead. The plan names the crates and files to touch, any change to a public interface, the tests that should go from failing to passing, and the risks or points the spec leaves open.
3. When a spec is unclear, contradicts itself or doesn't settle a case, stop and ask. Give the options and a recommendation. Never pick one silently.
4. Make a design call only where the spec leaves it to the implementer. Anything else goes to Khakha.
5. The rest of the loop in AGENTS.md and `docs/plan.md` still applies: touch only the crates the task names, keep acceptance tests and budgets as they are, quote grants word for word, and open a draft PR.

## Before saying done

Run every command in AGENTS.md's "Commands" section and report each with its exit code and, for tests, the pass and fail counts:

```sh
cargo build --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny --all-features --locked check
cargo bench -p helm-bench --locked
```

A task is done only when all of them pass. If one fails, say which, show its output, and don't call the task done.

A local `cargo bench` run shows only that the benchmarks build and run. Label every number from it as local. CI's `bench` job is the speed gate, and AGENTS.md says how to report its numbers.

## Decisions log

Record each design call Khakha makes in [docs/decisions.md](docs/decisions.md), in the PR that carries the work it affects. Create the file if it doesn't exist yet. Add entries at the end and never rewrite an old one. A decision that reverses an earlier one gets its own entry naming the old one.

```markdown
## D-NNN: <short title>

- Date: 2026-12-07
- Where: PR #NN, or the thread it came from
- Decision: Khakha's words, quoted exactly, then one plain sentence saying what changes
- Options considered: each option, and the one recommended if there was one
- Affects: task IDs, PRD IDs, files
```

A decision that grants a change to a protected file is still quoted in the PR description, as AGENTS.md requires. The log adds to that and doesn't replace it. `docs/**` is a protected path, so a PR that touches `docs/decisions.md` needs the `approved-protected` label.
