# 0040. Completion is one card with icons, and the hover card puts an error first

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

LS-3 asks for completion and LS-4 for hover. Neither says how they look. Khakha compared completion with the docs in a second card beside the list and with the docs under the list. An early drawing named each suggestion's kind with a word, such as "fn" or "struct".

## Decision

Completion is one card, with the selected item's docs under the list. Khakha said "I prefer B". A second card beside the list doesn't fit when the editor is split or the terminal sits beside it.

- Each row has an icon for its kind, the name, and on the right its type or the import Helm will add. Khakha said "Instead of this can we have icons?".
- The icons are gray and come from Tabler, the set the sidebar uses. There are ten: function, variable, field, struct, enum, trait, module, constant, keyword and snippet.
- The letters the user has typed are blue. The names line up with the text being typed.

The hover card has the same look as the error card in [ADR 0039](0039-errors-at-line-end-and-a-problems-tab.md). It shows the signature, the docs and a way to go to the definition.

When a name also has an error, one card shows the error first and the type below it, so two cards never open at once.

Khakha approved the icons, the hover card and the shared card with "Yes to all".

## Consequences

- LS-3 and LS-4 stay as they are. The PRD doesn't change.
- LSP has more than ten completion kinds, so the task maps each one to the nearest icon.
- The card has room for the first line of the docs only. How the user reads the rest is open.
- An icon has no text for VoiceOver to read, so it needs a label when that work comes.
- The list updates on every keystroke, so `helm-ui` lays out only the visible rows, and the requests run off the UI thread (NF-9).
- Tabler icons are MIT licensed. The task that ships them adds the notice.
- How the hover card opens from the keyboard is open, as it is for the error card.

## Sources

- The design thread with Khakha, 22 December 2026.
- [prd.md](../prd.md), LS-3, LS-4 and NF-9.
- [Tabler Icons](https://tabler.io/icons), for the icon set.
