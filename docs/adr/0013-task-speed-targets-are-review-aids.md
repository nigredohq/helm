# 0013. A task's speed target is a review aid, not a gate

- Status: Accepted
- Date: 2026-11-09
- Decided by: Khakha

## Context

T-107's 1,000-cursor motions measured 674 µs and 834 µs per iteration with nothing in the docs saying what fast enough was. [0010](0010-benchmarks-compare-base-and-head.md) rules out fixed millisecond limits as a CI gate.

## Decision

- A task file may set a speed target, such as a criterion mean under 500 µs. CI doesn't gate it. The PR reports its CI criterion means against the target, and Khakha decides what a miss means.
- T-107's 1,000-cursor benchmarks have a 500 µs target, on `ubuntu-latest`, criterion mean, aiming for about 275 µs. 500 µs is 5% of NF-1's 5 ms keypress budget per motion pair.
- `TextBuffer::chunk_at` was granted in `helm-text`. It returns the rope chunk holding a byte offset, so a motion reads the text chunk by chunk instead of slicing it.

## Consequences

- `budgets.toml`'s relative budgets stay the only speed gate.
- A target that should fail CI needs Khakha to change the "Perf hardware" decision in `docs/plan.md`.

## Sources

- `docs/plan.md`, "Speed".
- [Thread 12](../history/threads/12-set-ci-time-limit-for-1000-cursor-benchmarks.md).
