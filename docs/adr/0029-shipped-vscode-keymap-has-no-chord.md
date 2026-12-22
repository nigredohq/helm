# 0029. T-205 ships no chord, and its chord test binds its own

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

T-205's focus test presses `cmd-k`, drops focus and checks that no chord is pending. None of the 39 bindings in `vscode::keymap()` is a chord, so `cmd-k` is unbound there. The test would pass even with no code to cancel a chord.

## Decision

Asked how the test should get a chord, Khakha picked "Test-only binding". The option read: "The test adds a cmd-k cmd-s binding through test_support. The test first checks that cmd-k is pending, then that focus loss clears it. The shipped keymap is unchanged."

Rejected: pressing `cmd-k` with the shipped keymap, and shipping a real chord in T-205.

## Consequences

- `helm_ui::test_support::bind` adds a binding to a window's copy of the keymap. T-209's "a click after `cmd-k`" test has the same gap and can use it.
- The first real chord comes with the task that needs one, such as T-211's keymap toggle.

## Sources

- Khakha's answers to the T-205 plan, 22 December 2026, recorded in [tasks/205-keyboard-input.md](../../tasks/205-keyboard-input.md).
