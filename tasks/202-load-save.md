# T-202: Load a file and save it atomically, keeping its exact bytes

After: Khakha's ruling that Phase 1's gate passed, and a go-ahead for Phase 2. Khakha ruled on 8 December 2026 that the gate passed. Khakha gave the Phase 2 go-ahead on 17 December 2026. No Phase 2 task comes before it, so it can run alongside T-201.

## Goal

`helm-project` gets the file IO T-104 left to it: read a file into its text and `FileFormat`, and write a buffer back by writing a temp file in the same directory and renaming it over the original. An open-save round trip leaves every byte unchanged, and a failed save never touches the original.

PRD: ED-7 (line endings and BOM preserved on save), NF-8 (temp file and rename), NF-9 (plain blocking functions that `helm-ui` runs on a worker).

## Crates and public interface

Crates: `helm-project` (the implementation) and `helm-bench` (a new benchmark file and its `[[bench]]` entry only).

Changes below `helm-ui`: none. `helm-project` already depends on `helm-text`, and this task uses `FileFormat::decode` and `FileFormat::encode` as T-104 left them.

A new public module, `file`, with two blocking functions and one error type:

- **Load** takes a path and returns the decoded text and its `FileFormat`, the `helm_text::Decoded` T-104 defines, or an error.
- **Save** takes a path, the text and the `FileFormat`, encodes with `FileFormat::encode` and writes it atomically. It returns the number of bytes written, or an error.
- **The error** is an enum that says which step failed: the path doesn't exist, it is a directory, permission was denied, any other IO error with its `std::io::Error`, or the bytes aren't UTF-8, carrying T-104's `DecodeError` (which already tells UTF-16 from invalid UTF-8).

Both functions take `&Path` and std types only. They know nothing of threads, GPUI or editors. Load is the one way Helm reads a file into text. The function itself does not pick a thread. Callers run it on a worker. `helm` calls it in T-203, for the memory measurement. `helm-ui` calls it in T-207, to open a file. T-212 adds the debug check that the caller is not the UI thread.

### Rules the implementation follows

- The temp file is created in the target's own directory, so the rename never crosses a file system, with a name that can't collide with a user's file (a dot-prefixed name with the process id and a counter). It is written in full, flushed with `File::sync_all`, then renamed over the target.
- A save to a path that doesn't exist creates the file.
- A save keeps the target's permission bits. A save through a symlink writes the file the link points to and leaves the link in place (open question 1).
- On any failure the target is untouched and the temp file is removed. If removing it fails too, the error returned is the first one.
- Load reads the file in one `std::fs::read`. Large files and lazy loading are Phase 4 (FP-7, NF-5).

### The 10k-line fixture

`helm-project` gets one public function that returns the 10,000-line text later tasks share. 10,000 lines ending in LF, about 51 bytes each (about 510 KB), of Rust-like ASCII, with a line of `中文` and a line with 😀 every 100 lines. The spike read a text of that size once and did not time it. The spike was a local try of GPUI. Its code is not in this repo. T-201 says what that try measured.

The function lives in `helm-project`, not in `helm-bench`. `helm-ui`'s tests need the same text, and `helm-ui` cannot depend on `helm-bench`. `helm-bench` calls the function for this task's benchmarks. T-204, T-206, T-207 and T-213 call the same function. There is no second generator.

## Choices made and rejected

- **Save by a temp file in the target's directory, `sync_all`, then rename.** Rejected: writing in place, which can leave a half-written file.
- **Load and save are plain blocking functions.** They do not spawn a worker and they do not know about GPUI. Rejected: the load function choosing its own thread. `helm` (T-203) and `helm-ui` (T-207) are the callers.
- **One fixture function in `helm-project`.** Rejected: a generator that only `helm-bench` can call. Rejected: each later task building its own 10k-line text.
- **Write through a symlink and keep the mode bits.** Rejected: refusing to save through a symlink (question 1). The spec takes the default until Khakha answers.
- **`sync_all` on every save.** Rejected: skipping the flush (question 2).
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-project/tests/file_round_trip.rs` (new) | Load then save, in a temp directory, leaves the bytes unchanged for: the empty file, LF, CRLF, lone CR, mixed endings, a BOM with each, no final newline, and text with é, 中 and 😀. Saving after an edit that used `FileFormat::newline` writes that newline. A save to a new path creates it. |
| `crates/helm-project/tests/file_errors.rs` (new) | A missing path, a directory, a UTF-16 file with and without a BOM and invalid UTF-8 each return the documented error variant, with T-104's `DecodeError` for the last two. On Unix: a save into a read-only directory fails and leaves the original's bytes and modification time unchanged, and leaves no temp file. A save keeps the file's permission bits. A save through a symlink writes the target and keeps the link. |
| `crates/helm-project/tests/file_properties.rs` (new) | proptest, 256 cases: any bytes that decode as UTF-8 load and save back byte for byte. After any save, the directory holds exactly the files it held before, plus the target if it was new. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test is marked `#[ignore = "T-202: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

## Performance budget

New benchmark file `crates/helm-bench/benches/project.rs`, group `project`:

| Benchmark id | What one iteration does | Target |
| --- | --- | --- |
| `project/load_10mb` | Load a 10 MiB file of the `benches/cursor.rs` text from a temp directory | none |
| `project/save_10mb` | Save that text back to the same path | none |

Gated by the default 5% in `budgets.toml`, with no override. The base commit has no `project` benchmarks, so they are head-only in this task's PR. Disk timings on a shared runner are noisy; if the gate flaps, the PR reports it and Khakha decides on an override. No spike number applies. The spike read a text of about this size once and did not time the read. Its code is not in this repo.

## Out of scope

- Opening a file from the command line and the save key: T-207.
- File watching and reloading on outside changes (FP-6), large files (FP-7), hot exit (FP-9): Phase 4.
- Encodings other than UTF-8.
- Keeping extended attributes, ACLs and the file's creation date across the rename.

## Open questions for Khakha

1. **Symlinks and permissions (default: write through the link, keep the mode bits).** The rename replaces the link's target, not the link. Another choice is refusing to save through a symlink.
2. **`sync_all` on every save (default: yes).** It is slower on some disks, but NF-8 is about not losing data.
