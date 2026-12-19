# Helm

[![CI](https://github.com/nigredohq/helm/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/nigredohq/helm/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Helm is a native Rust code editor for macOS. The v1 targets are a cold start under 200 ms, full language-server support for TypeScript, JavaScript, Go and Rust, and coding agents hosted over the [Agent Client Protocol](https://agentclientprotocol.com). It has no Electron and no Node runtime.

Coding agents write Helm's code. The maintainer, Khakha, writes each task's spec, makes the design calls and reviews every PR. Every check a machine can run lives in the repo and CI, so an agent can't pass by weakening its grader. [How Helm gets built](#how-helm-gets-built) explains the loop.

## Status

Phase 1, the headless text core, is done, and Phase 2 adds the window. On macOS, `cargo run -p helm` opens an empty window. It can't open a file yet. [ROADMAP.md](ROADMAP.md) is the one place that shows where each phase and task stands. Most of what exists today is the editing engine that the window will drive, tested without a GPU:

- `helm-text`: a rope buffer behind Helm's own trait, with byte, char, line and UTF-16 offsets, transactions across several buffers, undo and redo, snapshots for worker threads, and line-ending and BOM preservation.
- `helm-editor`: selections and multiple cursors, a command registry, a keymap engine with modes, VS Code bindings with VS Code's undo grouping, and Vim's normal, insert and visual modes with motions, operators, counts, text objects, registers, `.` repeat and `:w` `:q` `:e`.

The tests include property tests, such as N cursors typing giving the same text as N single edits, and an oracle that checks random Vim motions against a plain-string model of Vim's rules. Agents measured those rules by running Vim 9.1, and the `vim` module docs list each place Helm still differs. CI runs the tests on macOS and Linux.

v1 is done when Khakha works in Helm for a week instead of VS Code. The requirements are in [docs/prd.md](docs/prd.md), the plan in [docs/plan.md](docs/plan.md), and the research behind both in [docs/research.md](docs/research.md).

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

1. Khakha writes the task file in [tasks/](tasks/). Its spec PR adds the public interface with `todo!()` bodies and acceptance tests marked `#[ignore]`, and merges on its own.
2. An agent posts a plan and waits for Khakha's go-ahead. Then it implements the task in a clean checkout. Without Khakha's written grant, the only change it may make to the spec's tests is deleting the `#[ignore]` lines. When the spec is unclear, it stops and asks.
3. CI runs fmt, clippy with warnings as errors, the tests on macOS and Linux, `cargo-deny` for licenses and advisories, and the speed gate.
4. A protected-paths check fails any PR that touches a task spec, an existing test, a benchmark or a budget, unless Khakha labels it. The paths are listed in [.github/protected-paths.txt](.github/protected-paths.txt).
5. A council of three agents in different CLIs reviews the PR. Each gives a score and a verdict, and the PR goes round until all three are satisfied. Then Khakha reviews the diff and merges.

Every agent reads the same [AGENTS.md](AGENTS.md). [CONTRIBUTING.md](CONTRIBUTING.md) draws the loop, and [docs/plan.md](docs/plan.md#how-agents-do-the-work) has the full process. Each design call is recorded in [docs/adr/](docs/adr/README.md).

## Architecture

One Cargo workspace of ten crates. Only `helm-ui` knows a window exists, so everything below it is tested headless. Each layer depends only on the layers below it. [ARCHITECTURE.md](ARCHITECTURE.md) draws the layers, how a keypress becomes text, the threads and processes, and how CI checks a PR.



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
