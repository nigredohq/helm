# T-204: Editor view: shaped visible lines, cursors and selections

After: T-201 and T-202. The benchmarks use T-202's fixture function, and both tasks touch `helm-bench`.

## Goal

`helm-ui` draws one buffer: the lines that fit in the window, shaped with GPUI's text system, with every cursor and every selection of an `Editor`, tabs expanded and wide characters measured. Only visible lines are read from the rope and shaped, so a 10 MB file draws as fast as a 10-line one. The view reads; it doesn't take input yet.

PRD: NF-2 (shaping only what is visible is what keeps scrolling frames short).

## Crates and public interface

Crates: `helm-ui` (the implementation) and `helm-bench` (a new benchmark file and its `[[bench]]` entry only).

Changes below `helm-ui`: none. The view reads `helm_text::TextBuffer` (`line`, `line_to_byte`, `byte_to_line` and the chunk reader) and `helm_editor::Editor::selections`.

`helm-ui` gets two layers:

- **Layout**, built on every platform. The types are `pub` and contain no GPUI type. `crates/helm-ui/tests/` and `helm-bench` call them, so they are part of `helm-ui`'s public interface. `pub(crate)` would hide them from `helm-bench`. Given a line height, a viewport height, a scroll position in lines and pixels, and the buffer's line count, layout says which lines are visible. Given a line's text and a tab width, it turns a byte column into a display column and back, with tabs to the next stop and East Asian wide characters and emoji as two columns. Given the selections and the visible range, it gives each selection's pieces per visible line as byte ranges, with the empty last line and CRLF handled (a selection never draws half a CRLF). Linux builds and tests this layer.
- **The view**, macOS only: a GPUI element that runs the layout, shapes each visible line with `Window::text_system().shape_line` and `TextRun`, paints it with `ShapedLine::paint`, and places cursors and selection rectangles from `ShapedLine::x_for_index`. These are the APIs the spike drew Menlo text, Japanese and emoji with. The spike was a local try of GPUI. Its code is not in this repo. T-201 says what it measured. The view keeps shaped lines between frames keyed by line index and the buffer's `Version`, and reshapes a line only when the version changes or it scrolls into view.

The font, size, colours and tab width are constants in `helm-ui` until ST-1 and ST-2 bring settings and themes. The cursor is a 2 px bar. T-211 adds Vim's shapes.

The view tests hand the view a buffer. They use T-202's fixture where the test names that text. Opening a path from `helm` is T-207. This task does not change `helm` to show a loaded file.

## Choices made and rejected

- **Layout types are `pub` and contain no GPUI type.** They are part of `helm-ui`'s public interface because tests and `helm-bench` call them. Rejected: `pub(crate)`. Rejected: a GPUI type in those signatures.
- **View tests hand the view a buffer.** Rejected: this task showing the buffer `helm` loaded, and rejected the claim that showing it needs no change to `helm`.
- **Shape only the visible lines, and keep shaped lines keyed by `Version`.** Rejected: shaping the whole file on every frame.
- **Benchmarks call T-202's fixture function.** Rejected: a private copy of that text in this task.
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/layout.rs` (new, every platform) | Visible lines for offsets at the top, middle and end of T-202's fixture, a viewport taller than the text, and a partly visible last row. Display columns for ASCII, tabs at each stop position, é, 中 and 😀, and back from a display column inside a wide char or tab to the byte before it. Selection pieces across LF and CRLF lines, a selection ending on the empty last line, a backwards selection, several selections on one line and over several lines, and a selection wholly outside the viewport giving nothing. |
| `crates/helm-ui/tests/view.rs` (new, macOS only, GPUI test support) | Drawing T-202's fixture reads and shapes only the visible lines plus at most one line above and below. Drawing twice with no change shapes nothing the second time. An edit on one visible line reshapes that line only. `to_string` and `slice` over the whole buffer are never called (checked with a counting wrapper over `TextBuffer`). The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |
| Review | Every GPUI type stays inside `helm-ui`'s macOS modules. The `pub` layout types contain none. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test is marked `#[ignore = "T-204: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

`view.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback.

## Performance budget

New benchmark file `crates/helm-bench/benches/ui_layout.rs`, group `ui_layout`, which runs on Linux because the layout layer has no GPUI type:

| Benchmark id | What one iteration does | Target |
| --- | --- | --- |
| `ui_layout/visible_lines_10k` | Layout for one 60-line viewport at the middle of T-202's fixture, with display columns for every visible line | none |
| `ui_layout/selections_1000_cursors_10k` | Selection pieces for 1,000 cursors spread through the fixture, for the same viewport | none |

Gated by the default 5%. `helm-bench` depends on `helm-ui` for this, which on Linux builds without GPUI (T-201).

Shaping time isn't benchmarked here because it needs the window. T-213 measures it as part of NF-2's frame time. The spike gives no frame time to lean on: it shaped visible rows only and drew without visible stalls, but measured nothing per frame. Its code is not in this repo.

## Out of scope

- Keyboard input: T-205. Scrolling beyond a fixed position: T-206. Mouse: T-209, Part 2.
- Syntax colours (Phase 3), the gutter and line numbers, soft wrap (not in the PRD), ligatures, and font fallback settings.
- Goal columns in display columns. `helm-editor`'s goal column counts chars (T-107), so moving up and down past a wide character or a tab lands a column off from what the eye expects. Fixing that needs a measure passed into `helm-editor`, a later `helm-editor` task.

## Open questions for Khakha

1. **What does the real window draw before T-207 loads a file?** Answered 22 December 2026: Khakha picked "View on an empty buffer". The window draws the editor view on an empty buffer with one cursor, and the `helm` crate doesn't change ([ADR 0028](../docs/adr/0028-window-shows-the-editor-view-on-an-empty-buffer.md)).
2. **Do the benchmarks stay in `helm-bench`?** `helm-ui` depends on `helm-project`, and a `helm-project` dependency in `helm-bench` slowed `encoding/decode_encode_bom_10mb` by 21 to 26% on CI (PR #73). Answered 22 December 2026: Khakha picked "helm-bench, as specced". If CI shows the same slowdown after one rerun, the task stops and Khakha gets the numbers.
3. **One PR or two?** ADR 0025 replaces this file's "own spec PR": one draft PR whose first commit is the spec. Answered 22 December 2026: Khakha approved the plan and picked "Stop at spec commit", so implementation waits for approval of that commit.

The approved plan also settles two readings of this file:

- Every edit raises the buffer's `Version`. When it changes, the view reads the visible lines again and shapes only those whose text differs.
- Display widths come from the `unicode-width` crate, per char. An emoji joined from several counts each of them.
