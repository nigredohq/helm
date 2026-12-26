# T-215: Line numbers and the current line's highlight

After: T-209, which adds the clicks that this task has to keep right. `docs/plan.md` says T-214. T-211 changes `EditorView` too, so it and this task run one at a time, in either order.

## Goal

The editor shows a number beside each line, and the line with the cursor has its own background, as every editor screen on the canvas draws them. With several cursors, each of their lines is highlighted ([ADR 0043](../docs/adr/0043-cursors-vim-git-marks-and-folds-in-the-editor.md)).

PRD: ED-3 (which lines have a cursor), NF-2. No requirement names line numbers.

## Crates and public interface

Crates: `helm-ui`.

Changes below `helm-ui`: none. The `helm` crate doesn't change.

**Theme.** `Theme` gains one field, for line numbers.

| Field | Canvas token | Light | Dark |
| --- | --- | --- | --- |
| `faint` | `--color-faint` | `#7D919C` | `#6C757A` |

The highlight uses `ground`, and the numbers on it use `ink`. Both are in `Theme` already.

**Layout.** One new function in `crates/helm-ui/src/layout.rs`, with no GPUI type:

```rust
/// How many digits wide the column of line numbers is: as many as the last
/// line's number has, and at least two.
pub fn number_digits(len_lines: usize) -> usize;
```

All sizes are in points and come from the canvas.

| Part | Size |
| --- | --- |
| Card border to the numbers | 16, as it is to the text today |
| Number column | `number_digits` times the width of the digit `0` in the editor's font, rounded up to a whole point. That is 16 for two digits, as on the canvas |
| Numbers to code | 20 |

- Numbers start at 1 and are right-aligned in their column. They use the editor's font, size and line height, and scroll with the text. The numbers and the highlight are clipped to the viewport's top and bottom, as the text is.
- An empty buffer shows 1. A text that ends in a line break shows a number for the empty last line, because the cursor can go there.
- The column gets wider when an edit takes the line count from 99 to 100, and narrower on the way back. The code moves with it in the same frame. Scrolling never changes the width.

**The highlight.** Each visible line that has a cursor gets a `ground` background, 20 points high, from the inside of the card's left border to the inside of its right border. The cursor is the selection's `head`, so a selection over several lines highlights one of them. The highlight is under the numbers, the selections and the text. The highlighted line is always the one the cursor is drawn on. T-211 draws Vim's visual cursor on the character before `head`, so there the highlight goes with it.

While an input method is composing, every line that shows the marked text is highlighted, which is the line of each selection's start. The fill behind the marked text changes from `surface` to `ground`, so the highlight has no gap.

The highlight stays when the window isn't active, as the cursor does.

**Where the parts live.** `EditorView` draws the numbers and the highlight, because it already works out which visible lines have a cursor. Its bounds grow to the card's inner left edge, so the 16 points of `TEXT_LEFT` in `app.rs` move into it. The launch error, which takes the view's place, keeps its 16 points.

`EditorView::hit` and `EditorView::bounds_for` measure from the start of the code instead of the view's left edge. Both use where the code started in the last frame, as they use its origin and scroll. A click left of the code, on a number or beside it, puts the cursor at the line's start, as a click in the card's left margin does today (question 3).

**Keeping work small.** Each frame calls `shape_line` for the visible numbers only. GPUI keeps the last frame's layouts by text, font and size, so it doesn't lay out a number again that was visible in the last frame, even in a new color.

**Test hooks.** `helm_ui::test_support` gains:

- `line_numbers(&RootView, &App) -> Vec<(usize, bool)>`: the numbers last drawn, from top to bottom, and whether each line is highlighted.
- `code_left(&RootView, &App) -> f32`: where the code starts, from the card's inner left edge.

`take_shaped_lines` goes on counting lines of text only.

## Choices made and rejected

- **The column is as wide as the text needs.** Rejected: a fixed width for five digits, as VS Code has. The canvas draws a two-digit column, and the code would sit 24 points further right in a short file.
- **At least two digits.** Rejected: one digit. A new file would move its code sideways at line 10.
- **GPUI's layout cache keeps the numbers.** Rejected: keeping shaped numbers in `EditorView`, as it keeps lines. That needs rules for colors and themes, and saves one small string and one lookup for each visible number.
- **`EditorView` draws the numbers.** Rejected: a second GPUI view beside it. The two would have to agree on the scroll position and the visible lines in each frame.
- **A selection highlights only the cursor's line.** Rejected: every line of the selection, which the selection's own color already marks.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/line_numbers.rs` (new, every platform) | `number_digits` for 1, 9, 10, 99, 100, 9,999 and 10,000 lines. |
| `crates/helm-ui/tests/line_numbers_view.rs` (new, macOS only, GPUI test support) | An empty buffer shows 1. A text with and without a last line break has the right last number. A view scrolled half a line and a view at the end show the right numbers. The code starts at 16 points, plus the column, plus 20. Going from 99 to 100 lines, and undoing it, moves the code. With three cursors, two of them on one line, two lines are highlighted. A selection made forwards and one made backwards highlight the line of the cursor. Composing at two cursors highlights both lines. A click on a number puts the cursor at the line's start, and a click on a letter still finds that letter. The input method's bounds follow the code when the column gets wider. |
| `crates/helm-ui/tests/theme.rs` (edited, question 1) | `faint` has the values in the table. |
| By hand, in the PR description | Screenshots in light and dark beside the canvas, with one cursor, several cursors, a selection and text being composed. |

**Existing test this task may edit.** `crates/helm-ui/tests/theme.rs` builds both themes field by field, so it doesn't compile once `Theme` has a new field. This task may add `faint: 0x7d919c` and `faint: 0x6c757a` to `the_themes_have_the_canvas_colors`, and nothing else in that file (question 1).

This task is one draft PR ([ADR 0025](../docs/adr/0025-smaller-council-and-one-pr-for-ui-tasks.md)). Its first commit has this file's answers, the interface with `todo!()` bodies and the new tests, each marked `#[ignore = "T-215: not implemented yet"]`. The `theme.rs` edit goes in the same commit, because the field comes with it.

## Performance budget

No new gated benchmark. This changes render code, so the PR reports numbers from before and after:

- `ui_layout/*` and `ui_scroll/*` from CI's `bench` job. The code they time doesn't change, so they stay within the default 5%.
- Launch to first window and memory from `bench/compare/`, labelled local. An empty window's first frame draws one number, so launch should not change. A file that fills the default window adds about 35.

No benchmark covers painting. T-213 measures frame time (NF-2) and keypress to pixel (NF-1).

## Out of scope

- Relative line numbers, as in T-211, and a setting that hides the numbers (ST-1).
- Git marks (TG-3) and fold arrows (SY-4), which share the space around the numbers. Their tasks add the room they need.
- Selecting a line by clicking its number (question 3).
- The line and column in the status row.
- Dimming the highlight in an inactive split pane, where the pane's own background is `ground` ([ADR 0033](../docs/adr/0033-dim-the-inactive-split-pane.md)). The task that adds splits settles it.

## Open questions for Khakha

1. **May this task add the two `faint` lines to `crates/helm-ui/tests/theme.rs`?** That file is protected. The edit would also mean two PRs under ADR 0025. Default: yes, with no other change to it, and one PR, as T-214 did for its edit to `scroll_view.rs`. This blocks the implementation, because `Theme` can't gain a field without it. Answered on 25 December 2026: the default. Asked questions 1 to 3 among others, Khakha wrote "Take your judgment for the next questions."
2. **Is `faint` right for the numbers?** On `surface` it has a contrast of 3.3 to 1 in light and 3.5 to 1 in dark. DESIGN.md asks for 4.5 to 1 for all text, and also says that `faint` is the color for line numbers. Default: use `faint`, as the canvas does, and add "Line numbers are the exception, because the current line's number is in `ink`" to that rule in DESIGN.md. DESIGN.md's row for `--color-ground` also gets "and the current line". The other choice is `muted`, which has 5.9 and 6.3 to 1 and needs no new field, so question 1 goes away. This blocks the implementation. Answered as question 1 is: the default.
3. **What does a click on a line number do?** The canvas doesn't say. VS Code selects the line, and a drag selects more lines. Default: it puts the cursor at the line's start, as a click beside the text does today. Shift, Option, a double-click and a drag act there as they do at the line's start. It doesn't block, and a later task can change it. Answered as question 1 is: the default.
4. **Does T-213's gate run wait for this task?** Answered on 23 December 2026: "yes T-213 waits for T-215" ([ADR 0047](../docs/adr/0047-the-phase-2-gate-waits-for-line-numbers.md)).
