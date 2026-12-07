# 0008. The repository is public from the start

- Status: Accepted
- Date: 2026-10-13
- Decided by: Khakha

## Context

Nothing in v1 needs to stay private, and a public repo gets free GitHub-hosted CI minutes on macOS and Linux.

## Decision

`shubhook/helm` is public from its first commit.

## Consequences

- Every task file, PR, CI run and benchmark result is public.
- The repo needs the files a public project is expected to have: README, license, contributing guide, security policy and code of conduct.
- Agents never put private details, such as an email address, into commits, PRs or files.

## Sources

- `docs/plan.md`, Decisions table, "Repo visibility" row.
- [Thread 02](../history/threads/02-helm-implementation-plan.md).
