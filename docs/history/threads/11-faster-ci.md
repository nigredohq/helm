# Faster CI

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJh8TxH5zeDqpS4PzHEQDwG5B
- Started: 2026-11-09 13:31 UTC · Last activity: 2026-11-09 17:21 UTC · Resolved
- Outputs: PR #35 "shard the bench job" (https://github.com/shubhook/helm/pull/35), merged

---

### Khakha · 2026-11-09 13:31 UTC

How can we make CI faster?

### Claude · 2026-11-09 13:31 UTC

I'll pull timings from recent CI runs first to see which jobs and steps take the longest.

### Claude · progress (final state) · 2026-11-09 13:35 UTC

Speeding up CI
- ✓ Read the workflows and recent run timings
- ✓ Find where the time goes
- ✓ Write up changes with expected effect
- ✓ Open a draft PR for the safe changes

### Claude · 2026-11-09 13:35 UTC

Almost all of the CI time on a PR is the bench job. On the latest PR run (#33, which only changed the README), CI took 16 min 42 s. The "Run benchmarks" step alone took 15 min 24 s. Both test jobs and cargo-deny were done in under 2 min. Each of the 10 benchmarks costs about 15 s and runs 6 times (3 rounds each of base and head). That works out to about 2.5 min per pass, and each new benchmark a task adds puts about 90 s more on every PR.

**Draft PR: [#35](https://github.com/shubhook/helm/pull/35).** It splits the bench targets across up to 8 parallel runners. Each benchmark still runs base and head alternately on one machine, with the same flags and rounds as before. A final job, still named `bench`, merges the results and runs `bench-compare` against `budgets.toml` as it does now. If any shard fails or is skipped, that job fails, so the gate can't pass by accident. My estimate is that the bench check drops from about 16.5 min to about 7 min. I haven't measured that yet. The repo is public, so the extra runners are free. I tested merging the results and the compare step locally, but not on Actions. **It needs your `approved-protected` label** because it changes `.github/**`. CI on it will show whether the new setup works.

Two more changes would also cut time, but each makes the gate looser, so they're your call. I haven't made either.
- **Skip the bench run when a PR doesn't touch `crates/`, `Cargo.*`, `rust-toolchain.toml` or `ci.yml`.** The base and head binaries would be identical in that case. PR #33 would have finished in about 2 min instead of 17. `docs/plan.md` says CI runs the benches on every PR, though.
- **Go from 3 rounds to 2.** That saves about a third of the bench time. On #33, every benchmark's change was within ±1.1% against a 5% budget, so noise is small today. That is one run, not a noise study.

### Claude · 2026-11-09 17:20 UTC (edited 17:21)

[#35](https://github.com/shubhook/helm/pull/35) is green, and CI on it took 6 min 1 s from start to finish. The run before it took 16 min 42 s. The slowest shard was `text` at 5 min 28 s, and the final `bench` compare took 19 s. Since you added the label, protected-paths passes too. ~~All that's left is the merge.~~ [Edit: merged.]
