# 0015. VS Code-mode typing groups into undo steps

- Status: Accepted
- Date: 2026-11-28
- Decided by: Khakha

## Context

Before T-112, every undo in VS Code mode took back one keystroke. T-110 added `BufferSet::amend` so a run of keystrokes can be one transaction. T-112's spec (PR #46) asked four blocking questions about when a step ends.

## Decision

Khakha's answers for PR #46, as sent:

1. Keep the pause rule. `TYPING_PAUSE` is 1 s.
2. Every cursor move ends the open undo step.
3. Enter starts a new step, and typing right after it joins that step.
4. The keymap carries the grouping, and the dispatcher applies it. `helm-ui` doesn't set it after each switch.
5. Word-by-word steps go to a later task.
6. An edit with nothing to do keeps the open step.
7. `TYPING_PAUSE` stays a constant.

## Consequences

- `Editor::TYPING_PAUSE` is `Duration::from_secs(1)`. `UndoGrouping::Typing` lives on the VS Code keymap.
- The 1 s pause is a judgment call, not a measured match to VS Code.
- T-112's council ran after the merge. Its findings are T-117's scope, which Khakha hasn't picked yet.

## Sources

- `tasks/112-vscode-undo-groups.md`. PRs #46 and #49.
- [Project chat, 28 November 2026](../history/project-chat/project-chat.md), "Khakha's answers for PR #46 (T-112)".
