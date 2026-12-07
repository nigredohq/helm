# Set CI time limit for 1,000-cursor benchmarks

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJhSYXUdqrvdavDnx7cTjFmNc
- Started: 2026-11-09 15:32 UTC · Last activity: 2026-11-26 05:08 UTC · Resolved
- Covers: the 500 µs target for T-107's cursor benchmarks (PR #34), and approval of `TextBuffer::chunk_at` in helm-text

---

### Khakha · 2026-11-09 15:32 UTC

What maximum time should "far under a millisecond" mean for each official 1,000-cursor motion-pair benchmark on CI? A concrete target will let us verify performance without relaxing it; evidence work will continue meanwhile.

### Claude · 2026-11-09 15:32 UTC

I'll read the plan, budgets and recent bench timings for the 1,000-cursor motion pairs first.

### Claude · progress (final state) · 2026-11-09 15:33 UTC

Recommend CI limits for 1,000-cursor benchmarks
- ✓ Read plan, PRD, budgets and bench code
- ✓ Gather measured CI times and variance
- ✓ Recommend per-benchmark limits

### Claude · 2026-11-09 15:33 UTC

**Recommendation: 500 µs per iteration for each benchmark, on `ubuntu-latest`, using criterion's mean.** One iteration is one motion pair, so that's 250 µs per motion. The current code doesn't meet it yet.

| Benchmark | Run 59 (bc1f015) | Run 61 (6c04bf4) | Limit |
| --- | ---: | ---: | ---: |
| `cursor/word_right_1000_cursors_10mb` | 1.243 ms | 674 µs | 500 µs |
| `cursor/down_up_1000_cursors_10mb` | 1.675 ms | 834 µs | 500 µs |

**How I got 500 µs**
- Nothing in the docs gives a number for a single motion, so the 500 µs is my choice. I sized it so one motion takes 5% of NF-1's 5 ms keypress budget. It also leaves a 2x gap below 1 ms, which is the least that "far under" can fairly mean.
- **Runner variance.** Both runs benchmarked the same base commit (fcdcfb1). On different runners, that identical code differed by up to 1.82x (`snapshots/snapshot_1024x_10mb`: 30.2 vs 16.6 µs). Several other benchmarks differed by 1.3x to 1.4x. The runners weren't uniformly faster or slower, since some benchmarks went up while others went down. That means dividing by a reference benchmark won't cancel the noise.
- To pass on a slow runner, the code needs to measure about 275 µs per pair on a typical one (500 ÷ 1.82). Today word_right is about 2.5x over that and down_up about 3x. My variance estimate comes from only two runners, so treat it as a lower bound.

**The conflict with the plan**
The "Perf hardware" decision in `docs/plan.md` says hosted runners are too noisy for fixed millisecond limits. T-107 also says "No absolute limit is gated". An agent can't change either one. A hard gate needs you to amend that decision, and the `budgets.toml` change needs the `approved-protected` label. Until then, the 500 µs limit can only be reported in the bench summary. It can't fail CI. The existing 5% relative budget stays as it is.

Run 62, on the newest commit (e8677e4), is still benchmarking. Its numbers will show whether the latest speedup closes any of the gap.

### Khakha · 2026-11-09 15:34 UTC

Tell me a number that I can tell the agent

### Claude · 2026-11-09 15:34 UTC

**500 µs.** Tell the agent: "Each of `cursor/word_right_1000_cursors_10mb` and `cursor/down_up_1000_cursors_10mb` must measure under 500 µs per iteration (criterion mean) on the CI `ubuntu-latest` bench job. Aim for about 275 µs, so a slow runner still passes."

The last CI run measured 674 µs and 834 µs, so the agent needs a speedup of roughly 2.5x to 3x.

### Khakha · 2026-11-09 15:34 UTC

T3code

### Claude · 2026-11-09 15:34 UTC

Here's a message you can paste to T3code for PR #34:

> On PR #34 (T-107), both `cursor/word_right_1000_cursors_10mb` and `cursor/down_up_1000_cursors_10mb` must come in under **500 µs per iteration** (criterion mean) in the CI bench job on `ubuntu-latest`. Aim for about 275 µs, because runner speed varies by up to 1.8x on the same code. The last run measured 674 µs and 834 µs. Don't change `budgets.toml`, the benchmarks or the acceptance tests to get there. Report the measured numbers in the PR description.

### Coordinator → Claude · 2026-11-09 16:17 UTC

Khakha pasted the T3code agent's proposal to add `TextBuffer::chunk_at` to helm-text, which needs a scope grant beyond T-107 (attached). Most likely they want your review. Should they approve it? Check the claims against the repo where you can, such as the slice cost and the one-read-per-move count. Say whether it is sound and whether an in-scope option was missed, and give a plain yes or no, plus a reply they can paste back to the agent.

_(Khakha's pasted proposal is in the project chat; see `../project-chat/project-chat.md`.)_

### Claude · 2026-11-09 16:18 UTC

**Yes, approve it, with two conditions.** The claims hold where I could check them.

**What I checked**
- `Buffer::slice` checks the range, builds a `RopeSlice` and copies it into a new `String` (`crates/helm-text/src/buffer.rs:171`). Both readers in `motion.rs` on the branch read text only through `slice`, inside their `fill()` functions. That matches the proposal.
- I timed 2,000 reads spread over the same 10 MB text in this Linux container. A `slice` cost 244 ns at 1 B, 342 ns at 32 B and 646 ns at 128 B, while ropey's `chunk_at_byte` cost 79 ns. The absolute numbers are from a noisy box with an unknown CPU, but the ratio of 3x or more supports the agent's point. At 2,000 moves, slicing alone is about 0.5 ms here, which is over budget before any other work.
- **No in-scope option was missed, as far as I can see.** helm-editor reaches text only through `TextBuffer`. The only calls that read text, `slice` and `line`, both allocate. So every read costs an allocation, and no change in motion code can avoid that.
- The design fits the "Text buffer" decision in `docs/plan.md`. It returns only `&str` and `usize`, and any rope or piece table can hand out its current chunk. `crates/helm-text/src` isn't a protected path, so no label is needed.

**Conditions**
1. Add a new test file in helm-text. It should check that chunks cover the text in order with no gaps, on char boundaries, for offsets from 0 to the length, and that `Snapshot` returns the same chunks as `Buffer`.
2. Add a new motion test file with texts of several KB. The existing motion tests use short texts that likely fit in one chunk, so they would miss a bug where a motion crosses into the next chunk. New test files don't need the label.

**Reply to paste:**
> Approved: add `TextBuffer::chunk_at` to helm-text as proposed, in PR #34 as its own commit. Conditions: (1) a new helm-text test file proving that chunks cover the text in order with no gaps, start and end on char boundaries, and come back the same from `Buffer` and `Snapshot`, for offsets from 0 to the length; (2) a new helm-editor test file running every motion on texts of several KB, so that motions cross chunk boundaries, and comparing against the `slice`-based behaviour. Don't edit the existing tests, the benchmarks or `budgets.toml`. In the PR description, note the helm-text scope grant and report the CI means for both cursor benchmarks against the 500 µs target.

### Khakha · 2026-11-26 05:08 UTC

In one line tell me what exactly are we building today?

### Claude · 2026-11-26 05:08 UTC

I don't know today's plan, because this thread ends on Nov 9 with T-107 (VS Code keymap and cursor motions, PR #34) needing `chunk_at` to get both 1,000-cursor benchmarks under 500 µs.

### Coordinator → Claude · 2026-11-26 05:08 UTC

Context for Khakha's question: as of today main is at fce6dd7, with T-101 to T-107 and T-110 merged. Today's plan, from the new orchestrator prompt, is to finish Phase 1 with Vim mode. That means the T-108 spec and implementation in helm-editor, then T-109. Running beside it are a README refresh, an early Phase 1 gate check, a draft Phase 2 task list, and a GPUI spike that never gets pushed. Please answer them in one line.

### Claude · 2026-11-26 05:08 UTC

Today we finish Phase 1 with Vim mode, the T-108 spec and implementation in helm-editor and then T-109, while a README refresh, an early Phase 1 gate check, a draft Phase 2 task list and a local-only GPUI spike run alongside.
