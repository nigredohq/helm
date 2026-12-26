# AGENTS.md

Read this before every task. It applies to every agent: Grok, Claude Code, Codex or any other.

## What Helm is

Helm is a native Rust code editor for macOS that opens in under 200 ms, edits TypeScript, JavaScript, Go and Rust with full language-server support, and hosts coding agents over ACP. What v1 must do is in [docs/prd.md](docs/prd.md), and how it gets built is in [docs/plan.md](docs/plan.md).

## Crate map

| Crate | Owns |
| --- | --- |
| `helm` | The binary: startup, the settings file, wiring the crates together |
| `helm-ui` | GPUI views: editor, tabs and splits, file tree, finder, terminal and agent panels |
| `helm-editor` | Cursors, multi-cursor, selections, commands, keymap (VS Code and Vim modes) |
| `helm-syntax` | tree-sitter: highlight, fold, indent, outline |
| `helm-lsp` | LSP client: lazy start, one server per root, idle shutdown |
| `helm-project` | Files, watching, search, git, large files |
| `helm-terminal` | PTY and emulator, capped scrollback |
| `helm-agent` | ACP client, edit transactions |
| `helm-text` | Rope behind a Helm trait (ropey), transactions, undo, snapshots, UTF-16 offsets |
| `helm-bench` | Perf benchmarks. Not shipped. |

Each layer depends only on the layers below it. [ARCHITECTURE.md](ARCHITECTURE.md) draws the layers and has the full picture: what each crate owns, how a keypress becomes text, and how work stays off the UI thread.

Only `helm-ui` may use GPUI or know that a window exists. Nothing below `helm-ui` depends on it, and no GPUI type appears in another crate's public interface.

## How a task works

1. Start from the task file in `tasks/` (format in [tasks/TEMPLATE.md](tasks/TEMPLATE.md)). It is the whole brief.
2. Touch only the crates the task file names.
3. Don't change the task's acceptance tests or any perf budget threshold. If one looks wrong, say so in the PR description.
4. Open a draft PR using [the PR template](.github/pull_request_template.md). Mark it ready only when CI is green. A task that changes no crate below `helm-ui` is one PR whose first commit is the spec ([ADR 0025](docs/adr/0025-smaller-council-and-one-pr-for-ui-tasks.md)).

## Rules

- Never change a decision in the Decisions table of `docs/plan.md`, or anything under `docs/`. Propose the change in the PR description instead. The one exception is a row that the rules under "Speed, memory and safety" tell you to add to `docs/decisions.md` or `docs/unsafe.md`. That row still needs the `approved-protected` label.
- Never copy code from Zed's editor crates (GPL) or from Helix (MPL-2.0). The `gpui` crate itself is Apache-2.0 and is fine to depend on.
- Name every outside source you followed (docs, articles, other repos) in the PR description.
- Add no new dependency without saying why in the PR description.
- `unsafe` follows the rule under "Speed, memory and safety".
- Never add or remove the `approved-protected` label. Only Khakha does. CI fails a PR that changes a protected path (listed in `.github/protected-paths.txt`) unless the PR has that label.
- The UI thread never blocks (NF-9). Parsing, LSP traffic, search, git, file IO and agent traffic run on workers against snapshots.
- An edit to a protected file that the task file doesn't allow needs Khakha's written grant. Quote the grant word for word in the PR description, and make only the change it names. The `approved-protected` label grants nothing by itself. If a grant would need an assertion to change that it doesn't name, stop and ask.
- Don't read another editor's Vim emulation. Vim behaviour comes from the task file, Vim's `:help` and running Vim itself. Name what you used in the PR description.
- Report every benchmark number with where it came from. A CI number comes from the bench job's artifact or summary, with the run. A number from your machine is labelled local, and it never stands in for a CI number. Say whether each number is a criterion mean or `bench-compare`'s fastest of three medians.

## Speed, memory and safety

Speed and memory are the product. These rules apply to every change.

- A change that makes a measured number worse names that number in its PR description, with its value before and after and the reason the change is worth it. "Measured" means a criterion benchmark in `helm-bench`, a `bench-compare` result in CI, or a metric in `bench/compare/` ([bench/compare/METHOD.md](bench/compare/METHOD.md)).
- When `bench` fails on code the PR didn't change, follow [bench/layout/README.md](bench/layout/README.md) before rerunning it or changing anything. A new dependency in a crate that `helm-bench` builds can fail `bench` by moving code, so put it in a crate `helm-bench` doesn't build when you can.
- A hot path is code that runs on every keystroke or every frame: the path in [ARCHITECTURE.md](ARCHITECTURE.md)'s "How a keypress becomes text", `helm-editor` commands, and `helm-ui`'s render code. On the UI thread a hot path does no disk or network I/O and no work that grows with the size of the whole document. It works on what changed or what is visible, and hands anything bigger to a worker (NF-9). A PR that changes a hot path reports the numbers of the benchmarks that cover it, from before and after the change, labelled as the benchmark rule above says.
- Before writing a piece that is new to Helm from scratch (a data structure, an algorithm, a subsystem), read how 2 or 3 open-source projects do it, for example Zed, Helix, Lapce or xi-editor. Read for the design and write Helm's code yourself: the rule against copying from Zed's editor crates and Helix still holds, and so does the rule against reading another editor's Vim emulation. In the same PR, add a row to [docs/decisions.md](docs/decisions.md) with the piece, the projects you read and what you chose, and name the projects in the PR description.
- `unsafe` appears only in the crates that [docs/unsafe.md](docs/unsafe.md) names. Only Khakha adds a crate to that list, and today it is empty. Each `unsafe` block sits under a `// SAFETY:` comment that names the fact it relies on, such as "`fd` is open and this struct owns it". Every file that contains `unsafe` is a row in the inventory in docs/unsafe.md, added in the PR that brings the file its first `unsafe`. `cargo clippy --workspace --all-targets --locked -- -D warnings` stays the gate.
- Docs cite code by path and symbol name, for example `crates/helm-text/src/lib.rs`, `TextBuffer`. Never cite a line number: the next edit moves it.

## Commands

Run all of these before marking a PR ready. CI runs the rest, as `.github/workflows/ci.yml` lists them.

```sh
cargo build --workspace                                         # local only; CI has no separate build step
cargo test --workspace --locked
cargo fmt --all --check                                         # cargo fmt has no --workspace flag; --all is its equivalent
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo deny --all-features --locked check                        # licenses, advisories, bans and sources, from deny.toml
cargo test -p helm-bench -p helm-project --benches --locked     # runs each benchmark once, untimed; CI does the timing
```

CI runs the benchmarks on the PR's base commit and on its head, alternating for three rounds on one runner, and `bench-compare` checks the fastest of each side's three medians against `budgets.toml`. The local command only shows that the benchmarks build and run. It reuses the test build, where `cargo bench` builds GPUI again in release mode. Use `cargo bench` only to measure something, and name the benchmark: `cargo bench -p helm-bench --locked --bench vim`.

### Sharing the machine

Khakha's Mac has 8 GB of memory, and several agents work on it at once.

- Run one cargo build, test, clippy or bench command at a time, across all the agents you start. Cargo already uses every core.
- While you work, test only what you changed: `cargo test -p helm-editor --locked --test vim_objects`. Run the whole workspace once, before you report.
- A reviewer reads the results you give it for the commit under review, and runs only the tests that check its own findings. It builds in one target folder, not a new one per round.
- Before timing anything, check `uptime` and `sysctl vm.swapusage`. If the load is above 4 or swap is growing, say so next to the number.
- In a new worktree, copy a built `target` folder before the first build: `cp -cR <other worktree>/target target && cargo clean --workspace`. The copy takes no disk space until files change. The `cargo clean` is required: it removes Helm's own crates, which could otherwise be stale.
- When a PR merges, run `cargo clean` in its worktree. A worktree's `target` folder is 1 to 15 GB.

## Commits

Break this work down into incremental commits on top of each other. We don't want anything too small, but we don't want one mega commit either. We want to prioritize each commit shipping incremental work that is reviewable.

## PR descriptions

- Fill in [the PR template](.github/pull_request_template.md): Summary, What, Why, How, Progress, Helm details.
- Bullets only, no paragraphs. Keep the whole description under about 30 lines.
- Don't over-explain. Add detail only when a reviewer asks for it.
- What the rules above require in a PR description (grants quoted word for word, outside sources, new dependencies, a number that got worse) goes in as a bullet under What or How.
- Copy the benchmark table from the `bench` job's summary into Helm details, keeping only the rows this PR touches.

## Commit messages

One short subject line in the style of the existing history (`build: add cargo workspace with ten empty crates`). An optional body says what changed and why. The last line names the task and PRD IDs:

```
build: add cargo workspace with ten empty crates

Refs: T-001, NF-11, NF-12
```

Use `Refs: T-004` alone when the task has no PRD IDs.
