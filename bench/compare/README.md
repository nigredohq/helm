# Helm against VS Code and Zed

This directory measures Helm, VS Code and Zed (and RSCode, if it is installed) on one Mac, the same way for all three, and writes the numbers to a JSON file in [results/](results/). The top-level README's comparison table comes from that file.

For Helm, the script measures only the launch with no file. Helm can't open a folder yet, and its macOS window title doesn't name the open file. [METHOD.md](METHOD.md)'s caveats say more.

## Running it

```sh
bench/compare/run.sh                   # every editor: 5 runs of the 90 s scenarios, 7 of the file ones
bench/compare/run.sh --long-runs 7     # more runs of the 90 s scenarios
bench/compare/run.sh --runs 9          # more runs of the file scenarios
bench/compare/run.sh --editors zed     # one editor
bench/compare/run.sh --update-readme   # also rewrite the README table from the new results file
```

`run.sh` compiles the window helper, builds Helm in release (`cargo build --release --locked -p helm`), writes `fixture_10k_lines.rs` and `fixture_10mb.rs` to `.work/fixtures/`, clones `golang/go` at `go1.24.0` to `/tmp/bc-go1.24.0` if it isn't there, runs every editor, and writes `results/<date>.json`. It prints the Markdown tables at the end. A full run of VS Code and Zed takes about 50 minutes.

To redraw the table from an existing results file:

```sh
python3 bench/compare/compare.py render bench/compare/results/2026-12-14.json
python3 bench/compare/compare.py render bench/compare/results/2026-12-14.json --update-readme
```

`--update-readme` replaces the text between `<!-- bench-compare:start -->` and `<!-- bench-compare:end -->` in the top-level README. It refuses while Helm's column has no measured number.

## What you need

- macOS, with Xcode's command line tools for `swiftc`, and `python3`.
- VS Code in `/Applications/Visual Studio Code.app` and Zed in `/Applications/Zed.app`. The script installs nothing. A missing editor shows as "unavailable" in its column. RSCode in `/Applications/RSCode.app` is optional: without it, the results file lists it under `skipped` and the tables have no column for it.
- `git` and network access the first time, to clone the folder.
- VS Code, Zed and RSCode quit before you start. `run.sh` refuses to run while either is open.
- Screen Recording permission for the terminal that runs the script. macOS hides other apps' window titles without it, and the "open a file" metrics read the title. Turn it on in System Settings > Privacy & Security > Screen & System Audio Recording, then quit and reopen the terminal. `compare.py` checks first and stops with this message if the permission is off.
- A Mac you leave alone while it runs. Every launch opens a window, and other work on the machine moves the numbers.

## What it measures

[METHOD.md](METHOD.md) defines every metric, how it is read, the settings each editor runs with, how high-variance metrics are flagged, and the caveats. In short:

- Launch with no file and open a large folder (`golang/go` at `go1.24.0`, 14,132 files), each watched for 90 s: launch to first window, ready (CPU settled), CPU time until ready, peak memory as footprint and as RSS, memory at 90 s, idle CPU from 60 to 90 s, and quit time.
- Open a 10k-line file and a 10 MiB file: launch to a window title that names the file, and memory 5 s later.

Every memory and CPU number covers the editor's whole process tree.

## Files

| File | What it is |
| --- | --- |
| `run.sh` | The one command. Checks the editors are closed, builds, runs, and optionally updates the README. |
| `compare.py` | Writes the files, launches each editor, reads memory, writes the JSON, draws the table. |
| `winwatch.swift` | Starts a program, times its first window and the first window title that contains a given string, samples the process tree's memory and CPU every 100 ms, and sends the quit event. |
| `METHOD.md` | What each metric means and how it is measured. |
| `results/` | One JSON file per run of the script, with the machine, versions and every run's numbers. |
