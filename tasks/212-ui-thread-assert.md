# T-212: Debug-build assertion on blocking calls from the UI thread

After: T-207.

## Goal

In a debug build, calling one of `helm-project`'s blocking file functions from the UI thread panics with a message naming the function, and calling it from any other thread works. This is NF-9's "a debug build asserts on blocking calls from the UI thread", for the only blocking calls Phase 2 has.

PRD: NF-9.

## Crates and public interface

Crates: `helm-project` and `helm-ui`.

Changes below `helm-ui`: none in `helm-text` or `helm-editor`. The marker lives in `helm-project`, which is the only crate with blocking calls in Phase 2.

**`helm-project`** gets a small public module, `ui_thread`, with three functions: one that marks the calling thread as the UI thread, one that says whether the calling thread is marked, and one that asserts the calling thread isn't, with the name of the blocking call in its panic message. The mark is a thread-local flag. In release builds the assert compiles to nothing, the mark still records (it costs one thread-local write at startup), and the query still answers. T-202's load and save call the assert first.

**`helm-ui`** marks GPUI's main thread at startup, before the first window opens, and nowhere else. GPUI's background executor threads are never marked.

### The rejected placement

The marker could live in `helm-text`, the one crate below every service, so later blocking calls in `helm-lsp`, `helm-terminal` and `helm-agent` share one flag. That would be a `helm-text` change, which waits for the `helm-editor` chain, and nothing outside `helm-project` blocks in Phase 2. When a later phase adds blocking calls elsewhere, the marker can move down to `helm-text` in its own task (open question 1).

### What NF-9 asks that this task doesn't do

The assertion catches calls into Helm's own blocking functions. It doesn't catch a direct `std::fs` call or a long computation on the UI thread. A debug watchdog that reports a UI-thread stall over some time would catch those, but it doesn't do what NF-9 says, so it isn't here (open question 2).

## Choices made and rejected

- **The marker lives in `helm-project`.** That crate has the only blocking calls in Phase 2. Rejected: putting it in `helm-text` now, which waits on the `helm-editor` chain and which nothing else would use yet (question 1).
- **The assertion names the blocking function and compiles to nothing in release.** Rejected: a stall watchdog in place of the check NF-9 names (question 2).
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-project/tests/ui_thread.rs` (new) | On a thread marked as the UI thread, in a debug build, load and save each panic with a message naming them, and leave no file or temp file behind. On an unmarked thread, they work. Marking one thread doesn't mark another. The query answers on both. The test runs each case on its own spawned thread, so the test harness's threads stay unmarked. |
| `crates/helm-ui/tests/ui_thread_marked.rs` (new, macOS only, GPUI test support) | After the app starts, GPUI's main thread is marked and a background-executor task isn't. Opening and saving a file through the window, as T-207's tests do, never trips the assertion. T-207's `no_ui_wait.rs` stays unchanged. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each new test is marked `#[ignore = "T-212: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

`ui_thread_marked.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback. `crates/helm-project/tests/ui_thread.rs` runs on every platform and does not use that support.

## Performance budget

T-202's `project/` benchmarks must not get more than 5% slower; the check is one thread-local read in debug builds and nothing in release, where benchmarks run.

## Out of scope

- A watchdog for UI-thread stalls.
- Assertions in crates that have no blocking calls yet (`helm-lsp`, `helm-terminal`, `helm-agent`, and `helm-project`'s later search and git).
- Clippy lints banning `std::fs` in `helm-ui`. A later task could add one with `clippy.toml`'s `disallowed-methods`.

## Open questions for Khakha

1. **Where the marker lives (default: `helm-project`).** Or `helm-text` now, as a `helm-text` change granted for this task, so later crates don't move it?
2. **A stall watchdog.** Do you want one in a later task as well, given the assertion only covers Helm's own blocking functions?
