# 0006. Ship both a VS Code keymap and a Vim keymap

- Status: Accepted
- Date: 2026-10-13
- Decided by: Khakha

## Context

Helm's user switches between VS Code-style keys and Vim keys. Adding modes to a keymap engine built without them is costly.

## Decision

v1 ships both keymaps, switchable in settings without a restart (ED-4, ED-5, ED-6). The keymap engine supports modes from Phase 1.

## Consequences

- A `Keymap` is data: modes and bindings. VS Code's has one mode and Vim's has eight. `Dispatcher::set_keymap` switches at runtime.
- Each keymap carries its own undo grouping ([0015](0015-vscode-undo-grouping.md)).
- Vim's behaviour comes from running Vim 9.1 ([0014](0014-vim-behaviour-measured-against-vim.md)).

## Sources

- `docs/plan.md`, Decisions table, "Editing model" row. `docs/prd.md`, ED-4 to ED-6.
- [Thread 02](../history/threads/02-helm-implementation-plan.md).
