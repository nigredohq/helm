# Helm against VS Code and Zed

This directory measures Helm, VS Code and Zed on one Mac, the same way for all three, and writes the numbers to a JSON file in [results/](results/). The top-level README's comparison table comes from that file.

Helm has no window yet. Until T-201 to T-203 land, Helm's column reads "not built yet", and the README keeps a note in place of the table.

## Running it

```sh
bench/compare/run.sh                   # all three editors, 7 runs each
bench/compare/run.sh --runs 9          # more runs
bench/compare/run.sh --editors zed     # one editor
bench/compare/run.sh --update-readme   # also rewrite the README table from the new results file
```

`run.sh` compiles the window helper, builds Helm in release (`cargo build --release --locked -p helm`), writes `fixture_10k_lines.rs` and `fixture_10mb.rs` to `.work/fixtures/`, runs every editor, and writes `results/<date>.json`. It prints the Markdown table at the end. One run of all three editors takes about 10 minutes.

To redraw the table from an existing results file:

```sh
python3 bench/compare/compare.py render bench/compare/results/2026-12-14.json
python3 bench/compare/compare.py render bench/compare/results/2026-12-14.json --update-readme
```

`--update-readme` replaces the text between `<!-- bench-compare:start -->` and `<!-- bench-compare:end -->` in the top-level README. It refuses while Helm's column has no measured number.

## What you need

- macOS, with Xcode's command line tools for `swiftc`, and `python3`.
- VS Code in `/Applications/Visual Studio Code.app` and Zed in `/Applications/Zed.app`. The script installs nothing. A missing editor shows as "unavailable" in its column.
- VS Code and Zed quit before you start. `run.sh` refuses to run while either is open.
- Screen Recording permission for the terminal that runs the script. macOS hides other apps' window titles without it, and the "open a file" metrics read the title. Turn it on in System Settings > Privacy & Security > Screen & System Audio Recording, then quit and reopen the terminal. `compare.py` checks first and stops with this message if the permission is off.
- A Mac you leave alone while it runs. Every launch opens a window, and other work on the machine moves the numbers.

## What it measures

Every launch starts the editor's own binary directly, not through `open` or a CLI wrapper, so the clock starts when the process does.

| Metric | How |
| --- | --- |
| Launch to first window | `winwatch` starts the process, then reads the window list every 1 ms. The time is when the first on-screen, normal-level window of at least 100 x 100 points owned by the editor's process appears. That is when the window exists, which can be before its contents are drawn. |
| Memory after launch, no file | 5 s after the first window, `footprint` reads `phys_footprint` for every process in the editor's process tree, and the script adds them up. VS Code runs a main process and several helpers (GPU, renderer, extension host and others), and all of them count. |
| Launch and open a file | The editor starts with the file as its argument. The time is when a window title first contains the file's name. An editor that names the file in its first window's title scores the same as its launch time, even if it draws the text later. Zed does this. |
| Memory with the file open | `phys_footprint` summed over the process tree, 5 s after the title names the file. |

The two files:

- `fixture_10k_lines.rs`: 10,000 lines ending in LF, about 51 bytes each, of Rust-like ASCII, with a `中文` comment line and a 😀 line every 100 lines. That is the shape T-202's fixture spec gives. Once T-202 lands, this harness should switch to that function's output.
- `fixture_10mb.rs`: 10 MiB of the same lines, 211,115 of them.

### Making the launches the same

- **Fresh config, used once.** Each editor gets a new, empty config directory, launched once with no file and quit. That leaves default settings that aren't on their first run. Every measured launch starts from a new copy of that directory, so no launch sees files or windows from an earlier one.
- **VS Code** runs with `--disable-extensions`, a fresh `--user-data-dir` and `--extensions-dir`, `--skip-welcome`, `--skip-release-notes`, `--disable-workspace-trust` and `--new-window`.
- **Zed** runs with a fresh `--user-data-dir`. In Zed this also moves the config directory, so your own settings, themes and extensions don't load.
- **Helm** runs as `target/release/helm`, with the file as its one argument. If the process exits without opening a window, the column reads "not built yet".
- **Warm launches.** One discarded launch of each kind runs before the measured ones, so files are in the disk cache. A true cold start needs a reboot before every launch, and this script doesn't do that.
- **Seven runs** by default. The table shows the median, with the fastest and slowest run in brackets. The JSON keeps every run.

## Not measured

- **Typing latency.** It needs keypresses injected the same way into all three editors and a screen capture to see the pixel change. Helm has no window to type into yet. T-213 measures Helm's keypress to pixel in CI.
- **Cold start after a reboot.** See "Warm launches" above.
- **Helm's CI numbers.** T-203 adds a macOS CI job that times Helm's first frame with `hyperfine` and reads `footprint` with one file open. Those numbers compare a PR with its base. This directory compares editors on one machine, and CI can't run VS Code or Zed.

## Files

| File | What it is |
| --- | --- |
| `run.sh` | The one command. Checks the editors are closed, builds, runs, and optionally updates the README. |
| `compare.py` | Writes the files, launches each editor, reads memory, writes the JSON, draws the table. |
| `winwatch.swift` | Starts a program and times its first window and the first window title that contains a given string. |
| `results/` | One JSON file per run of the script, with the machine, versions and every run's numbers. |
