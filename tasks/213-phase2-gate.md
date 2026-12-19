# T-213: Measure startup, memory, keypress and frame time in CI, and run the Phase 2 gate

After: T-208, T-209, T-211, and T-201 and T-202 for Part 0. IME and input are in Phase 2's scope, so the gate run waits for them. T-208 and T-211 are after T-207, and T-207 is after T-202 and T-206, so the open-save path and the scroll path are in too.

## Goal

Helm measures NF-1 (keypress to pixel, editor's share) and NF-2 (frame time scrolling a 10k-line file) in a scripted run inside the app, and the macOS CI job that Part 0 builds runs it on base and head, so every PR after this one is compared on all four of Phase 2's numbers. The run on this task's PR is the gate run: Khakha reads NF-1 to NF-4 from its artifact and decides whether Phase 2's gate passes.

PRD: NF-1, NF-2, and NF-3 and NF-4 reported together with them.

## Crates and public interface

Crates: `helm-ui`, `helm`, `crates/helm-bench/src/` (reading the new numbers), `.github/workflows/` (the job Part 0 builds), and `crates/helm-bench/budgets.toml` only if Khakha sets thresholds. The `helm-bench` and `.github/` changes are protected and need the `approved-protected` label.

Changes below `helm-ui`: none.

**A `perf-probe` cargo feature** on `helm` and `helm-ui`, off by default, so a shipped build carries no script runner. With it, `helm --perf-script <name> <file>` opens the file, runs a named script, writes a JSON report to stdout and quits. Two scripts:

- **`type`**: 1,000 key events, cycling through letters, a space, Enter and Backspace, in VS Code mode at one cursor near the middle of T-202's fixture, injected into `helm-ui`'s key handler one per frame. For each, the time from the injected event entering `helm-ui` to the end of the frame that shows its result. That leaves out the OS's input delay and the display's scan-out, which is how "editor's share" in NF-1 is read here. The report has the mean (NF-1's target is an average) and the p50, p99 and max.
- **`scroll`**: smooth scrolling from the top of the fixture to the bottom and back by pixel deltas of one line height per frame, then by 20 lines per frame. The report has every frame's time, from the start of GPUI's frame to the end of its paint, as p50, p99 and max (NF-2's target is the p99).

Which GPUI 0.2.2 callbacks mark "end of frame" is for this task to find and document. The spike was a local try of GPUI 0.2.2 on an M2 MacBook Air. Its code is not in this repo. It found `Window::on_next_frame` fires on a later frame request after the paint, not at display presentation **(guess: GPUI exposes no presentation timestamp; if it does, the task uses it)**. The PRD names "the in-app profiler" for NF-2; this probe is that profiler for Phase 2.

**CI.** Part 0's job builds both base and head with `perf-probe`, runs each script five times per build, interleaved, and adds `keypress/type_10k` (mean) and `frame/scroll_10k` (p99) to its artifact and table next to NF-3 and NF-4. A base commit with no `perf-probe` feature reports head-only. Both scripts need a Metal frame on the standard `macos-latest` runner. T-201 proves that frame presents, or T-201 stops and asks Khakha, and this job waits for that.

## Choices made and rejected

- **The gate run is after T-208, T-209 and T-211.** IME, the clipboard, the mouse and Vim in the window are in Phase 2's scope. Rejected: a gate that only waits for the startup job and the UI-thread assert.
- **`perf-probe` is off by default.** A shipped build carries no script runner. Rejected: the scripts in every release binary.
- **CI compares head with base.** Khakha reads the absolute PRD targets from the artifact. Rejected: failing the job on a fixed millisecond limit. The Decisions table rules that out on shared runners.
- **The spike's 179.15 ms is not an NF-3 result.** NF-3 measures an empty window. The spike measured a launch that was loading a 10k-line file. The two do not compare.
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/perf_probe.rs` (new, macOS only, behind `perf-probe`) | Each script runs to the end on T-202's fixture and its report has the documented fields, with as many key timings as keys and at least one frame time per scroll step. The `type` script leaves the buffer edited as the keys say. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |
| CI | The job's artifact on this PR has NF-1 to NF-4 for head. A throwaway branch that sleeps 3 ms in the key path fails the NF-1 comparison, and one that sleeps 3 ms per frame fails NF-2. The PR links both runs. |
| Review | `cargo tree -p helm -e features` without `--features perf-probe` shows the probe isn't built into a default release. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test is marked `#[ignore = "T-213: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

`perf_probe.rs` is not one of the nine GPUI test-support files. Those nine are in T-204 to T-211. This file still needs the `cfg` attribute, and it still waits on T-201 for a Metal frame.

## Performance budget

The comparisons gate on head against base, by the default 5% unless Khakha sets overrides in `budgets.toml`. The absolute targets aren't gated, since the Decisions table rules out fixed limits on shared runners.

**The Phase 2 gate** is Khakha reading, from this PR's CI artifact, each of these under target on the 10k-line fixture:

| PRD | Target | What the spike suggests, all local (M2 MacBook Air, 8 GB, other apps running) |
| --- | --- | --- |
| NF-1 | mean under 5 ms | Nothing measured end to end. The command's share is small: T-110's `amend/type_100_chars_undo_10mb` is a criterion mean of 87 µs, from the `bench-record` artifact for main at `fce6dd7`. The same benchmark's criterion mean in `crates/helm-bench/baselines/main.toml`, from the `bench-record` artifact for main at `bc495ec`, is 85927 ns. Shaping and painting one changed line is unmeasured. |
| NF-2 | p99 under 8.33 ms | Nothing measured. The spike shaped visible rows only and scrolled with no visible stalls. Its code is not in this repo. |
| NF-3 | under 200 ms | The spike's median was 179.15 ms, five warm launches, `runtime_shaders`, with a 10k-line file loading. NF-3 measures an empty window, so that number does not compare with NF-3. |
| NF-4 | under 100 MB | Median 92.13 MiB RSS from `ps`, not `footprint`. The spike's code is not in this repo. |

NF-5 (100 MB file) and NF-6 (typing during a re-parse) belong to Phases 4 and 3. NF-7 keeps holding through the criterion gate on every PR.

If a number is over target, the PR says which, by how much, and what the profile shows; it doesn't change a target, which only Khakha does in the PRD. Numbers from a laptop are labelled local and don't count for the gate.

## Out of scope

- Typing in Vim mode or at many cursors in the gated run. T-211 reports Vim insert mode, labelled local.
- Measuring with real OS input events (needs accessibility permission on the runner) or display presentation.
- Linux numbers.

## Open questions for Khakha

1. **What "editor's share" starts and ends at.** This spec times from the event entering `helm-ui` to the end of the frame's paint. Is that the reading you want, given GPUI may not expose presentation?
2. **Gate on a CI artifact, not fixed limits.** The gate is your reading of the artifact against the PRD targets, and the CI check is a regression against base. Is that how you want Phase 2's gate to work, given the Decisions table?
3. **A target over budget.** If NF-3 or NF-4 lands over target on the runner but under on your Mac, which number decides the gate?

## Part 0: startup and memory in CI on macOS (was T-203)

Khakha folded T-203 into this task on 17 December 2026 (ADR 0026), so the macOS measurement job is built once. Part 0 lands first, in the same PR. T-207 already opens a path given on the command line, so Part 0 uses that path for the NF-4 run. The `--open` flag and the separate load call in `helm` below are dropped.

**One tool for startup and memory: `bench/compare/winwatch.swift`.** It replaces both `hyperfine` and `footprint` below. It already ships in the repo, needs no install on the runner, and its numbers are the ones the README compares with VS Code and Zed. For NF-3 it runs `helm --exit-after-first-frame` and records launch to first window. For NF-4 it reads the process tree's `phys_footprint` (the counter `footprint` prints) from its 100 ms samples, at the first sample after the `loaded` line. Where the text below names `hyperfine` or `footprint`, read `winwatch`. The pinned `hyperfine` install is dropped. Whether winwatch sees Helm's window on the hosted runner is checked against T-201's first-frame result on CI. If it can't, the PR says so and Khakha decides.

### Goal

A new CI job on a macOS runner measures NF-3 (cold start to first frame) with `hyperfine` and NF-4 (memory with one file open) with `footprint`, on the PR's base and head commits on the same runner, uploads both sets of numbers as an artifact, and fails the PR when head is slower or bigger than base by more than its budget. This is the first time Helm's NF numbers come from CI rather than a laptop.

PRD: NF-3, NF-4.

### Crates and public interface

Crates: `.github/workflows/` (a new job), `crates/helm-bench/src/` (reading and comparing the new numbers), `crates/helm-bench/budgets.toml` (only if Khakha sets thresholds for the new measurements), `helm` (one new flag, and the call to the load), and `helm-project` (call T-202's load only; do not change that function). Every path except `helm` and `helm-project` is protected, so this task's PR needs the `approved-protected` label from Khakha. `helm-project`'s load is T-202's. This task does not edit it.

Changes below `helm-ui`: none. `helm` calls `helm-project`. It does not change `helm-project`, `helm-text` or `helm-editor`.

`helm` gets an `--open <path>` flag, or takes a path as its one positional argument as T-207 will (the PR picks one and T-207 keeps it). There is one load: `helm-project`'s load from T-202. It runs on a worker. In this task `helm` calls it, so the NF-4 measurement sees the text in a `helm_text::Buffer`. `helm-ui` does not call it here. T-207 is where `helm-ui` calls it, to open a file. The view shows nothing of the file yet. With `--exit-after-first-frame` Helm still exits after the first frame.

When `HELM_PERF_LOG` is set, `helm` prints a stderr line `first frame` after the first frame, and a stderr line `loaded` after the worker's load returns. NF-3 times `helm --exit-after-first-frame` with no file, so that run has no `loaded` line. NF-4 starts `helm` on T-202's fixture, waits for the `loaded` line, runs `footprint`, and kills the process. It does not read memory at the first frame plus 2 s. A fast read can print `loaded` before `first frame`. That order is fine. The text is in memory once `loaded` has printed.

#### The fixture

NF-4 and the later benchmarks use T-202's fixture function. This task does not add a generator.

#### The job

- Runs on `macos-latest` for every PR, alongside the existing `bench` job. That label is GitHub's standard `macos-26` runner: an arm64 M1 with 3 vCPU and 7 GB ([hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)), which is NF-11's platform. Only the paid `macos-26-xlarge` (M2) lists GPU hardware acceleration ([larger runners](https://docs.github.com/en/actions/reference/runners/larger-runners)). Whether a Metal frame presents on the standard runner is unproven, and runner-images issues [13014](https://github.com/actions/runner-images/issues/13014), [14013](https://github.com/actions/runner-images/issues/14013) and [14717](https://github.com/actions/runner-images/issues/14717) report Metal toolchain problems on macOS 26 images. NF-3 needs that frame. T-201 proves it presents, or T-201 stops and asks Khakha, and this job waits for that.
- Builds `helm` in release on the base commit and on the head, as `bench-shard` does for criterion.
- The macOS runner image does not ship `hyperfine`. Before the runs, the job installs a pinned version: `cargo install hyperfine --version 1.21.0 --locked`. Checked on 6 December 2026, 1.21.0 is the latest 1.x on crates.io, and 2.0.0 is also published. This spec pins 1.21.0. The flags below (`--warmup`, `--runs`) are in that version.
- NF-3: `hyperfine --warmup 3 --runs 20` on `helm --exit-after-first-frame` for each build, interleaved so a runner slowdown hits both. Hosted runners are never cold, so the job reports warm starts and says so.
- NF-4: five launches per build, reading the `phys_footprint` line of `footprint <pid>`, median kept.
- Uploads one JSON artifact with every run's numbers for base and head, and prints a table: base median, head median, the change, and the PRD target for scale.
- Fails if head's median is worse than base's by more than the budget (below). Doesn't fail on the absolute target, which the Decisions table rules out on shared runners.

### Choices made and rejected

- **`helm` calls T-202's load on a worker.** Rejected: a second loader in `helm` or in `helm-ui`. Rejected: `helm-ui` calling the load in this task. Opening a file is T-207.
- **NF-4 reads `footprint` after the `loaded` line.** Rejected: first frame plus 2 s, which can run before the worker has finished.
- **The 30 MB throwaway writes every page.** `phys_footprint` does not count untouched pages. Rejected: an allocation that is only reserved.
- **Pin `hyperfine` 1.21.0 with `cargo install --locked`.** Rejected: an unpinned `brew install hyperfine`.
- **Gate on head against base, not on the absolute PRD target.** The Decisions table rules out fixed limits on shared runners.
- **Run the job on every PR and cache the two release builds (question 3).** Rejected: running it only when a label is set.
- **This file only sets the task.** The spec PR adds the comparison tests, marked `#[ignore]`, and any stubs. Rejected: putting those tests in the task-list PR.

### Acceptance tests

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and the comparison tests below, each marked `#[ignore = "T-203: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

As with T-002, T-003 and T-005, the grader is the job itself:

- The job runs on this task's PR and uploads the artifact.
- A throwaway branch that adds a 50 ms sleep before the first frame fails the NF-3 check. A throwaway branch that holds a 30 MB allocation and writes to every page of it fails the NF-4 check. `phys_footprint` does not count untouched pages, so a reserved allocation that nothing writes would not fail. The PR links both runs.
- A throwaway branch that changes only a comment passes both. The PR links that run too.
- `crates/helm-bench/tests/` gets a new file testing the comparison code on recorded `hyperfine` JSON and `footprint` output, including a missing base result (head-only, reported, not gated).

### Performance budget

This task sets up the measurement, not a threshold. Proposed for Khakha to set in `budgets.toml`, since only Khakha changes it:

- `startup/first_frame`: the default 5%, or more if three no-change runs show the medians moving more than that.
- `memory/one_file_10k_lines`: the default 5%.

The spike was a local try of GPUI 0.2.2 on an M2 MacBook Air, with other apps running. Its code is not in this repo. What it measured, all local: launch to post-paint callback, median 179.15 ms of five warm launches, with `runtime_shaders` and a 10k-line file loading. NF-3 measures an empty window, so that 179.15 ms does not compare with NF-3. Resident memory was a median 92.13 MiB (range 86.66 to 93.47) two seconds after the first frame with that file open, against NF-4's 100 MB. The spike read RSS from `ps`, not `footprint`, and `phys_footprint` can count GPU and driver memory that RSS leaves out **(guess)**, so the first CI number may sit above the spike's. The PR reports both measures from one run so the gap is known.

### Out of scope

- NF-1 and NF-2: T-213.
- Linux numbers from `/proc`, which NF-4 mentions for Linux CI. Helm has no Linux window, so there is nothing to measure there yet.
- True cold starts (first launch after boot). A hosted runner can't give them.

### Open questions for Khakha

1. **One job or two.** Should T-213's NF-1 and NF-2 runs join this job, sharing one pair of release builds? This spec leaves room for it.
2. **Gating on a shared macOS runner.** If three runs with no code change move by more than 5%, do you want a wider override, or report-only until the noise is known?
3. **CI time (default: run the job on every PR, and cache the two release builds).** Two release builds of `gpui` add roughly 2 × 100 s per PR before caching. A local clean build took 103.58 s. The other choice is to run the job only when a label is set. Most PRs would then have no NF-3 number. This question does not block the job. The spec takes the default until Khakha answers.
