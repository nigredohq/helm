# T-201: Pin `gpui`, open an empty window, and add `--exit-after-first-frame`

After: Khakha's ruling that Phase 1's gate passed, and a go-ahead for Phase 2. Khakha ruled on 8 December 2026 that the gate passed. On 17 December 2026, Khakha gave Phase 2 the go-ahead and confirmed GPUI as the UI toolkit. T-109's implementation is merged (PR #42), with Khakha's grants on its questions 1 and 2: the `CommandArgs::register` field, and option (a), keeping `vim::keymap()` and `CommandRegistry::with_vim_commands()` as the full keymap and registry.

## Goal

`helm-ui` depends on a pinned `gpui` and opens one empty macOS window. The `helm` binary gets an `--exit-after-first-frame` flag that quits as soon as the first frame is drawn, which is what NF-3's `hyperfine` run times. This task settles how GPUI enters the build: its licenses, its shader build, and how the Linux test job keeps passing.

PRD: NF-3 (the flag NF-3's measurement needs), NF-11 (macOS 14 or later on Apple silicon, headless crates still tested on Linux), NF-12 (license hygiene for GPUI's dependency tree).

## Crates and public interface

Crates: `helm-ui`, `helm`, the workspace `Cargo.toml` and `Cargo.lock`. Any change to `deny.toml` is a protected change and waits for Khakha's written grant (open question 1).

Changes below `helm-ui`: none.

`helm-ui` depends on `gpui` pinned as `=0.2.2`, as a macOS-only dependency (`[target.'cfg(target_os = "macos")'.dependencies]`). Every module that names a GPUI type is behind `#[cfg(target_os = "macos")]`. On Linux, `helm-ui` builds without GPUI and its window entry point returns an error that says Helm has no window on this platform yet. Code that has no GPUI type in it, such as the layout math of T-204, builds on both.

### The version check

The Decisions table names `gpui` 0.2.2 as the crates.io version on 13 October 2026, a dated observation. Checked on 5 December 2026, crates.io still lists 0.2.2 as the newest version, published 22 October 2025, with license Apache-2.0 ([crates.io](https://crates.io/api/v1/crates/gpui)). Pin it as `=0.2.2`. PR #48's proposal 9 asks this task to record the version it pins and check that it builds with the pinned toolchain. So the PR:

- records the newest `gpui` on crates.io on the day it starts, and the version it pins;
- pins `=0.2.2` unless a newer version is out that day, in which case it says what changed between them and pins the one Khakha picks (open question 4);
- shows `cargo build -p helm-ui` and `cargo test -p helm-ui` passing on macOS with `rust-toolchain.toml`'s 1.99.0, with no toolchain change. The spike was a local try of GPUI 0.2.2 on an M2 MacBook Air. Its code is not in this repo. It built 0.2.2 with 1.99.0 and `runtime_shaders`.

If the pinned version isn't 0.2.2, the PR proposes the Decisions table's new wording for Khakha. It doesn't edit `docs/plan.md`.

### The entry point

`helm-ui` exposes one entry point to `helm`: a function that runs the app with a plain options struct and returns when the app quits. The options hold only std and Helm types. In this task they hold one flag, exit after the first frame. No GPUI type appears in the signature or anywhere else in `helm-ui`'s public interface, so `helm` never depends on `gpui`. T-204's layout types and T-206's scroll state are `pub` for the tests and for `helm-bench`. They are part of that public interface. They contain no GPUI type.

`helm` parses its arguments with std only (no argument-parsing dependency in Phase 2), builds the options and calls that entry point. An unknown flag prints a usage line to stderr and exits with code 2. `helm --version` keeps printing what `main` prints today.

With the flag set, `helm-ui` asks GPUI for a callback after the first frame is painted and quits the app from it with exit code 0. The spike found GPUI 0.2.2's `Window::on_next_frame` runs on a later frame request after the first paint, not at the moment the frame reaches the display. The task documents which callback it uses and what moment that is, since NF-3 says "first frame" and GPUI may not expose presentation.

The window has a title, a default size and the system background. It draws nothing else.

### Shaders

The spike built only with the `runtime_shaders` feature, because the spike machine had no `xcrun metal`. That feature compiles Metal shaders when the app starts, which is inside NF-3's 200 ms. GitHub's standard `macos-26` / `macos-latest` runner is an arm64 M1 with 3 vCPU and 7 GB ([hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)). Only the paid `macos-26-xlarge` (M2) lists GPU hardware acceleration ([larger runners](https://docs.github.com/en/actions/reference/runners/larger-runners)). Whether a Metal frame presents on the standard runner is unproven, and runner-images issues [13014](https://github.com/actions/runner-images/issues/13014), [14013](https://github.com/actions/runner-images/issues/14013) and [14717](https://github.com/actions/runner-images/issues/14717) report Metal toolchain problems on macOS 26 images. This task proves a Metal frame presents on that runner, or it stops and asks Khakha. It builds without `runtime_shaders` on CI only when that proof shows the Metal compiler is there, and it reports both startup times locally so Khakha can see what runtime compilation costs. If the default build needs the Metal toolchain on every developer's machine, the PR says so.

## Choices made and rejected

- **Pin `=0.2.2`.** Rejected: a floating `gpui` requirement. If crates.io has a newer version on the day the task starts, Khakha picks the pin (question 4).
- **`gpui` is macOS-only.** Rejected: installing Linux window libraries in the Linux CI job.
- **The entry point takes std and Helm types only.** Rejected: `helm` depending on `gpui`.
- **Prove a Metal frame on the standard runner before a build without `runtime_shaders`.** Rejected: deciding `runtime_shaders` before that proof.
- **A `cargo-deny` exception waits for its own PR.** `deny.toml`'s header says any exception goes in its own PR. Rejected: merging this task while `cargo deny` is red, or hiding the failure behind a list of licenses in the PR description.
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm/tests/cli.rs` (new) | `helm --version` prints the version and exits 0 on both platforms. An unknown flag exits 2 with a usage line. On macOS only, `helm --exit-after-first-frame` exits 0 within 10 s. On Linux, the same command exits non-zero with the "no window on this platform" message and never panics. |
| `crates/helm-ui/tests/window.rs` (new, macOS only) | Under GPUI's test support, opening the app's window creates one window and draws one frame. The file starts with `#![cfg(target_os = "macos")]`. CI also runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. If `gpui` 0.2.2's `test-support` feature can't run on a CI runner, this task says so and stops. That result is a gate for T-204 to T-212. Those tasks rest nine acceptance files on GPUI test support in CI. If it cannot run, those tasks stop and Khakha decides the fallback. The CLI test above is then the only window test. It does not stand in for those nine files. |
| CI | `cargo build --workspace` and `cargo test --workspace` pass on both `ubuntu-latest` and `macos-latest`. `cargo-deny` passes. If it does not, this task waits for the exception PR from question 1. It does not merge while `cargo deny` is red, and it does not edit `deny.toml`. |
| Review | No GPUI type in the public interface of `helm-ui` or any other crate. `cargo tree -p helm --target x86_64-unknown-linux-gnu` shows no `gpui`. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test that needs the implementation is marked `#[ignore = "T-201: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

Every macOS-only test file this phase adds under `crates/helm-ui/tests/` starts with `#![cfg(target_os = "macos")]`, for the same reason as `window.rs`. Each later task repeats that for its own files.

The macOS `helm --exit-after-first-frame` test in `cli.rs` needs a Metal frame on the standard `macos-latest` runner. This task proves that frame presents, or it stops and asks Khakha. See Shaders.

## Performance budget

None gated in this task. T-203 measures NF-3 and NF-4 in CI.

The PR reports, labelled local, the median of five launches of `helm --exit-after-first-frame` with and without `runtime_shaders`, and the release binary's size. For scale, the GPUI spike (local, M2 MacBook Air, 8 GB, warm caches, other apps running) measured a median of 179.15 ms (range 169.75 to 187.96 ms) from launch to the post-paint frame callback with a 10,000-line file loading, built with `runtime_shaders`, and a 5,886,784-byte unstripped release binary. A clean release build took 103.58 s locally, which is what CI's macOS jobs now pay for `gpui`.

## Out of scope

- Drawing text, input and scrolling: T-204 to T-206.
- Measuring startup and memory in CI: T-203.
- Window state restore (FP-8), menus, the app icon, signing and notarization.
- A Linux window. Linux is the first port after v1.

## Open questions for Khakha

1. **Licenses (default: wait for an exception PR, and do not merge while `cargo deny` is red).** The spike's `cargo deny check` for `aarch64-apple-darwin` rejects three crates, and advisory checks fail too. `deny.toml`'s header says any exception goes in its own PR. That PR is Khakha's grant. This task waits for it. An exception scoped to these crates does not copy MPL code into Helm. It is still Khakha's call under NF-12.

   The three crates, with the versions from that check: cbindgen 0.28.0 (MPL-2.0, a macOS build-dependency), option-ext 0.2.0 (MPL-2.0, via zed-font-kit, dirs 5 and dirs-sys) and hexf-parse 0.2.1 (CC0-1.0, via naga).

   gpui's default features include `wayland` and `x11`. Those features meet `cargo deny` checking every target, so Linux crates appear even when `helm-ui` depends on `gpui` only on macOS. `deny.toml` sets `all-features = true` and names no `[graph] targets` list. A `[graph] targets` list, or `default-features = false` on `gpui`, may drop Linux crates. Khakha should see that before granting an exception. With its default features, `gpui` 0.2.2 pulls those Linux crates, including cosmic-text 0.14.0 ([Cargo.toml](https://docs.rs/crate/gpui/0.2.2/source/Cargo.toml)). resvg and usvg 0.45.0, cosmic-text, core-text 21.0.0 and zed-font-kit 0.14.1-zed are MIT OR Apache-2.0, and blade-graphics 0.7.0 is MIT.

   Checked from gpui 0.2.2's Cargo.toml and a resolved lockfile for `gpui = "=0.2.2"`. A `cargo tree` printout did not finish, because the crate download was still running. The lockfile edges are:

   - cbindgen 0.28.0 is gpui's own macOS build-dependency, with no feature flag. A macOS-only targets list keeps it. `default-features = false` keeps it.
   - hexf-parse 0.2.1 is a dependency of naga 25.0.1. gpui build-depends on naga on macOS and on Linux, with no feature flag. blade-graphics also depends on naga, behind `wayland`, `x11` and `macos-blade`. Dropping the Linux features still leaves the macOS build-dependency, so hexf-parse stays.
   - option-ext 0.2.0 is a dependency of dirs-sys 0.4.1, which dirs 5.0.1 uses, which zed-font-kit uses. zed-font-kit is the optional `font-kit` dependency. `font-kit` is a default feature, and `wayland` and `x11` turn it on too. `default-features = false`, with those features left off, drops option-ext. A macOS-only targets list does not, while `font-kit` stays on. `all-features = true` means `default-features = false` on the `helm-ui` dependency does not by itself change the deny graph.

   So neither option drops all three. A targets list drops none of them. Turning the features off drops option-ext only, and only if deny is not resolving with all features. The rest of the tree is still for this task's `cargo deny` run to list.

   Khakha's answer, 8 December 2026, word for word:

   > **Allow these crates by name.** Add an exception for just these crates to `deny.toml` in its own PR, which needs your grant. Using an MPL crate as an unchanged dependency doesn't copy MPL code into Helm's source. The rule is strict because you set it under NF-12 (license hygiene).

   So the exception names cbindgen, option-ext and hexf-parse, each with only its own license, in a separate PR with Khakha's grant. This task still doesn't edit `deny.toml`. If this task's `cargo deny` run finds another crate the exception doesn't name, it stops and asks.
2. **GPUI off Linux.** This spec makes `gpui` macOS-only, so the Linux `test` job needs no window or font libraries and no `.github/` change. The other way is installing apt packages in the Linux job, a protected change. Keep the default?
3. **`runtime_shaders`.** The standard runner's Metal toolchain is unproven (see Shaders). If it lacks the Metal compiler, is `runtime_shaders` acceptable for the gate, given it adds shader compilation to startup?
4. **A newer `gpui` (default: `=0.2.2`).** As of 5 December 2026, crates.io has no newer version (see the version check). If one is out when this task starts, pin it or stay on the version the Decisions table names? Changing the table's wording is your edit.
