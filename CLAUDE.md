@AGENTS.md

# How Claude Code works on Helm

AGENTS.md, imported above, holds the rules for every agent. This file adds how Khakha and Claude Code split the work from 7 December 2026. Where the two disagree, AGENTS.md wins until Khakha changes it.

## Project history

Read [docs/history/INDEX.md](docs/history/INDEX.md) before any task that depends on an earlier decision. It is the export of the claude.ai project: thread summaries, decisions, open questions and the state of the repo up to 29 November 2026, with every transcript, prompt and diagram behind them. For anything later, read `git log`, the open PRs and the decision records in [docs/adr/](docs/adr/README.md). [ARCHITECTURE.md](ARCHITECTURE.md) shows how the crates fit together, and [ROADMAP.md](ROADMAP.md) what comes next. Where the history and the repo disagree, the repo is newer.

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
cargo test -p helm-bench -p helm-project --benches --locked
```

A task is done only when all of them pass. If one fails, say which, show its output, and don't call the task done.

The last command runs each benchmark once without timing it, which shows only that the benchmarks build and run. Label every number from a timed local run as local. CI's `bench` job is the speed gate, and AGENTS.md says how to report its numbers.

## Decision records

Record each design call Khakha makes as a new ADR in [docs/adr/](docs/adr/README.md), in the PR that carries the work it affects. Use the template in `docs/adr/README.md` and take the next free number. There is no index to update. Quote Khakha's words where they exist.

Never rewrite a merged ADR except its Status line. A decision that reverses one gets a new ADR, and the old one's status becomes "Superseded by NNNN".

A decision that grants a change to a protected file is still quoted in the PR description, as AGENTS.md requires. The ADR adds to that and doesn't replace it. Adding an ADR needs no label, but changing a merged ADR's Status line does, as does any other file under `docs/`.
