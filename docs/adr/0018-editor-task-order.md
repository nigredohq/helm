# 0018. Order of the remaining helm-editor tasks

- Status: Accepted
- Date: 2026-11-28, updated 2026-11-29
- Decided by: Khakha

## Context

T-112, T-113, T-114, T-115 and T-117 all change `helm-editor`. Two threads in one crate conflict, so they run one at a time.

## Decision

T-114, then T-112, then T-115, then T-117, then T-113.

- T-112 came before T-115 because it fixed every VS Code-mode undo, while T-115 fixes an edge case.
- T-117 holds the T-112 council findings Khakha picks, and goes after T-115.
- T-113 (`f`, `t`, `F`, `T`, `;`, `,`, `r`) waits for T-115 and T-117 to merge.

## Consequences

- T-114 and T-112 are merged. T-115 is PR #55. T-117 and T-113 have no spec yet.
- These run in `helm-editor` and can go alongside Phase 2's tasks in `helm-ui`.

## Sources

- [Project chat, 28 and 29 November 2026](../history/project-chat/project-chat.md).
- [Thread 15](../history/threads/15-write-next-parallel-orchestrator-prompt.md).
