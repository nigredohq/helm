# 0036. The first launch shows a one-page setup

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

Helm has two keymaps and two window layouts, and nothing asks which ones the user wants. A missing language server would show only when the user opens a file of its language. Khakha compared a single page, a setup sidebar beside a live editor, and a panel that asks one question at a time.

## Decision

Setup is one page. Khakha said "Go with A that the finest".

- The page asks for the keys, VS Code or Vim, and the layout, framed or docked. VS Code and framed are selected at first. The theme follows macOS (ST-2), so the page doesn't ask for it.
- Picking a layout changes the window right away. The choices stay in the same place when it does.
- The page lists each language server with its path, or says it wasn't found and gives the install command. Helm installs nothing itself.
- Return opens a folder. A second button starts with an empty file.
- The page appears only when no settings file exists. A palette command opens it again.

Khakha approved the server list, when the page appears, the palette command and the priority with "Yes to all".

## Consequences

- The PRD gains ST-8 as a Should, so v1 can ship without the page.
- A settings UI stays out of scope for v1. This page only sets up the settings file, and later changes go through that file or the palette.
- Helm writes the settings file itself here. Opened again, the page must keep every setting it doesn't ask about.
- The page says both choices can change from the palette. ST-4 covers that for the layout. The keymap needs a palette command too, because ED-6 names only settings.
- Looking for the language servers runs on a worker (NF-9), and the first frame doesn't wait for it (NF-3). It starts no server, so LS-1 still holds.

## Sources

- The design thread with Khakha, 22 December 2026.
- [prd.md](../prd.md), ED-6, LS-1, ST-1, ST-2, ST-4, NF-3 and NF-9.
