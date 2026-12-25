# How bench/compare measures editors

`run.sh` measures Helm, VS Code and Zed on one Mac, the same way for each. RSCode is a fourth column when `/Applications/RSCode.app` is already installed. The script never downloads or installs an editor.

Every number comes from outside the app. Nothing reads an editor's own logs or timers. Every memory and CPU number covers the editor's whole process tree: the launched process, every descendant, and any descendant whose parent has exited.

The method follows RSCode's `port/tools/bench`, `port/tools/bench-memory.swift` and `port/results/benchmark.md` (https://github.com/rokartur/rscode, Apache-2.0) and adapts them to Helm's scenarios.

## Scenarios

Each round runs four scenarios per editor.

| Scenario | What the editor is started with | How long it is watched |
| --- | --- | --- |
| Launch with no file | nothing | 90 s |
| Open a 10k-line file | `fixture_10k_lines.rs` | until ready and its memory is read |
| Open a 10 MiB file | `fixture_10mb.rs` | until ready and its memory is read |
| Open a large folder | a shallow clone of `golang/go` at tag `go1.24.0` | 90 s |

The fixture files are 10,000 LF lines of Rust-like ASCII, about 51 bytes each, with a `中文` comment line and a 😀 line every 100 lines. T-202's fixture spec gives the same shape. The 10 MiB file has 211,115 lines of the same kind. `compare.py` writes both to `.work/fixtures/`.

The folder is `https://github.com/golang/go` at tag `go1.24.0`, commit `3901409b5d0fb7c85a3e6730a59943cc93b2835c`, with 14,132 files outside `.git`. `compare.py` clones it with `git clone --depth 1` to `/tmp/bc-go1.24.0` once and reuses it. Every results file records the repository, tag, commit and file count. The folder is a git repository, so an editor that watches git sees one.

## Metrics

| Metric | Scenarios | Definition |
| --- | --- | --- |
| Launch to first window | no file, folder | From starting the process to its first on-screen, normal-level window of at least 100 x 100 points. `winwatch` checks the window list every 1 ms. The window may exist before its contents are drawn. |
| Launch and open a file | both files | From starting the process to the first window title that contains the file's name. See the Zed caveat below. |
| Ready (CPU settled) | no file, folder | From launch to the start of the first 2 s after the window in which the tree used under 10% of one core in each of four 0.5 s slices. That means under 0.05 CPU seconds per slice. This is RSCode's definition. |
| CPU time until ready | no file, folder | The CPU seconds (user plus system) the tree had used at ready, including helpers that exited before then. |
| Memory 5 s after the window | no file | The tree's footprint 5 s after the first window. |
| Memory with the file open | both files | The tree's footprint 5 s after the title names the file. |
| Peak memory, footprint | no file, folder | The largest footprint of the whole tree in one sample, from launch to 90 s. |
| Peak memory, RSS | no file, folder | The same for resident size. |
| Memory at 90 s, footprint | no file, folder | The tree's footprint in the first sample at or after 90 s. The JSON also keeps RSS at 90 s. |
| Idle CPU, 60 to 90 s | no file, folder | The tree's CPU seconds between 60 s and 90 s after launch, divided by 30 s, as a percentage of one core. |
| Quit | no file, folder | From sending the quit Apple event (what Cmd-Q sends) to the moment no process of the tree is running. A zombie counts as gone. If an app takes no quit event, the script sends SIGTERM, records a note and no quit time. After 30 s it kills the tree and records a note. |

### How memory and CPU are read

`winwatch launch --samples` starts the editor and, on its own thread, samples the tree every 100 ms from the first moment. One sample lists every process on the machine with `sysctl(KERN_PROC_ALL)`, keeps the processes whose parent is in the tree, and reads each one with `proc_pid_rusage(RUSAGE_INFO_V4)`. A sample records:

- footprint: the sum of `ri_phys_footprint` over the live processes. That is the number Activity Monitor shows as Memory and `footprint(1)` prints as `phys_footprint`: the process's own dirty, compressed and GPU memory. Compressed pages count at their uncompressed size.
- RSS: the sum of `ri_resident_size`. RSS counts a shared page (a framework, Electron's mapped files) once in every process that maps it, so a tree's RSS sum overstates what the tree takes. The tables show it because other benchmarks quote it.
- CPU: the sum of `ri_user_time + ri_system_time` over every process the tree has had, converted from Mach time units to seconds. A process that exits keeps the CPU it had at its last sample, so up to 100 ms of a short-lived helper's CPU can be missed.
- the 1-minute load average.

A process is keyed by its pid and start time, so a reused pid isn't taken for the same process. A zombie's memory doesn't count, because its pages are already free.

Peaks are the largest sum in one sample. They are not the sum of each process's own peak, which would add maxima from different moments. A peak shorter than 100 ms between two samples can be missed.

## Setup

- **Warm caches.** Before the measured rounds, each editor gets one discarded warm-up launch of each scenario, so the binaries, fixtures and folder are in the file cache. A true cold start needs a reboot or `sudo purge` before every launch, and this script does neither.
- **Fresh config, used once.** Each editor gets a new config directory with the settings below, launched once with no file and quit. That leaves default settings that are not on their first run. Every measured launch starts from a new copy of that directory, so no launch sees windows or files from an earlier one.
- **Settings.** AI features, update checks and telemetry are off in every editor. VS Code and RSCode get `{"chat.disableAIFeatures": true, "update.mode": "none", "telemetry.telemetryLevel": "off"}`. Without the first, VS Code opens its Copilot sign-in on a fresh profile, which RSCode's benchmark found keeps a core busy. Zed gets `{"disable_ai": true, "auto_update": false, "telemetry": {...off}, "enable_language_server": false, "auto_install_extensions": {"html": false}}`. Language servers are off in Zed because VS Code with `--disable-extensions` has no Rust or Go language server. Without the setting, Zed would start rust-analyzer on the fixtures, and Go tools could download in the background. When Helm has language servers, it should run with them off too, for the same reason.
- **Flags.** VS Code and RSCode run with `--disable-extensions`, a fresh `--user-data-dir` and `--extensions-dir`, `--skip-welcome`, `--skip-release-notes`, `--disable-workspace-trust` and `--new-window`. Zed runs with a fresh `--user-data-dir`, which also moves its config directory, so your own settings, themes and extensions don't load. Helm runs as `target/release/helm` with the file or folder as its one argument.
- **Direct launch.** Every launch starts the editor's own binary, not `open` or a CLI wrapper, so the clock starts when the process does.
- **Short paths.** Every scratch directory is `/tmp/bc-<editor>-<random>`, and the folder is `/tmp/bc-go1.24.0`. VS Code puts a Unix socket in its user data directory, and macOS limits socket paths to 103 characters. The default temp directory is too long.
- **Alternating rounds.** Each round runs every scenario once per editor, and the editor order rotates each round. A slow patch on the machine then spreads over all the editors and doesn't land on one.
- **Run counts.** 5 measured launches of each 90 s scenario and 7 of each file scenario by default (`--long-runs`, `--runs`). A full run of two editors takes about 50 minutes.
- **What each results file records.** The date, the machine (chip, cores, memory, macOS version and build, the 1-minute load and swap in use at the start), Helm's full commit and whether the tree had uncommitted changes, every editor's version, the settings, the folder's repository, tag, commit and file count, every launch's raw numbers including the highest 1-minute load during that launch and the swap and memory pressure at its end, and for each metric the median, smallest, largest and every run.

## High variance

`compare.py` flags a metric as high variance when either holds:

- its spread (largest minus smallest run) is more than 25% of its median, and more than a floor for its unit: 25 ms, 0.10 s, 10 MiB or 1 percentage point of a core. The floor keeps a spread such as 0.3 to 0.9 % idle CPU from being flagged.
- its samples split into two groups: with the runs sorted, one gap between neighbours is at least 60% of the whole spread and more than 15% of the median, with at least two runs on each side.

A flagged metric has `"high_variance": true` and a `"high_variance_reason"` in the JSON, and the top-level `"high_variance"` list names every one. `render` marks the cell with `*` and lists the flagged metrics above the tables, so a published table says which numbers move between runs before anyone reads them. Don't quote a flagged median on its own. Quote the range or rerun with more runs.

## Caveats

- **Zed's file open is its launch time.** Zed names the file in its first window's title, so "launch and open a file" for Zed equals its launch to first window and doesn't show when the text is drawn. VS Code changes the title after it opens the file. Comparing the two rows compares different events. A fair "text on screen" time needs a screen capture, which this script doesn't do.
- **A window is not a drawn frame.** Launch to first window stops when the window server lists the window, which can be before the editor paints into it.
- **Ready depends on the threshold.** An editor that does steady background work above 10% of a core (indexing a large folder, say) is not ready until that stops. VS Code's extension host and file watcher do work for several seconds after the window. If the tree never settles within 180 s, the launch has no ready time and the results file notes it.
- **Warm, not cold.** All numbers are warm starts. A cold start after a reboot is slower for every editor and the gaps change.
- **One machine, local numbers.** These are local measurements on one Mac, with whatever else that Mac runs. They are not CI numbers and are not `bench-compare` results. The load columns in the JSON show how busy the machine was.
- **8 GB machines swap.** On an 8 GB Mac, VS Code's tree near 1 GiB plus the rest of the system pushes macOS to compress and swap memory. That moves every editor's times, and it shrinks RSS most: macOS can swap out an idle editor's pages, so its RSS falls while its footprint, which counts compressed and swapped pages, stays. Each launch records the swap in use and the memory pressure level (1 normal, 2 warning, 4 critical) at the end of its watch, and the results file keeps them. Compare RSS only between runs on machines with no swap in use. RSCode's benchmark also records the compressor size, which this script doesn't.
- **Helm can't open a folder yet.** Folders come in Phase 4. Until then the script skips that scenario for Helm, and those cells say so.
- **Helm's file scenarios are skipped.** The script knows that a file is open when the window's title names it. Helm draws the name in its own title row, and the title macOS sees stays "Helm" (T-214). Khakha decides whether that changes.

## Not measured

- **Typing latency.** It needs keypresses injected the same way into every editor and a screen capture to see the pixel change. `helm --perf-script`, in a build with the `perf-probe` feature, times Helm's own share from inside the app (T-213).
- **Cold start.** See "Warm caches" above.
- **Helm's CI numbers.** T-213 adds a macOS CI job for Helm's first frame and memory, which compares a PR with its base. This directory compares editors on one machine, and CI can't run VS Code or Zed.
