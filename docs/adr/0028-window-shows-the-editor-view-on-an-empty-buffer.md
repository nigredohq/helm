# 0028. The window shows the editor view on an empty buffer until files load

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

T-204 builds the editor view, and T-207 is the first task that loads a file into the window. T-204's spec doesn't say what the window draws in between. If only tests used the view, the shipped build would hold dead code, which clippy rejects.

## Decision

Asked what the window should draw until T-207, Khakha picked "View on an empty buffer". The option read: "The window shows the editor view with an empty buffer and one cursor. The view is live code, and T-205 can type into it. The helm crate doesn't change."

Rejected: keeping the window empty and compiling the view only for tests until T-205.

## Consequences

- The first frame now lays out one line and draws a cursor, so it is part of what NF-3's startup time measures.
- T-205 connects keys to a view that is already in the window.

## Sources

- Khakha's answers to the T-204 plan, 22 December 2026, recorded in [tasks/204-editor-view.md](../../tasks/204-editor-view.md).
