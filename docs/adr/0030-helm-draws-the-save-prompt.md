# 0030. Helm draws the save prompt

- Status: Accepted
- Date: 2026-12-22
- Decided by: Khakha

## Context

T-207 asks before it discards a modified buffer. Its spec named a native macOS sheet with Save, Don't Save and Cancel. On 22 December 2026 Khakha designed Helm's windows on a design canvas, and that work included a save prompt in Helm's own style. The two disagreed, so the spec or the design had to change.

## Decision

`helm-ui` draws the prompt. Asked "Are you OK with changing the T-207 spec from a native macOS sheet to our save prompt?", Khakha answered "Yeah". Shown the new wording for the spec, with Return and Escape added, Khakha answered "Yep sounds fine".

- The window behind the prompt is dimmed and not blurred.
- The prompt is centered left to right on the whole window and sits a little above the middle.
- Cancel is on the left. Don't Save, in red text, and Save, the default, are on the right.
- Return saves and Escape cancels.
- Typing doesn't reach the editor while the prompt is open.

## Consequences

- The prompt matches the rest of the window in dark and light.
- `helm-ui` has to handle the keys and block typing, which a native sheet does for free.
- T-207's tests can drive the prompt with key presses, as they drive the editor.
- The prompt has no VoiceOver support, which a native sheet has built in. Khakha chose "VoiceOver as a later task". That fits v1's scope, which leaves out screen reader support ([ADR 0009](0009-v1-scope-and-non-goals.md)).

## Sources

- The design thread with Khakha, 22 December 2026.
- [T-207](../../tasks/207-open-edit-save.md), the Close rule.
