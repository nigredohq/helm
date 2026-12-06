# T-203: Measure startup and memory in CI on macOS

After: T-201 and T-202.

## Goal

A new CI job on a macOS runner measures NF-3 (cold start to first frame) with `hyperfine` and NF-4 (memory with one file open) with `footprint`, on the PR's base and head commits on the same runner, uploads both sets of numbers as an artifact, and fails the PR when head is slower or bigger than base by more than its budget. This is the first time Helm's NF numbers come from CI rather than a laptop.

PRD: NF-3, NF-4.

## Crates and public interface

Crates: `.github/workflows/` (a new job), `crates/helm-bench/src/` (reading and comparing the new numbers), `crates/helm-bench/budgets.toml` (only if Khakha sets thresholds for the new measurements), `helm` (one new flag, and the call to the load), and `helm-project` (call T-202's load only; do not change that function). Every path except `helm` and `helm-project` is protected, so this task's PR needs the `approved-protected` label from Khakha. `helm-project`'s load is T-202's. This task does not edit it.

Changes below `helm-ui`: none. `helm` calls `helm-project`. It does not change `helm-project`, `helm-text` or `helm-editor`.

`helm` gets an `--open <path>` flag, or takes a path as its one positional argument as T-207 will (the PR picks one and T-207 keeps it). There is one load: `helm-project`'s load from T-202. It runs on a worker. In this task `helm` calls it, so the NF-4 measurement sees the text in a `helm_text::Buffer`. `helm-ui` does not call it here. T-207 is where `helm-ui` calls it, to open a file. The view shows nothing of the file yet. With `--exit-after-first-frame` Helm still exits after the first frame.

When `HELM_PERF_LOG` is set, `helm` prints a stderr line `first frame` after the first frame, and a stderr line `loaded` after the worker's load returns. NF-3 times `helm --exit-after-first-frame` with no file, so that run has no `loaded` line. NF-4 starts `helm` on T-202's fixture, waits for the `loaded` line, runs `footprint`, and kills the process. It does not read memory at the first frame plus 2 s. A fast read can print `loaded` before `first frame`. That order is fine. The text is in memory once `loaded` has printed.

### The fixture

NF-4 and the later benchmarks use T-202's fixture function. This task does not add a generator.

### The job

- Runs on `macos-latest` for every PR, alongside the existing `bench` job. That label is GitHub's standard `macos-26` runner: an arm64 M1 with 3 vCPU and 7 GB ([hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)), which is NF-11's platform. Only the paid `macos-26-xlarge` (M2) lists GPU hardware acceleration ([larger runners](https://docs.github.com/en/actions/reference/runners/larger-runners)). Whether a Metal frame presents on the standard runner is unproven, and runner-images issues [13014](https://github.com/actions/runner-images/issues/13014), [14013](https://github.com/actions/runner-images/issues/14013) and [14717](https://github.com/actions/runner-images/issues/14717) report Metal toolchain problems on macOS 26 images. NF-3 needs that frame. T-201 proves it presents, or T-201 stops and asks Khakha, and this job waits for that.
- Builds `helm` in release on the base commit and on the head, as `bench-shard` does for criterion.
- The macOS runner image does not ship `hyperfine`. Before the runs, the job installs a pinned version: `cargo install hyperfine --version 1.21.0 --locked`. Checked on 6 December 2026, 1.21.0 is the latest 1.x on crates.io, and 2.0.0 is also published. This spec pins 1.21.0. The flags below (`--warmup`, `--runs`) are in that version.
- NF-3: `hyperfine --warmup 3 --runs 20` on `helm --exit-after-first-frame` for each build, interleaved so a runner slowdown hits both. Hosted runners are never cold, so the job reports warm starts and says so.
- NF-4: five launches per build, reading the `phys_footprint` line of `footprint <pid>`, median kept.
- Uploads one JSON artifact with every run's numbers for base and head, and prints a table: base median, head median, the change, and the PRD target for scale.
- Fails if head's median is worse than base's by more than the budget (below). Doesn't fail on the absolute target, which the Decisions table rules out on shared runners.

## Choices made and rejected

- **`helm` calls T-202's load on a worker.** Rejected: a second loader in `helm` or in `helm-ui`. Rejected: `helm-ui` calling the load in this task. Opening a file is T-207.
- **NF-4 reads `footprint` after the `loaded` line.** Rejected: first frame plus 2 s, which can run before the worker has finished.
- **The 30 MB throwaway writes every page.** `phys_footprint` does not count untouched pages. Rejected: an allocation that is only reserved.
- **Pin `hyperfine` 1.21.0 with `cargo install --locked`.** Rejected: an unpinned `brew install hyperfine`.
- **Gate on head against base, not on the absolute PRD target.** The Decisions table rules out fixed limits on shared runners.
- **Run the job on every PR and cache the two release builds (question 3).** Rejected: running it only when a label is set.
- **This file only sets the task.** The spec PR adds the comparison tests, marked `#[ignore]`, and any stubs. Rejected: putting those tests in the task-list PR.

## Acceptance tests

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and the comparison tests below, each marked `#[ignore = "T-203: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

As with T-002, T-003 and T-005, the grader is the job itself:

- The job runs on this task's PR and uploads the artifact.
- A throwaway branch that adds a 50 ms sleep before the first frame fails the NF-3 check. A throwaway branch that holds a 30 MB allocation and writes to every page of it fails the NF-4 check. `phys_footprint` does not count untouched pages, so a reserved allocation that nothing writes would not fail. The PR links both runs.
- A throwaway branch that changes only a comment passes both. The PR links that run too.
- `crates/helm-bench/tests/` gets a new file testing the comparison code on recorded `hyperfine` JSON and `footprint` output, including a missing base result (head-only, reported, not gated).

## Performance budget

This task sets up the measurement, not a threshold. Proposed for Khakha to set in `budgets.toml`, since only Khakha changes it:

- `startup/first_frame`: the default 5%, or more if three no-change runs show the medians moving more than that.
- `memory/one_file_10k_lines`: the default 5%.

The spike was a local try of GPUI 0.2.2 on an M2 MacBook Air, with other apps running. Its code is not in this repo. What it measured, all local: launch to post-paint callback, median 179.15 ms of five warm launches, with `runtime_shaders` and a 10k-line file loading. NF-3 measures an empty window, so that 179.15 ms does not compare with NF-3. Resident memory was a median 92.13 MiB (range 86.66 to 93.47) two seconds after the first frame with that file open, against NF-4's 100 MB. The spike read RSS from `ps`, not `footprint`, and `phys_footprint` can count GPU and driver memory that RSS leaves out **(guess)**, so the first CI number may sit above the spike's. The PR reports both measures from one run so the gap is known.

## Out of scope

- NF-1 and NF-2: T-213.
- Linux numbers from `/proc`, which NF-4 mentions for Linux CI. Helm has no Linux window, so there is nothing to measure there yet.
- True cold starts (first launch after boot). A hosted runner can't give them.

## Open questions for Khakha

1. **One job or two.** Should T-213's NF-1 and NF-2 runs join this job, sharing one pair of release builds? This spec leaves room for it.
2. **Gating on a shared macOS runner.** If three runs with no code change move by more than 5%, do you want a wider override, or report-only until the noise is known?
3. **CI time (default: run the job on every PR, and cache the two release builds).** Two release builds of `gpui` add roughly 2 × 100 s per PR before caching. A local clean build took 103.58 s. The other choice is to run the job only when a label is set. Most PRs would then have no NF-3 number. This question does not block the job. The spec takes the default until Khakha answers.
