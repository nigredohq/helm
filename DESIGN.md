# Design

How Helm looks, and where each part of the design is written down. Read this before any task that draws something in `helm-ui`.

## Where things are

| What | Where |
| --- | --- |
| Drawings of every screen | The "Helm UI brainstorm" canvas on Doop. Ask Khakha for access. |
| Why a screen looks the way it does | The decision records listed below |
| Color values | `crates/helm-ui/src/theme.rs`, `Theme`, which T-214 adds |
| What one task draws | Its file in [tasks/](tasks/) |

On the canvas, use only the "Current design" page. Names there that start with "Old", "Sidebar" or "Save prompt" are options that weren't picked. "Round 1 (old ideas)" is an earlier design.

If the canvas and a decision record disagree, the decision record wins. If a task file and this page disagree, the task file wins.

## Rules for every screen

- Each screen works in light and dark, and Helm follows macOS when the appearance changes.
- Each screen works in both window layouts. Framed is the default and puts panes in bordered, rounded cards. Docked runs them edge to edge with 1 point dividers. Only borders, gaps and corner radii differ ([ADR 0031](docs/adr/0031-two-window-layouts-framed-by-default.md)).
- Color is never the only sign. An error is a cross and a warning is a triangle.
- A floating panel dims the window with a 30% black layer and draws the editor's code at 70% opacity ([ADR 0034](docs/adr/0034-project-search-floats-and-panels-dim-the-window.md)).
- A message about the open file is a bar under the tabs that doesn't take the keyboard. A dialog only answers something the user just did ([ADR 0041](docs/adr/0041-notices-are-a-bar-under-the-tabs.md)).
- Draw only what works. A task doesn't add an empty strip or a key hint for a later task.

## Colors

`Theme` has one field for each color Helm draws today. A task that draws a new color adds it to `Theme`, with its light and dark values from the canvas. View code never contains a color value of its own.

| Canvas token | Used for |
| --- | --- |
| `--color-ground` | The window's background, an inactive split pane, and the current line |
| `--color-surface` | The editor's background and floating panels |
| `--color-sunken` | The active row in a list |
| `--color-line` | Borders and dividers |
| `--color-ink` | Text and cursors |
| `--color-muted` | Secondary text |
| `--color-faint` | Line numbers and disabled marks, nothing else |
| `--color-selection` | Selected text |
| `--color-accent`, `--color-accent-soft` | Agent work, nothing else |
| `--color-caution` | Something waits for the user, unsaved changes, conflicts |
| `--color-added`, `--color-added-soft`, `--color-added-line` | Added lines and new files: the text, the fill and the fill's border |
| `--color-removed`, `--color-removed-soft`, `--color-removed-line` | Removed lines, errors and actions that lose work: the text, the fill and the fill's border |
| `--color-changed` | Files with uncommitted changes |
| `--color-syntax-keyword`, `--color-syntax-string`, `--color-syntax-type` | Code |

Text needs a contrast of at least 4.5 to 1 on each background it is drawn on. `crates/helm-ui/tests/theme.rs`, which T-214 adds, checks it for `ink`. Line numbers are the exception, because the current line's number is in `ink`.

## Sizes, in points

| What | Size |
| --- | --- |
| Small gap between related marks | 4 |
| Icon to its label, padding around a list | 8 |
| Window edge to a card, and between cards | 12 |
| Card edge to its content | 16 |
| Line numbers to code | 20 |
| Corner radius of a row, key or button | 4 |
| Corner radius of a card or floating panel | 8 |
| Title row, and a bar under the tabs | 36 high |
| Line of code | 20 high |

Other gaps are multiples of 4. A gap of 2 is only for fine alignment.

## Fonts

| Text | Font | Size |
| --- | --- | --- |
| Code and file names | Menlo | 13 |
| Panels, the title row and the status row | The macOS system font | 12 |
| Rows in the palette and the finder | As drawn on the canvas | 13 |
| Text typed into the palette | As drawn on the canvas | 16 |

The canvas draws interface text in Geist, which macOS doesn't include. Khakha chose the system font for T-214's title row. No later task has settled the font for other interface text yet, so the system font there is this page's default.

## Decisions by topic

| Topic | Record |
| --- | --- |
| Framed and docked layouts | [0031](docs/adr/0031-two-window-layouts-framed-by-default.md) |
| Light and dark colors, and the framed card | [0045](docs/adr/0045-window-look-joins-phase-2.md) |
| First launch | [0036](docs/adr/0036-one-page-setup-on-first-launch.md) |
| Save prompt | [0030](docs/adr/0030-helm-draws-the-save-prompt.md) |
| Bars about the open file | [0041](docs/adr/0041-notices-are-a-bar-under-the-tabs.md) |
| Split panes | [0033](docs/adr/0033-dim-the-inactive-split-pane.md) |
| Scrolling | [0038](docs/adr/0038-scrolling-follows-every-change-in-whole-line-pages.md) |
| Find in file | [0032](docs/adr/0032-find-in-file-is-in-v1-without-replace.md) |
| Project search and floating panels | [0034](docs/adr/0034-project-search-floats-and-panels-dim-the-window.md) |
| File tree | [0042](docs/adr/0042-file-tree-names-in-place-and-trash-has-no-prompt.md) |
| Terminal | [0035](docs/adr/0035-terminal-position-tab-marks-and-font.md) |
| Git diff | [0037](docs/adr/0037-three-git-diff-views.md) |
| Errors and the problems list | [0039](docs/adr/0039-errors-at-line-end-and-a-problems-tab.md) |
| Completion and hover | [0040](docs/adr/0040-completion-is-one-card-and-hover-shares-its-look.md) |
| Several cursors, Vim, git marks, folds | [0043](docs/adr/0043-cursors-vim-git-marks-and-folds-in-the-editor.md) |
| Outline, signature help, references, rename, code actions | [0044](docs/adr/0044-outline-signature-references-rename-and-code-actions.md) |

A new decision about how Helm looks gets a decision record first, then a row here.
