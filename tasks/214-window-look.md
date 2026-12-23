# T-214: Window look: light and dark colors, and the framed editor card

After: T-206. T-207 waits for this task.

## Goal

Helm's window looks like the framed design on the canvas, as far as Phase 2 has parts to draw. It has a light and a dark theme and follows macOS when the appearance changes. The editor sits in a bordered, rounded card under a title row that Helm draws. T-207's save prompt then uses these colors instead of adding its own.

PRD: ST-2 (light and dark themes that switch live), ST-4 (the framed layout only; the docked one and the switch come later).

## Crates and public interface

Crates: `helm-ui`.

Changes below `helm-ui`: none. The `helm` crate doesn't change.

**Theme.** A new module, `crates/helm-ui/src/theme.rs`, built on every platform and with no GPUI type in it. Colors are `0xRRGGBB`, as `editor_view.rs` has them today.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// The window's background.
    pub ground: u32,
    /// The editor card's background.
    pub surface: u32,
    /// The editor card's border.
    pub line: u32,
    /// Text and cursors.
    pub ink: u32,
    pub selection: u32,
}

impl Theme {
    pub const LIGHT: Self;
    pub const DARK: Self;
}
```

| Field | Canvas token | Light | Dark |
| --- | --- | --- | --- |
| `ground` | `--color-ground` | `#F4F7F8` | `#17191B` |
| `surface` | `--color-surface` | `#FFFFFF` | `#1C1F21` |
| `line` | `--color-line` | `#C9D7DE` | `#363C40` |
| `ink` | `--color-ink` | `#16242C` | `#D9DDDF` |
| `selection` | `--color-selection` | `#C9E0EC` | `#2C3F4B` |

The canvas has more colors. Each one joins `Theme` in the task that first draws it.

**Following macOS.** The window reads `Window::appearance` when it opens, so the first frame already has the right theme. `observe_window_appearance` switches it later. `Light` and `VibrantLight` give `Theme::LIGHT`, and `Dark` and `VibrantDark` give `Theme::DARK`.

A shaped line holds its text color. When the theme changes, `EditorView` drops the lines it kept, so the next frame shapes the visible lines again in the new color. The scroll position, the text and the selections stay as they are.

**Layout.** All sizes are in points and come from the canvas.

| Part | Size |
| --- | --- |
| Title row | 36 high, on `ground`, holding the macOS window buttons and "Helm" in the macOS system font, semibold, 12 point, `ink` |
| Gap from the card to the window's left, right and bottom edges | 12 |
| Card | 1 point `line` border, 8 point corner radius, `surface` background |
| Space inside the card's border, above and below the text | 10 |
| Space inside the card's border, left of the text | 16 |

The title row replaces the native title bar's background: `TitlebarOptions` gets `appears_transparent: true` and a `traffic_light_position` that centers the buttons in the row, 12 points from the left. `WINDOW_TITLE` stays the window's title for macOS.

The editor's viewport is the area inside the card's border and its top and bottom space. That is 70 points shorter than the window, so the default 768 point window has 698 points, or 34 whole lines. Today it has 38. Visible lines, scrolling and Page Up and Page Down use the viewport's height, as they do now.

Text, selections and cursors are clipped to the viewport's top and bottom and to the inside of the card's right border. Today the window's edge does this. The 10 point spaces don't scroll with the text.

`crates/helm-ui/src/editor_view.rs` loses its four color constants. The font, font size, line height and cursor width don't change.

**Test hooks.** `helm_ui::test_support` gains four functions:

- `theme(&RootView) -> Theme`.
- `set_appearance`, which runs the same code as the `observe_window_appearance` callback with a given `WindowAppearance`. gpui 0.2.2's test window ignores `on_appearance_changed`, so a test can't raise the real event.
- `viewport_height(&RootView, &App) -> f32`, the height the editor view last drew at.
- `take_shaped_lines` for the window's own editor view.

The title row and the card carry GPUI debug selectors, `title-row` and `editor-card`, so tests can read their bounds.

## Choices made and rejected

- **Colors are constants in `helm-ui`.** Rejected: a theme file or color settings, which need ST-1's settings file.
- **`Theme` has only the colors this task draws.** Rejected: copying every canvas token now, because nothing would use or test the rest.
- **Draw only parts that work.** Rejected: an empty tab strip, sidebar or status row. The canvas's empty window has a tab strip, a status row and key hints. Tabs are Phase 4, T-207 adds the status area and the file name, and the keys in the hints do nothing yet.
- **Framed only.** Rejected: building the docked layout now. The switch needs settings or the command palette, and neither exists.
- **Drop all kept lines when the theme changes.** Rejected: keeping a second color path for shaped lines. A theme change is rare, and only the visible lines are shaped again.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/theme.rs` (new, every platform) | Both themes have the values in the table above. `ink` on `surface`, on `ground` and on `selection` has a contrast ratio of at least 4.5 to 1 in both themes. |
| `crates/helm-ui/tests/window_look.rs` (new, macOS only, GPUI test support) | The title row and the card have the bounds in the layout table, at the default size and after a resize. The viewport is 70 points shorter than the window. Each of the four appearances gives the right theme. Switching the appearance shapes every visible line once, and the next frame shapes none. Switching keeps the text, the selections and the scroll position. Setting the appearance it already has shapes nothing. |
| By hand, in the PR description | Screenshots of the real window in light and dark beside the canvas. Changing the appearance in System Settings switches an open window. The window buttons are centered in the title row, the row drags the window, and full screen looks right. A half-scrolled line is cut off at the viewport's edge. |

**Existing tests this task may edit.** `crates/helm-ui/tests/scroll_view.rs`, from T-206, takes the window's height as the editor's height. The card makes that wrong. This task may make these two edits and no others in that file, and no assertion changes (question 1):

- The helper `Fixture::height` returns `test_support::viewport_height`.
- `a_resize_keeps_the_top_line_and_the_end_in_reach` resizes the window to 470 and 670 points instead of 400 and 600, so the viewport is still 400 and 600.

This task is one draft PR (ADR 0025). Its first commit has this file's answers, the interface with `todo!()` bodies and the new tests, each marked `#[ignore = "T-214: not implemented yet"]`. The `scroll_view.rs` edits go in their own commit.

## Performance budget

No new benchmark. This changes render code, so the PR reports numbers from before and after:

- `ui_layout/*` and `ui_scroll/*` from CI's `bench` job. The code they time doesn't change, so they should stay within the default 5%.
- Launch to first window and memory from `bench/compare/`, labelled local. NF-3's budget is 200 ms, and T-204 measured just over that locally, so a slower start needs a reason in the PR.

No benchmark covers painting. T-213 measures frame time (NF-2).

## Out of scope

- The settings file and choosing a theme by hand (ST-1), the docked layout and its switch (ST-4).
- Syntax colors: Phase 3. The sidebar, tabs and splits: Phase 4.
- The file name, the unsaved marker, the status area and the save prompt: T-207.
- Line numbers and the current line's background: T-215.
- Key hints in the empty window, until those keys work.

## Open questions for Khakha

The answers below came on 23 December 2026 in a message sent through T3 Code. Khakha confirms them by adding the label to the PR that carries this file and merging it.

1. **May this task make the two edits to `scroll_view.rs` described above?** Answered: "yes, T-214 may edit the two spots in T-206's scroll_view.rs test, no assertion changes".
2. **Which font does the title row use?** The canvas uses Geist, which macOS doesn't include. Answered: "use the macOS system font for the title row, no bundled Geist".
3. **Do line numbers and the current line's background belong here?** Every editor screen on the canvas has them, but T-204 left line numbers out and no task had them. Answered: "leave line numbers and the current-line highlight out and add them as a separate Phase 2 task in the plan". That task is T-215.
