# Implementation decisions and prior art

AGENTS.md's "Speed, memory and safety" section says: before writing a piece that is new to Helm from scratch, read how 2 or 3 open-source projects do it. This file logs what was read and what was chosen. Add a row in the PR that adds the piece, and name the same projects in the PR description.

This log is for choices the task spec leaves to the implementer. A design call Khakha makes goes in an ADR in [adr/](adr/README.md) instead, and the row can link to it.

Read for the design and write Helm's own code. Copy nothing from Zed's editor crates (GPL) or Helix (MPL-2.0), and don't read another editor's Vim emulation (AGENTS.md, "Rules").

Cite code by path and symbol name, never by line number.

| Date | Piece | Where in Helm | Projects read | Choice | PR |
| --- | --- | --- | --- | --- | --- |
| 2026-12-14 | Measuring editors from outside: process-tree memory and CPU sampling, "ready" when CPU settles, idle CPU, quit time | `bench/compare/winwatch.swift`, `bench/compare/compare.py` | RSCode `port/tools/bench`, `port/tools/bench-memory.swift`, `port/results/benchmark.md` (https://github.com/rokartur/rscode, Apache-2.0). Only one project: this row predates the rule. | Sample every process of the tree with `proc_pid_rusage` every 100 ms; ready is the start of 2 s with under 10% of a core in each 0.5 s, as RSCode defines it; quit is the quit Apple event until the tree is gone. Helm adds a large-folder scenario, alternating rounds and automatic high-variance flags. [bench/compare/METHOD.md](../bench/compare/METHOD.md) has the details. | #71 |
| 2026-12-22 | Editor view: laying out and shaping only the visible lines, and keeping shaped lines between frames | `crates/helm-ui/src/layout.rs`, `selection_pieces`; `crates/helm-ui/src/editor_view.rs`, `EditorView` | xi-editor `rust/core-lib/src/line_cache_shadow.rs` and `width_cache.rs` (Apache-2.0); Floem, the toolkit Lapce uses, `src/views/editor/visual_line.rs` and `view.rs` (MIT) | Floem keeps text layouts by line and clears them all when the document's revision changes. xi tracks which lines the front end already holds and sends the rest. Helm keeps only the last frame's lines by index. When the `Version` changes it reads the visible lines again and shapes those whose text differs, so an edit shapes one line and nothing has to track edits. | #85 |
