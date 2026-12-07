# How Helm gets fast and light

13 October 2026. A plain explanation of the techniques in [plan.md](plan.md), [prd.md](prd.md) and [research.md](research.md), and of what is already built in [shubhook/helm](https://github.com/shubhook/helm) at `57e3b3b` (the merge of PR #14).

## The problems with VS Code and Cursor

Cursor is a fork of VS Code, so both have the same base problems.

1. **A browser runs the UI.** VS Code's window is Electron, which is Chromium plus Node. You pay for a web engine before you open a file. The one independent measurement found is old. Joe Allen measured VS Code at about 330 MB for a tiny C file, against about 45 MB for Sublime, and 22 s against 1 s to open a 5.8 MB XML file. Today's numbers will differ, and nobody has published a recent, careful comparison.
2. **Extensions run on Node.** Every extension runs in a separate JavaScript process. Microsoft's docs say that keeps extensions from freezing the UI. It does not make them cheap.
3. **Language tooling ran on Node too.** The old TypeScript server was JavaScript. My guess, which the research also marks as a guess, is that it caused much of the "TS projects feel heavy" complaint in every editor.
4. **They were not designed for agents editing many files at once.** An agent's change across ten files should be one thing you review and one thing you undo.

One problem Helm will not solve is that language servers set the memory floor. rust-analyzer has user reports of 12 to 16 GB on a large workspace. That cost is the same in any editor, so Helm measures its own process separately from the servers.

## The techniques

### 1. Draw with the GPU instead of a browser

Helm's UI uses GPUI, the toolkit Zed built. It draws rectangles and text directly on the GPU and caches shaped letters in a texture (a glyph atlas), so a frame is a few draw calls, not a web page layout. The target is 120 frames per second, which leaves 8.33 ms per frame.

This removes problem 1. There is no Chromium and no DOM. Writing a toolkit is as big a job as the editor, so Helm reuses GPUI rather than building one. GPUI is Apache-2.0 on crates.io, so Helm can use it without taking on Zed's GPL. Its version is pinned, and only the `helm-ui` crate may use GPUI types, so an upgrade or a switch to Floem touches one crate.

### 2. Store text in a rope with cheap snapshots

A rope is a balanced tree of small text chunks. Inserting in the middle of a 100 MB file changes a few tree nodes rather than copying the whole string. Finding a line, a byte offset or a UTF-16 offset takes O(log n). UTF-16 matters because language servers count positions in UTF-16 by default.

The bigger win is snapshots. Rope nodes are shared, so a snapshot of the whole file costs about as much as copying a pointer. A background thread can parse or search a snapshot while you keep typing into the live buffer. Zed's Max Brunsfeld said this benefit "matters more than any of that other stuff."

Helm uses the `ropey` crate (Helix ships it) behind Helm's own trait, so swapping it later touches only `helm-text`. This is task T-101, the next one in the plan. Its spec isn't in the repo yet; `tasks/` holds only the template.

### 3. The UI thread only does input, layout and paint

Parsing, language-server traffic, search, git, file reads and agent traffic all run on worker threads against snapshots. Each result comes back tagged with the buffer version it read. If you typed in the meantime, the UI drops the stale result instead of waiting.

This is what keeps typing smooth while a 10 MB file re-parses. The PRD makes it a rule (NF-9), and a debug build will assert if the UI thread makes a blocking call.

### 4. Tree-sitter for syntax, language servers for meaning

Tree-sitter parses incrementally. After an edit it re-parses only the changed part, and it tolerates broken code mid-typing. Helm uses it for highlighting, folding, indentation, the outline and structural selection. It runs highlight queries only on the visible lines plus a margin.

Anything semantic, such as completion, go-to-definition, rename and diagnostics, comes from the official language servers over LSP. Helm owns no semantic code itself.

### 5. Native language servers, started only when needed

Helm uses TypeScript 7 (the Go port of the TS compiler) for TS and JS, gopls for Go, and rust-analyzer for Rust. None needs Node, so Helm ships with no Node runtime at all (NF-10). This removes problem 3. Microsoft reports that opening a file with an error in the VS Code repo went from about 17.5 s to under 1.3 s with TS 7.

To keep server memory down, a server starts only when you open the first file of its language, one server is shared per workspace root, and it shuts down after sitting idle. Changes are debounced and stale requests are cancelled. rust-analyzer's memory-heavy settings (cache priming, proc macros, `checkOnSave`) are exposed so you can trade features for memory. How much each one saves hasn't been measured.

### 6. No extension system in v1

The four languages are built in. There is no general extension host, so nothing like problem 2 exists. If plugins come later they will be WASM, as in Zed and Lapce, which keeps them sandboxed and off a JavaScript runtime.

### 7. Agents run in their own processes over ACP

Helm speaks the Agent Client Protocol, which is to agents what LSP is to language servers. Claude Code, Codex and Gemini CLI already speak it. Each agent runs as a child process, so its model calls, tools and memory never live inside Helm. Helm only shows the agent's messages and diffs and answers its file and terminal requests.

This addresses problem 4 and avoids tying you to one vendor's built-in agent. The PRD requires that an agent's multi-file edit arrives as a per-file diff you accept or reject, applies as one undoable transaction, never silently overwrites unsaved edits, and sees the same diagnostics you see so it doesn't re-run a build to find errors.

### 8. Large files are handled on purpose

Files load lazily, tree-sitter turns off above a size limit, and the longest line is never computed on the UI thread. The target is opening a 100 MB file and jumping to the end in under 1 s without the UI blocking.

## The speed targets

These are targets taken from the research. Nothing has been measured yet. Phase 2, when the window exists, produces the first real numbers.

| ID | What | Target |
| --- | --- | --- |
| NF-1 | Keypress to pixel, the editor's share | under 5 ms average |
| NF-2 | Frame time scrolling a 10k-line file | p99 under 8.33 ms |
| NF-3 | Cold start to first frame | under 200 ms |
| NF-4 | Memory, one file open, no servers | under 100 MB |
| NF-5 | Open a 100 MB file and jump to the end | under 1 s, UI never blocks |
| NF-6 | Typing while a 10 MB file re-parses | NF-1 still holds |
| NF-7 | Rope edits and offset lookups | no regression over 5% |

For scale, Zed claims under 1 s startup, under 10 ms typing latency and about 600 MB RAM, with no published method.

## How the build keeps it fast

The techniques above only hold if every change is checked. Agents write the code, so CI checks everything a machine can check. Here is what is in the repo now.

- **CI on macOS and Linux** runs `cargo fmt --check`, clippy with warnings as errors, and the tests ([ci.yml](https://github.com/shubhook/helm/blob/main/.github/workflows/ci.yml)). `cargo-deny` blocks copyleft dependencies.
- **Base-versus-head benchmarks.** The `bench` job checks out the PR's base commit and its head on the same runner and runs both three times, alternating. Each side keeps its fastest median, and the PR fails if head is more than its budget slower than base. Shared runners are too noisy to compare against earlier runs, so the job never uses a rolling baseline. The job came in PR #11 (T-005), and PR #14 updated the docs to describe it. A separate job records benchmark times on every push to main. The budgets live in [budgets.toml](https://github.com/shubhook/helm/blob/main/crates/helm-bench/budgets.toml), with a default of 5%.
- **Protected paths.** A PR that edits task specs, docs, CI, the budgets file or existing acceptance tests fails unless you add the `approved-protected` label ([protected-paths.txt](https://github.com/shubhook/helm/blob/main/.github/protected-paths.txt)). The check runs from main's copy of the workflow, so a PR can't weaken it. Without this, an agent could pass by loosening the test or the budget.
- **Small crates with a headless line.** Only `helm-ui` knows a window exists. Everything below it, including text, editing, syntax, LSP, project, terminal and agent code, is tested without a GPU.

What is not built yet is the benchmark coverage itself. The only benchmark today is a placeholder that edits a 1 MiB `String` ([harness.rs](https://github.com/shubhook/helm/blob/main/crates/helm-bench/benches/harness.rs)). T-101 replaces it with real rope benchmarks. NF-1 to NF-6 need a window, so they arrive in Phase 2 and later.

## What is still uncertain

- No editor numbers here are fresh. Joe Allen's tests ran on Ubuntu 14.04, Pavel Fatin's are from around 2015, and Zed's are vendor claims. Helm's benchmarks will be the first trustworthy data.
- The language servers can still use gigabytes on a big Rust project. Helm's lighter shell doesn't change that.
- Scope is the main risk to v1, not speed. A daily-driver editor also needs a terminal, git, search, multi-cursor and IME input.
