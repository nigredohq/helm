# Helm

[![CI](https://github.com/nigredohq/helm/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/nigredohq/helm/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Helm is a native Rust code editor for macOS. The v1 targets are a cold start under 200 ms, full language-server support for TypeScript, JavaScript, Go and Rust, and coding agents hosted over the [Agent Client Protocol](https://agentclientprotocol.com). It has no Electron and no Node runtime.

Coding agents write Helm's code. The maintainer, Khakha, writes each task's spec, makes the design calls and reviews every PR. Every check a machine can run lives in the repo and CI, so an agent can't pass by weakening its grader. [How Helm gets built](#how-helm-gets-built) explains the loop.

## Status

Phase 1 of 8, the headless text core, is done. Khakha ruled on 8 December 2026 that its gate passed. Phase 2 adds the window and has started. There is no app to run yet. `cargo run -p helm` prints the version and exits. What exists is the editing engine that the window will drive, tested without a GPU:

- `helm-text`: a rope buffer behind Helm's own trait, with byte, char, line and UTF-16 offsets, transactions across several buffers, undo and redo, snapshots for worker threads, and line-ending and BOM preservation.
- `helm-editor`: selections and multiple cursors, a command registry, a keymap engine with modes, VS Code bindings with VS Code's undo grouping, and Vim's normal, insert and visual modes with motions, operators, counts, text objects, registers, `.` repeat and `:w` `:q` `:e`.

The two crates have 12,800 lines of source and 19,800 lines of tests. The tests include property tests, such as N cursors typing giving the same text as N single edits, and an oracle that checks random Vim motions against a plain-string model of Vim's rules. Agents measured those rules by running Vim 9.1, and the `vim` module docs list each place Helm still differs. CI runs the tests on macOS and Linux.

| Phase | Scope | State |
| --- | --- | --- |
| 0. Foundations | Workspace, CI, license checks, agent instructions, benchmark harness | Done |
| 1. Headless core | Rope, transactions, undo, multi-cursor, commands, VS Code and Vim keymaps | Done, gate passed 8 December 2026 |
| 2. Window and rendering | GPUI window, text shaping, scrolling, input and IME, open, edit and save one file | Started |
| 3. Syntax | tree-sitter highlight, indent, fold and outline | |
| 4. Project | File tree, fuzzy finder, project search, tabs, splits, large files | |
| 5. Language servers | TS, gopls, rust-analyzer | |
| 6. Terminal and git | Integrated terminal, git gutter, status and diff | |
| 7. Agents | ACP client, agent panel, multi-file diff review, one-undo apply | v1 |

Phase 2 is split into T-201 to T-213 ([tasks/](tasks/)). The spec PRs for the first two have merged. Each added its public interface with `todo!()` bodies and acceptance tests marked `#[ignore]`, and the implementations come next:

- T-201 pins `gpui` 0.2.2 in `helm-ui` and stubs the app that opens an empty window and draws its first frame.
- T-202 stubs loading and saving a file in `helm-project`, keeping its bytes, line endings and BOM exactly, and the 10,000-line test file that later tasks share.

v1 is done when Khakha works in Helm for a week instead of VS Code. [ROADMAP.md](ROADMAP.md) shows what's in progress and what comes next. The requirements are in [docs/prd.md](docs/prd.md), the plan in [docs/plan.md](docs/plan.md), and the research behind both in [docs/research.md](docs/research.md).

## Speed

A fast editor is the point of Helm, so CI gates speed on every PR. The bench job runs each benchmark on the PR's base commit and on its head, alternating for three rounds on one runner. It fails the PR if the head's fastest median is more than 5% slower than the base's ([budgets.toml](crates/helm-bench/budgets.toml)). Shared runners are too noisy for fixed millisecond limits, so no PR is compared with an older run.

Some of main's numbers, as criterion medians per iteration from CI's `bench-record` job at commit [`bc495ec`](https://github.com/nigredohq/helm/actions/runs/46264206860) on `ubuntu-latest`. All of them run on a 10 MiB text of mixed ASCII, accented, CJK and emoji lines:

| Benchmark | What one iteration does | Median |
| --- | --- | --- |
| `text/insert_middle_10mb` | Insert 6 chars in the middle of the rope | 3.6 µs |
| `text/byte_to_line_10mb` | 1,024 byte-to-line lookups | 128 µs |
| `snapshots/snapshot_1024x_10mb` | 1,024 snapshots for worker threads | 16.7 µs |
| `typing/type_100_chars_undo_10mb` | Type 100 chars with VS Code keys, then undo | 115 µs |
| `typing/type_10_chars_undo_1000_cursors_10mb` | Type 10 chars at 1,000 cursors, then undo | 11.2 ms |
| `vim/dd_undo_1000_cursors_10mb` | Vim `dd` at 1,000 cursors, then undo | 2.8 ms |

All 32 benchmarks are in [baselines/main.toml](crates/helm-bench/baselines/main.toml). The end-to-end budgets, such as keypress to pixel under 5 ms and memory under 100 MB, need a window. They get their first measurements in Phase 2: T-203 adds a macOS CI job for startup and memory, and T-213 measures keypress to pixel and frame time.

## Performance vs VS Code and Zed

<!-- bench-compare:start -->
This section will hold a table comparing Helm with VS Code and Zed on one Mac. It covers launch to first window, ready time and CPU until ready, peak and settled memory, idle CPU, quit time, and opening a 10,000-line file, a 10 MiB file and the Go repository (14,132 files). [bench/compare/METHOD.md](bench/compare/METHOD.md) defines each metric and flags the ones that vary between runs. Helm can't open a window yet, so the table arrives once T-201 to T-203 land and Helm's column holds measured numbers. No number here will be estimated.

The harness in [bench/compare/](bench/compare/README.md) already runs, and measures VS Code and Zed today. Its results are in [bench/compare/results/](bench/compare/results/). To run it and write the table here:

```sh
bench/compare/run.sh --update-readme
```
<!-- bench-compare:end -->

## How Helm gets built

Khakha writes each task's spec and makes the design calls. Coding agents implement. Every check a machine can run lives in the repo and CI. One task goes through these steps:

1. Khakha writes the task file in [tasks/](tasks/). Its spec PR adds the public interface with `todo!()` bodies and acceptance tests marked `#[ignore]`, and merges on its own. A task above `helm-editor` puts the spec in the first commit of its one PR.
2. An agent posts a plan and waits for Khakha's go-ahead. Then it implements the task in a clean checkout. Without Khakha's written grant, the only change it may make to the spec's tests is deleting the `#[ignore]` lines. When the spec is unclear, it stops and asks.
3. CI runs fmt, clippy with warnings as errors, the tests on macOS and Linux, `cargo-deny` for licenses and advisories, and the speed gate.
4. A protected-paths check fails any PR that touches a task spec, an existing test, a benchmark or a budget, unless Khakha labels it. The paths are listed in [.github/protected-paths.txt](.github/protected-paths.txt).
5. Agents in other CLIs review the PR: three for `helm-text`, threading, `unsafe` or a lower crate's public interface, one otherwise, for at most two rounds. Then Khakha reviews the diff and merges.

Every agent reads the same [AGENTS.md](AGENTS.md). [CONTRIBUTING.md](CONTRIBUTING.md) draws the loop, and [docs/plan.md](docs/plan.md#how-agents-do-the-work) has the full process. Each design call is recorded in [docs/adr/](docs/adr/README.md).

## Architecture

One Cargo workspace of ten crates. Only `helm-ui` knows a window exists, so everything below it is tested headless. Each layer depends only on the layers below it. [ARCHITECTURE.md](ARCHITECTURE.md) has more diagrams: how a keypress becomes text, the threads and processes, and how CI checks a PR.

```mermaid
flowchart TB
    helm["helm: the binary. Startup, settings file, wiring the crates together"]
    ui["helm-ui: GPUI views. Editor, tabs and splits, file tree, finder, terminal and agent panels"]
    subgraph headless["No window below this line: everything below is tested headless"]
        editor["helm-editor: cursors, multi-cursor, selections, commands, keymap (VS Code and Vim modes)"]
        subgraph services["Services, run on worker threads against buffer snapshots"]
            syntax["helm-syntax: tree-sitter. Highlight, fold, indent, outline"]
            lsp["helm-lsp: LSP client. Lazy start, one server per root, idle shutdown"]
            project["helm-project: files, watching, search, git, large files"]
            terminal["helm-terminal: PTY and emulator, capped scrollback"]
            agent["helm-agent: ACP client, edit transactions"]
        end
        text["helm-text: rope behind a Helm trait (ropey), transactions, undo, snapshots, UTF-16 offsets"]
    end
    helm --> ui
    ui --> editor
    ui --> services
    editor --> text
    services --> text
```

`helm-text` and `helm-editor` have code. `helm-ui` and `helm-project` have Phase 2's stubs and ignored acceptance tests. `helm-bench` holds the benchmarks and the `bench-compare` gate, and isn't shipped. The `helm` binary only prints its version, and `helm-syntax`, `helm-lsp`, `helm-terminal` and `helm-agent` are empty until their phase.

Outside the crates, [tasks/](tasks/) holds the task specs, [docs/](docs/) the PRD, plan, research and decision records, and [bench/compare/](bench/compare/README.md) the comparison with VS Code and Zed.

## Building and testing

You need macOS or Linux and [rustup](https://rustup.rs). Rustup reads [rust-toolchain.toml](rust-toolchain.toml) and installs the pinned toolchain with `rustfmt` and `clippy`.

```sh
cargo build --workspace
cargo test --workspace --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo deny --all-features --locked check
cargo bench -p helm-bench --locked
```

A local `cargo bench` run shows that the benchmarks build and run. Only CI's same-runner comparison gates speed.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md). To report a security problem, see [SECURITY.md](SECURITY.md).

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. `cargo-deny` blocks copyleft dependencies, and agents copy no code from Zed's editor crates (GPL) or Helix (MPL-2.0).
