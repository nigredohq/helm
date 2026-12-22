# T-205: Keyboard input through the `Dispatcher`, VS Code keymap first

After: T-204. T-112 is merged (PR #49) and filled in `Editor::set_time`. Its spec is PR #46, with every open question answered.

## Goal

Key presses in the window become `helm_editor::KeyEvent`s and go through one `Dispatcher` with VS Code's keymap, so typing, moving, selecting, deleting, undo and redo work in the window exactly as `helm-editor`'s tests say they do. `helm-ui` gets its own place to register the commands only it can run, and carries out the `Request`s commands return.

PRD: ED-4 (the VS Code bindings T-107 made, now live in a window), NF-1 (the key path this task builds is what T-213 times).

## Crates and public interface

Crates: `helm-ui`.

Changes below `helm-ui`: none. This task uses, unchanged: `Key`, `Modifiers`, `Keystroke`, `KeyEvent::new` and `KeyEvent::with_text`; `Dispatcher::new`, `Dispatcher::dispatch_in`, `Dispatcher::sync` and `KeyState::cancel`; `Editor::set_time` (T-112); `CommandRegistry::with_vim_commands` (the registry holding every command both keymaps bind: under Khakha's grant of T-109's question 2 option (a), now merged, it holds all 143 commands, and `vim::keymap()` is Vim's full keymap); `CommandRegistry::register`; `Keymap::bind`; `vscode::keymap`; and `Session` and `Request` from T-109. Khakha also granted T-109's question 1, so a pending Vim register travels in a `CommandArgs::register` field next to the count. `helm-ui` never builds `CommandArgs` for Vim keys itself, so it needs nothing from that field beyond what `dispatch_in` passes along.

What `helm-ui` adds, all internal to it:

- **Key conversion**, with no GPUI type in its tests' inputs beyond what the macOS module hands it: a function from GPUI's keystroke (key name, modifiers, and the text the key types) to a `KeyEvent`. Named keys map to `Key`'s variants, `cmd`, `ctrl`, `alt` and `shift` to `Modifiers`, and a key that types text (including Option-letter text such as `å`) becomes `KeyEvent::with_text`. A key with no `Key` equivalent (media keys, `fn` alone) is dropped. The table is written from GPUI 0.2.2's `Keystroke` docs and checked on a real keyboard.
- **One `Dispatcher` and one `Session` per app**, one `KeyState` per editor. Every key-down goes to `dispatch_in` with the editor's contexts (none yet). When the dispatcher handled the key, `helm-ui` stops the platform from also inserting it as text. The order this assumes is question 1. T-208 builds on that default.
- **`helm-ui`'s own commands**, registered into the dispatcher's registry with `CommandRegistry::register` under ids in a `ui` namespace (`ui.save`, `ui.cut`, `ui.copy`, `ui.paste` and the rest as later tasks add them). Each is a plain `CommandFn` that pushes a `Request` or records an intent for `helm-ui` to carry out after the dispatch returns. Bindings for them go into `helm-ui`'s copy of the keymap with `Keymap::bind`, so `vscode.rs` and its 39 pinned bindings stay unchanged. This task registers none yet; it builds the place they go and the loop that carries out requests, and handles none of the requests (T-207 and T-209 do).
- **Time for undo steps (T-112).** Before each `dispatch_in`, `helm-ui` calls `Editor::set_time` on the editor the key goes to, with the key event's timestamp if GPUI gives one, or else the time it received the event, as a `Duration` from one monotonic origin taken at startup. `helm-editor` decides from it where VS Code's typing steps end at a one-second pause. `helm-ui` runs no timer for this, and never calls `set_undo_grouping`: the keymap carries the grouping and the dispatcher applies it (Khakha's answer 4 on PR #46).
- **Focus.** When the window loses key focus, `KeyState::cancel` runs, so a half-typed chord doesn't survive a Cmd-Tab.
- **Errors.** A `CommandError` from a dispatch is logged to stderr in debug builds and otherwise ignored; there is no status area yet.

After each dispatch, the view redraws if the buffer's version or the selections changed.

## Choices made and rejected

- **`helm-ui` registers its own commands and binds them on a copy of the keymap.** Rejected: editing `vscode.rs`, whose tests pin 39 bindings.
- **Option-letter text is compared apart from the keystroke.** `KeyEvent::parse("alt-a")` sets no text, because `KeyEvent::new` sets text only when Alt, Ctrl and Cmd are all off. The keystroke is checked against `parse`. The text is checked against `KeyEvent::with_text` of that keystroke and `"å"`. Rejected: expecting `parse("alt-a")` to carry `"å"`.
- **`Editor::set_time` before each `dispatch_in`.** Rejected: a timer inside `helm-ui`, and rejected `helm-ui` calling `set_undo_grouping`.
- **Key-down runs first, and a handled key is not inserted again.** That is question 1's default. Rejected: deciding the order is already proven.
- **This file only sets the task.** The spec PR adds the stubs and the ignored tests. Rejected: putting `todo!()` stubs or tests in the task-list PR.

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-ui/tests/key_conversion.rs` (new, macOS only) | Letters, digits, shifted symbols, each named key `Key` has, each modifier alone and combined, Option-letter text, and a dropped key. For a plain key, the `KeyEvent` matches `KeyEvent::parse` for the same key in T-106's notation. For Option-A, the test compares the keystroke with `KeyEvent::parse("alt-a")` and the text with `KeyEvent::with_text` of that keystroke and `"å"`, as two checks. `parse("alt-a")` itself sets no text. The file starts with `#![cfg(target_os = "macos")]`. CI runs `cargo test --workspace` on `ubuntu-latest`, and `gpui` is a macOS-only dependency. |
| `crates/helm-ui/tests/typing.rs` (new, macOS only, GPUI test support) | Simulated keystrokes into the window: typing `hello`, Enter in a CRLF buffer writing CRLF, Backspace, arrows, shift-arrows, `cmd-z` and `cmd-shift-z`, `cmd-d` adding a cursor and typing at both. The buffer and selections after each match what `Dispatcher::dispatch_in` gives headless for the same keys. A handled key isn't inserted twice. Losing focus mid-chord (`cmd-k` then focus loss) leaves no pending chord. Typing `ab`, waiting with a test clock past `Editor::TYPING_PAUSE`, then typing `cd`, undoes in two `cmd-z` steps, and typing `abcd` with no wait undoes in one, showing `set_time` is called before each key. The file starts with `#![cfg(target_os = "macos")]`, for the same reason as `key_conversion.rs`. |

This file only sets the task. Before implementation starts, this task gets its own spec PR. That PR adds the interface stubs, with `todo!()` bodies, and these acceptance tests. Each test is marked `#[ignore = "T-205: not implemented yet"]`. Implementation starts after that spec PR merges. The task-list PR adds no tests and no stubs.

`typing.rs` is one of the nine files that need GPUI test support on CI. If T-201 finds that support cannot run on CI, this task stops and Khakha decides the fallback. `key_conversion.rs` does not use that support. It still needs the `cfg` attribute.

## Performance budget

None gated here; T-213 times the whole key path for NF-1. What NF-1's 5 ms can spend on the command itself is small and measured. T-110's `amend/type_100_chars_undo_10mb` is a criterion mean of 87 µs, from the `bench-record` artifact for main at `fce6dd7`, as T-108 states it. The same benchmark's criterion mean in `crates/helm-bench/baselines/main.toml`, from the `bench-record` artifact for main at `bc495ec`, is 85927 ns. T-108's `vim/insert_100_chars_undo_10mb` has an ungated 250 µs target. No spike number applies. The spike drove its buffer through GPUI's input handler, not a dispatcher, and timed nothing per key. Its code is not in this repo. T-201 says what the spike was.

## Out of scope

- Vim in the window: T-211. The keymap here is VS Code's only.
- IME, dead keys and the emoji picker: T-208.
- Save, cut, copy and paste: T-207 and T-209.
- The rules for VS Code's undo steps. They are T-112's, in `helm-editor`; this task only supplies the time.
- Key repeat rate and loading keybindings from TOML (ST-1).

## Open questions for Khakha

1. **Key-down order (default: the key-down handler runs first, and a handled key is not also inserted).** This spec assumes GPUI 0.2.2 calls the key-down handler before the input handler, and that a handled key can stop the platform from inserting the text again. That order is not checked against GPUI's source in this file. The implementation confirms it. If the order is the other way, the PR says so. T-208's key routing builds on this default. The question does not block T-205 from starting.

2. **One PR or two, and does implementation wait for approval of the spec commit?** ADR 0025 replaces this file's "own spec PR": one draft PR whose first commit is the spec. Answered 22 December 2026: Khakha approved the plan and picked "Go straight through", so for T-205 only, implementation doesn't wait for approval of that commit.
3. **What makes `cmd-k` a pending chord in the focus test?** `vscode::keymap()` has no chord, so `cmd-k` is unbound and the test would pass with no cancel code. Answered 22 December 2026: Khakha picked "Test-only binding". The test binds `cmd-k cmd-s` through `test_support`, checks that `cmd-k` is pending, then checks that losing focus clears it. The shipped keymap doesn't change ([ADR 0029](../docs/adr/0029-shipped-vscode-keymap-has-no-chord.md)).
4. **Who reviews?** Answered 22 December 2026: Khakha picked "Self-review plus delegate". The implementer reviews first, then one council delegate, as ADR 0025 says.
