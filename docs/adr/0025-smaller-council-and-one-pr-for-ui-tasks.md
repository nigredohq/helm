# 0025. A smaller council, and one PR for tasks above helm-editor

- Status: Accepted
- Date: 2026-12-17
- Decided by: Khakha

## Context

[0012](0012-council-review.md) gives every spec PR and implementation PR three reviewers, and an implementation PR goes round until all three are satisfied. Since [0020](0020-spec-first-working-model.md) Khakha writes the specs, so a council on a spec PR reviews his own call. Two PRs (#38, #49) merged before their councils finished, which made T-111 and T-117.

[0011](0011-spec-pr-then-implementation-pr.md) gives every task two PRs. Phase 2's tasks after T-201 and T-202 touch only `helm-ui` and `helm`, where a bug can't corrupt a buffer and every test runs in CI.

## Decision

Khakha approved the simplification audit's findings with "All the points sounds cool to me".

Council:

- A spec PR gets no council. Khakha reviews it.
- An implementation PR gets the full council of three when it changes `helm-text`, threading or worker code, `unsafe`, or the public interface of a crate below `helm-ui`. Every other implementation PR gets one reviewer, from any council seat.
- At most two rounds. Findings still open after round two go to Khakha, who decides.

One PR:

- A task that changes no crate below `helm-ui` (only `helm-ui` and `helm`, plus new benchmark files) is one draft PR. Its first commit is the spec: the task file's answers, the interface with `todo!()` bodies and the acceptance tests marked `#[ignore]`. Khakha approves that commit in the PR before implementation starts.
- After the spec commit, the only change to the spec's test files is deleting `#[ignore]` lines, as before. The reviewer checks it with `git diff <spec commit> HEAD -- crates/*/tests`.
- Tasks that change `helm-text`, `helm-editor`, a service crate or a protected file other than adding one keep the two PRs of 0011.

## Consequences

- Most Phase 2 PRs get one review instead of three, and Phase 2's UI tasks need half as many PRs.
- A UI bug that one reviewer misses can merge. Khakha still reviews every diff.
- The protected-paths check can't see the spec commit inside one PR, because new test files count as added. The `git diff` above is the check, done by the reviewer.

## Sources

- The simplification audit (findings 3 and 8), 17 December 2026.
- Supersedes parts of [0011](0011-spec-pr-then-implementation-pr.md) and [0012](0012-council-review.md).
