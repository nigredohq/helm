# Roadmap

Helm gets built in eight phases, from a headless text core up to an agent panel. There are no dates. A phase starts only when Khakha rules that the previous phase's gate passed. [docs/plan.md](docs/plan.md#roadmap) is the source of truth for the phases and their gates, and only Khakha changes it. This file is the one place that says where things stand, as of 25 December 2026, and what comes next. README.md and docs/plan.md link here instead of keeping their own status.

## Phases

```mermaid
flowchart LR
    p0["0. Foundations<br/>workspace, CI, license check,<br/>AGENTS.md, bench harness"]
    p1["1. Headless core<br/>rope, transactions, undo,<br/>multi-cursor, keymaps"]
    p2["2. Window and rendering<br/>GPUI window, shaping, scrolling,<br/>input and IME, one file"]
    p3["3. Syntax<br/>tree-sitter highlight,<br/>indent, fold, outline"]
    p4["4. Project<br/>file tree, finder, search,<br/>tabs, splits, large files"]
    p5["5. Language servers<br/>TypeScript 7, gopls,<br/>rust-analyzer"]
    p6["6. Terminal and git<br/>terminal, git gutter,<br/>status and diff"]
    p7["7. Agents<br/>ACP client, agent panel,<br/>diff review, one-undo apply"]
    v1(["v1: a week of daily use<br/>instead of VS Code"])

    p0 --> p1 -- "gate passed 8 Dec 2026" --> p2 --> p3 --> p4 --> p5 --> p6 --> p7 --> v1

    classDef done fill:#d3f0d8,stroke:#2f7d3a,color:#0b2e12
    classDef doing fill:#fff3c4,stroke:#a77d00,color:#3d2e00
    classDef todo fill:#eeeeee,stroke:#888888,color:#333333,stroke-dasharray: 4 3
    class p0,p1 done
    class p2 doing
    class p3,p4,p5,p6,p7,v1 todo
```

| Phase | Gate to pass | State |
| --- | --- | --- |
| 0. Foundations | CI runs tests, clippy and benches, and fails a deliberately bad PR | Done |
| 1. Headless core | Property tests pass; rope microbenchmark baseline recorded | Done, gate passed 8 December 2026 |
| 2. Window and rendering | Keypress, frame-time, startup and memory budgets met on a 10k-line file | In progress. T-201 (PR #74), T-202 (PR #73), T-204 (PR #85), T-205 (PR #86), T-206 (PR #89), T-214 (PR #94) and T-207 (PR #95) are merged. T-208 and T-209 are in review |
| 3. Syntax | Re-parsing a 10 MB file never stalls typing | Not started |
| 4. Project | A 100 MB file opens in under 1 s; outside writes keep unsaved edits | Not started |
| 5. Language servers | Khakha edits a real repo in each language; server memory is tracked | Not started |
| 6. Terminal and git | Khakha builds, tests and commits without leaving Helm | Not started |
| 7. Agents | v1: a week of daily use instead of VS Code | Not started |

What each phase delivers is in [CHANGELOG.md](CHANGELOG.md). What v1 must do, requirement by requirement, is in [docs/prd.md](docs/prd.md).

## Phase 1's editor follow-ups

These touch only `helm-editor`, so they can run alongside Phase 2's work, one at a time in this order ([ADR 0018](docs/adr/0018-editor-task-order.md)).

| Task | What it does | State |
| --- | --- | --- |
| T-115 | Bracket objects follow Vim 9.1's forward search when no pair encloses the cursor | Merged (PR #55) |
| T-117 | Fixes from T-112's post-merge council | No spec. Khakha picks which findings go in. |
| T-113 | Vim's `f`, `t`, `F`, `T`, `;`, `,` and `r` | No spec. Waits for T-117. |

## Now: Phase 2, the first window

Phase 2 opens a GPUI window and edits one file in it, then measures the end-to-end budgets for the first time: keypress to pixel (NF-1), frame time while scrolling (NF-2), cold start (NF-3) and memory (NF-4).

T-201 (PR #74), T-202 (PR #73), T-204 (PR #85), T-205 (PR #86), T-206 (PR #89), T-214 (PR #94) and T-207 (PR #95) are merged: Helm opens one file from the command line, saves it, and asks before dropping unsaved changes, VS Code's keys type and edit in it, the view scrolls and follows the cursor, the window follows macOS's light and dark appearance with the editor in a framed card, and `helm-project` loads and saves files. T-208, input methods, T-209, the clipboard and the mouse, T-215, line numbers, and T-211, Vim in the window with the settings file, are in review. Arrows point from a task to the tasks that wait for it.

```mermaid
flowchart TB
    gate{{"Phase 1 gate passed<br/>8 December 2026"}}
    t201["T-201 pin gpui, empty window,<br/>--exit-after-first-frame"]
    t202["T-202 load and save a file<br/>atomically, exact bytes"]
    t204["T-204 editor view: shaped lines,<br/>cursors, selections"]
    t205["T-205 keyboard input through<br/>the Dispatcher"]
    t206["T-206 scrolling, cursor in view,<br/>Page Up and Page Down"]
    t214["T-214 window look: light and dark,<br/>framed editor card"]
    t215["T-215 line numbers and<br/>current-line highlight"]
    t207["T-207 open, edit and save one file,<br/>UI-thread blocking assertion"]
    t208["T-208 IME, dead keys,<br/>emoji picker"]
    t209["T-209 macOS clipboard and mouse"]
    t211["T-211 Vim in the window"]
    t213["T-213 startup, memory, keypress and<br/>frame-time measurement, Phase 2 gate run"]

    gate --> t201 & t202
    t201 & t202 --> t204
    t204 --> t205 --> t206
    t206 --> t214
    t209 --> t215
    t202 & t214 --> t207
    t207 --> t208 --> t209
    t207 --> t211
    t208 & t209 & t211 & t215 --> t213
```

T-201 answered Phase 2's open question: GPUI's test support and a native Metal first frame both run on GitHub's standard `macos-latest` runner (PR #74). gpui's license exceptions are settled ([ADR 0021](docs/adr/0021-gpui-license-exceptions-by-name.md)).

## Later phases

Phases 3 to 7 get their task lists when the phase before them passes its gate, because what agents learn in one phase changes how the next is cut. The scope of each is in the phase table above and in `docs/prd.md`: syntax (SY), project (FP), language servers (LS), terminal and git (TG), and agents (AG).

## After v1

These aren't planned yet. They are the likely next items once v1 ships:

- The Linux port. The headless crates already pass their tests on Linux, so the port covers the window, fonts and input.
- Plugins, using WASM.
- A debugger (DAP).

Agent benchmarking, screen reader support, Windows, remote development and collaboration are out of v1 ([ADR 0009](docs/adr/0009-v1-scope-and-non-goals.md)). Each needs Khakha's decision before it goes on this list.
