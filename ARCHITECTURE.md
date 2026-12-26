# Architecture

This file describes how Helm is put together: which crate owns what, how a keypress becomes text, and how slow work stays off the UI thread. It describes main as of 7 December 2026, with Phase 1 code-complete. [docs/plan.md](docs/plan.md#architecture) is the source of truth for the layering, and [docs/prd.md](docs/prd.md) for the requirements each part serves. The decisions behind it are in [docs/adr/](docs/adr/).

## The rule everything follows

Only `helm-ui` knows that a window exists. No crate below it depends on GPUI, and no GPUI type appears in another crate's public interface. Everything below `helm-ui` builds and tests on a machine with no GPU, which is how Phase 1 shipped an editing engine with no window ([ADR 0002](docs/adr/0002-gpui-only-in-helm-ui.md)).

## Crate layers

Each layer depends only on the layers below it. Green crates have code on main. Grey crates are empty until their phase.

```mermaid
flowchart TB
    helm["<b>helm</b><br/>binary: startup, settings file,<br/>wires the crates together"]
    ui["<b>helm-ui</b><br/>GPUI views: editor, tabs and splits, file tree,<br/>finder, terminal and agent panels"]

    subgraph headless["No window below this line: tested headless on macOS and Linux"]
        editor["<b>helm-editor</b><br/>selections, multi-cursor, commands,<br/>keymaps for VS Code and Vim"]
        subgraph services["Services: run on worker threads against buffer snapshots"]
            syntax["<b>helm-syntax</b><br/>tree-sitter: highlight,<br/>fold, indent, outline"]
            lsp["<b>helm-lsp</b><br/>LSP client: lazy start,<br/>one server per root"]
            project["<b>helm-project</b><br/>files, watching, search,<br/>git, large files"]
            terminal["<b>helm-terminal</b><br/>PTY and emulator,<br/>capped scrollback"]
            agent["<b>helm-agent</b><br/>ACP client,<br/>edit transactions"]
        end
        text["<b>helm-text</b><br/>rope behind Helm's trait, transactions,<br/>undo, snapshots, UTF-16 offsets"]
    end

    bench["<b>helm-bench</b><br/>criterion benchmarks and<br/>the bench-compare gate. Not shipped."]

    helm --> ui
    ui --> editor
    ui --> services
    editor --> text
    services --> text
    bench -.-> ui
    bench -.-> editor
    bench -.-> text

    classDef built fill:#d3f0d8,stroke:#2f7d3a,color:#0b2e12
    classDef planned fill:#eeeeee,stroke:#888888,color:#333333,stroke-dasharray: 4 3
    class text,editor,bench,helm,ui,project built
    class syntax,lsp,terminal,agent planned
```

| Crate | Phase | Owns |
| --- | --- | --- |
| `helm-text` | 1 | `TextBuffer` trait, `Buffer` over ropey, `BufferSet`, `Transaction`, `Snapshot`, `FileFormat` |
| `helm-editor` | 1 | `Selections`, `Editor`, `CommandRegistry`, `Keymap`, `Dispatcher`, `Session`, the `vim` and `vscode` keymaps |
| `helm-bench` | 0 | criterion benchmarks and `bench-compare` |
| `helm` | 0 | `main.rs`: startup flags, starts `helm-ui`. `settings.rs`: finds and parses the settings file |
| `helm-ui` | 2 | Window, views, input, rendering |
| `helm-syntax` | 3 | tree-sitter |
| `helm-project` | 4 | File IO, watching, search, git |
| `helm-lsp` | 5 | Language-server client |
| `helm-terminal` | 6 | PTY and emulator |
| `helm-agent` | 7 | ACP client |

## helm-text

`helm-text` stores text and changes it. Its crate docs in `crates/helm-text/src/lib.rs` hold the full rules. The parts other crates rely on:

- **One trait, one rope.** Every crate reads text through `TextBuffer`. `Buffer` implements it over ropey 1.6.1, and no ropey type appears in the public interface, so swapping the rope touches only this crate ([ADR 0005](docs/adr/0005-ropey-behind-a-helm-trait.md)).
- **Three offset units.** Bytes of UTF-8 for edits and slices, chars for Unicode scalar values, and UTF-16 code units for LSP positions. Every conversion checks its input and returns a `TextError` instead of panicking.
- **Lines the way LSP counts them.** LF, CRLF and a lone CR are line breaks. U+2028, NEL, VT and FF are ordinary characters.
- **Transactions.** A `BufferSet` owns buffers and changes them only through a `Transaction`, a list of `Edit`s that applies, undoes and redoes as one unit. One transaction can span several buffers, so an LSP rename or an agent's multi-file change undoes in one step (ED-2, LS-5, AG-4). `BufferSet::amend` folds the next keystroke into the open transaction, so a run of typing undoes in one step (T-110).
- **Snapshots.** Each change raises the buffer's `Version`. A `Snapshot` is a cheap, immutable copy tagged with that version, which a worker thread can read while the UI thread keeps editing (T-103, NF-9).
- **Bytes on disk.** `FileFormat::decode` records a file's BOM and line breaks, and `FileFormat::encode` writes back the same bytes, even for mixed line breaks (ED-7). Reading and writing files belongs to `helm-project`.

## helm-editor

`helm-editor` turns key events into edits. It knows nothing about windows, files or the clipboard. When a command needs one of those, it returns a `Request` for `helm-ui` to carry out.

- **Selections.** A `Selection` is an anchor and a head. `Selections` keeps them sorted, merged where they overlap, and with one primary.
- **Editing at every cursor.** Each command builds one edit per selection and applies them as one transaction, so a keystroke at 1,000 cursors is one undo step (ED-3).
- **Commands.** Each command has a string id such as `editor.delete_backward`. The `CommandRegistry` maps ids to functions.
- **Keymaps are data.** A `Keymap` is a list of modes and bindings. VS Code's keymap has one mode. Vim's has eight. The `Dispatcher` holds the active keymap and the registry, and each editor holds a `KeyState` with its mode, a partial chord, a pending operator and a count. `Dispatcher::set_keymap` switches keymaps at runtime (ED-6).
- **Undo grouping.** Vim's insert mode groups its edits with `begin_undo_group` and `end_undo_group`. VS Code's keymap carries `UndoGrouping::Typing`, which starts a new step after a 1 s pause, a cursor move, Enter, or a switch between typing and deleting (T-112, [ADR 0015](docs/adr/0015-vscode-undo-grouping.md)).
- **Shared state.** A `Session` holds Vim's registers and the last change that `.` repeats.

## How a keypress becomes text

Everything from the key event to the redraw is built and tested. `helm-ui` carries out the `Save`, `Close` and `Open` requests. A key that only types goes to macOS first, so an input method can compose with it, and the text it commits comes back as a `KeyEvent`. The mouse sets the selections directly, and `helm-ui` carries out `SetClipboard` and copies macOS's clipboard into the register `+` when it has changed.

```mermaid
sequenceDiagram
    autonumber
    actor You
    participant UI as helm-ui<br/>(UI thread)
    participant D as Dispatcher<br/>(helm-editor)
    participant R as CommandRegistry<br/>(helm-editor)
    participant E as Editor<br/>(helm-editor)
    participant B as BufferSet<br/>(helm-text)

    You->>UI: key, IME or mouse event
    UI->>D: KeyEvent (Keystroke and its text)
    D->>D: match the binding for the editor's mode, chord and count
    D->>R: run the command id with its CommandArgs
    R->>E: command, one edit per selection
    E->>B: apply one Transaction
    B-->>E: new Version, undo history updated
    E-->>R: selections moved
    R-->>D: Requests (save, clipboard, open file)
    D-->>UI: Requests to carry out
    UI->>UI: render the frame (NF-1, NF-2)
```

## Threads and processes

This is the design for Phases 2 to 7. Today `helm-ui` loads and saves files this way, on GPUI's background executor, and a debug build panics if `helm-project`'s `load` or `save` runs on the UI thread. The rest comes with its phase.

The UI thread never waits (NF-9). Parsing, LSP traffic, search, git, file IO and agent traffic run on worker threads. Each worker reads a snapshot, never the live buffer, and sends its result back tagged with the version it read. The UI thread drops a result whose version is stale. Language servers, the user's shell and ACP agents run as child processes, so their memory and model calls never live in Helm's process.

```mermaid
flowchart LR
    subgraph uithread["UI thread: never blocks"]
        keys["key event"] --> dispatch["Dispatcher and<br/>CommandRegistry"]
        dispatch --> apply["BufferSet applies<br/>a transaction"]
        apply --> frame["render frame"]
    end

    apply -- "Snapshot tagged<br/>with its Version" --> workers

    subgraph workers["Worker threads: read snapshots only"]
        syntax["parse and highlight<br/>helm-syntax"]
        search["search, file IO,<br/>watching, git<br/>helm-project"]
        lsp["LSP traffic<br/>helm-lsp"]
        term["terminal emulation<br/>helm-terminal"]
        acp["ACP traffic, agent diffs<br/>helm-agent"]
    end

    workers -- "results tagged with a version;<br/>stale ones are dropped" --> frame
    lsp -- "rename as one transaction (LS-5)" --> apply
    acp -- "accepted edits as one transaction (AG-4)" --> apply

    subgraph outside["Outside Helm's process"]
        servers["language servers:<br/>TypeScript 7, gopls, rust-analyzer"]
        shell["login shell in a PTY"]
        agents["ACP agents:<br/>Claude Code, Codex"]
        disk[("disk and git repo")]
    end

    lsp <--> servers
    term <--> shell
    acp <--> agents
    search <--> disk
```

## How CI checks a PR

Every check a machine can run is in CI, so a PR can't pass by weakening its grader. The protected-paths workflow runs from main's copy, so a PR can't edit the check that grades it.

```mermaid
flowchart TB
    pr["Pull request"] --> test["test on ubuntu-latest and macos-latest:<br/>fmt, clippy -D warnings, cargo test"]
    pr --> deny["cargo-deny:<br/>licenses, advisories, bans, sources"]
    pr --> paths["protected-paths:<br/>rules from main's .github/protected-paths.txt"]
    pr --> plan["bench-plan:<br/>check there is something to benchmark"]
    plan --> shard["bench-shard, 8 in parallel, every 8th benchmark id each:<br/>base and head alternate for 3 rounds on one runner"]
    shard --> compare["bench: bench-compare checks the fastest of<br/>3 medians against budgets.toml, 5% by default"]
    paths -- "fails unless Khakha adds<br/>approved-protected" --> label{{"label"}}
```

Required checks on main are `test (ubuntu-latest)`, `test (macos-latest)`, `protected-paths` and `bench`. `cargo-deny` runs on every PR but isn't required. A PR that changes no Rust, Cargo or CI file skips the Rust steps of `test` and the benchmarks, and both checks still pass. After a merge, `bench-record` stores main's numbers as an artifact for 90 days ([ADR 0010](docs/adr/0010-benchmarks-compare-base-and-head.md), [ADR 0023](docs/adr/0023-skip-checks-without-code-and-drop-the-baseline-file.md)).

## Invariants to keep

- No GPUI type below `helm-ui`. No ropey type outside `helm-text`.
- `helm-editor` never touches a file, a window or the clipboard. It returns a `Request`.
- Every edit goes through a `Transaction`. Commands that only move selections aren't transactions and aren't undone.
- A new line uses the buffer's `FileFormat::newline`, never a hard-coded `"\n"`.
- Workers read snapshots. Nothing off the UI thread holds the live buffer.
- `unsafe` only in the crates [docs/unsafe.md](docs/unsafe.md) names, each block under a `// SAFETY:` comment, each file in that inventory. Phase 1 has none.

## More detail

- The two original Excalidraw diagrams, from 21 October 2026, are in [docs/history/files/diagrams/](docs/history/files/diagrams/). Open them at excalidraw.com.
- [docs/research.md](docs/research.md) explains why Helm is built this way: GPU rendering, a rope with cheap snapshots, a UI thread that never blocks, native language servers and ACP.
- [docs/history/files/techniques.md](docs/history/files/techniques.md) explains each speed technique in plain terms.
