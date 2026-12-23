# 0044. How the outline, signature help, references, rename and code actions look

- Status: Accepted
- Date: 2026-12-23
- Decided by: Khakha

## Context

SY-4 asks for an outline, LS-4 for signature help and find references, and LS-5 for rename and code actions. The PRD doesn't say how any of them look. [ADR 0040](0040-completion-is-one-card-and-hover-shares-its-look.md) settled completion and hover.

## Decision

Each one reuses a part Helm already has where it can. Khakha approved these screens with "All look good to me".

- **Outline** (`cmd-shift-o`). The file finder's floating panel, listing the file's symbols with the icons from ADR 0040. The code behind it moves to the selected symbol.
- **Signature help.** A small card above the line being typed, with the current argument bright and one line of docs.
- **Find references.** A tab beside Problems in the terminal panel, grouped by file.
- **Rename** (`F2`). The user types the new name in the code itself, with no popup. The other uses are highlighted, and they change when the user presses Return.
- **Code actions** (`cmd-.`). A menu under the code, with fixes first and other edits below a line. No light bulb appears in the code.

Asked whether a command should open the hover card at the cursor, Khakha left it for the future.

## Consequences

- SY-4, LS-4 and LS-5 keep their wording. Rename still applies as one transaction, so one undo reverts it in every file.
- Without a light bulb, the wavy underline is the only sign that a fix may exist. The error card from [ADR 0039](0039-errors-at-line-end-and-a-problems-tab.md) also shows the fix.
- References need the terminal panel to hold a tab that isn't a shell, as the problems list does.
- Until the hover command exists, a user can open the hover and error cards only with the pointer.
- Open: how a rename shows that it changed files that aren't open.

## Sources

- The design thread with Khakha, 23 December 2026.
- [prd.md](../prd.md), SY-4, LS-4 and LS-5.
