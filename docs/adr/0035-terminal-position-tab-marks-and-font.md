# 0035. The terminal sits below or beside the editor, and its tabs mark results with color

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

TG-1 asks for an integrated terminal with tabs and doesn't say where it sits, how its tabs look or which font it uses. Khakha saw it drawn below the editor and beside it. An early drawing also wrote the word "failed" on a tab.

## Decision

The user chooses the position. Below the editor is the default. Khakha said "Option for both".

The editor dims while the terminal has the keyboard, the same way an inactive split pane does ([ADR 0033](0033-dim-the-inactive-split-pane.md)).

Tabs show results with color and no words. Khakha said "Make it color coded instead of writing it on the screen".

- A running command has a gray ring, a passed one a green dot and a failed one a small red cross. The cross differs in shape, so a failure doesn't depend on color alone.
- Opening the tab clears its mark.
- Helm loads a small shell script into the login shell to learn when a command starts and how it ends. A setting turns the script off, and the marks go with it.

The terminal has its own font setting in the settings file. With no value it uses the editor's font, which is Menlo today.

Khakha approved the defaults, the cross, the clearing and the script with "Yes to all, and add the terminal font setting", and Menlo as the fallback with "Yes".

## Consequences

- The PRD gains ST-5 (font), ST-6 (position) and ST-7 (tab marks and the script).
- Prompts that use special icons can show empty boxes until the user sets a font that has them.
- The script needs a version for each shell Helm supports. The task that builds it names the shells.
- Changing the position moves the panel without restarting its shells.
- Phase 6 builds the terminal, so its tasks can cite this ADR.

## Sources

- The design thread with Khakha, 22 December 2026.
- [prd.md](../prd.md), TG-1, TG-2 and ST-1.
