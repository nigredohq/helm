# Orchestrator reply: PR #51 ready, PR #50's bench failure, and the four open items

Paste everything below the line into the T3 Code orchestrator thread. It continues t3code-orchestrator-t112-impl-t115-parallel.md and t3code-orchestrator-after-pr49.md.

What I checked (29 November 2026, 22:05 IST):

- **PR #50's text shard log** (job 141390796003 in run 46277110541) has every round's criterion estimate. Base round 1 was fast. Base rounds 2 and 3 match head's three rounds:

  | Benchmark | Base r1 | Base r2 | Base r3 | Head r1 | Head r2 | Head r3 |
  | --- | ---: | ---: | ---: | ---: | ---: | ---: |
  | `text/insert_middle_10mb` | 2.81 µs | 3.11 µs | 3.07 µs | 3.05 µs | 3.08 µs | 3.06 µs |
  | `text/byte_to_line_10mb` | 85.68 µs | 96.77 µs | 91.99 µs | 94.52 µs | 94.09 µs | 93.45 µs |
  | `text/utf16_to_byte_10mb` | 304.35 µs | 320.94 µs | 318.33 µs | 323.51 µs | 319.34 µs | 319.20 µs |

  These are criterion's middle estimates as the log prints them. bench-compare takes the fastest of the three medians on each side, so base round 1 alone set the base number. Base and head are the same Rust source (the diff is one line of README.md and one of docs/plan.md). So the runner ran faster during base round 1, and that one round made the 9 to 10% gap. This is my reading of the log. Nothing was rerun.
- **PR #51 ran the same base (bc495ec) on another runner at the same time.** There, `text/byte_to_line_10mb` measured 154.08 µs on base and 156.31 µs on head (+1.45%, ok). That is 1.8 times PR #50's base number for the same code, which matches the runner spread PR #42 saw.
- **PR #51** passes every check at ba1888c, including bench and protected-paths. It needs no label.
- **docs/plan.md line 92** still reads "Status, 28 November 2026: Phase 1's code is complete, with every task listed under "First tasks" merged except T-112, a planned follow-up." PR #50 doesn't change it.

My recommendations:

1. **Merge PR #51 now.**
2. **PR #50: extend the grant to line 92, and let that commit's CI run be the rerun.** The new commit reruns every job, so nobody needs an empty commit or a manual rerun. If the bench passes, add the label and merge. If it fails again on the same three benchmarks, merge it anyway. The per-round numbers above are the controlled comparison the plan asks for, and the PR can't change performance. The PR description records them either way.
3. **One thing for later:** the gate takes the fastest of three medians, so one fast base round can fail a PR that changed nothing. That is a weakness in bench-compare's rule, and bench-compare is protected. I'd make it a task proposal, not a change now.

---

1. **PR #51 (baseline refresh):** Khakha merges it. Nothing for you to do.

2. **PR #50 (T-112 in plan.md and README):** Give its thread this grant, quoted, and the instructions after it.

   "Grant from Khakha, 29 November 2026, extending the T-112 docs grant: in docs/plan.md, replace the Roadmap status line 'Status, 28 November 2026: Phase 1's code is complete, with every task listed under "First tasks" merged except T-112, a planned follow-up.' with 'Status, 29 November 2026: Phase 1's code is complete, with every task listed under "First tasks" merged.' Change nothing else."

   Make the change in its own commit and push it. Quote the grant in the PR's "Grants" section. Add a "Benchmarks" section with this finding: the first run (46277110541) failed text/byte_to_line_10mb, text/insert_middle_10mb and text/utf16_to_byte_10mb. Base and head were the same Rust source. The text shard's log shows base round 1 faster than base rounds 2 and 3, and those two match all three head rounds. Paste the per-round table from the log and cite the job. Then report the new commit's bench result from its run.
   - If the bench passes, mark the PR ready and tell me. Khakha adds approved-protected and merges.
   - If it fails again, mark it ready anyway. Say in the description that it changes no code, give both runs' per-round numbers, and tell me. Khakha decides whether to merge it with the bench check failing.
   - Don't rerun jobs by hand, push an empty commit, or close and reopen the PR.

3. **Thread F (T-115) part 2.** Run it in Cursor with Claude Opus 5.5. Claude Code hit its weekly limit today.
   - Answers from Khakha to Thread F's five questions: [Khakha fills these in].
   - The di_paren_no_pair_10mb benchmark: [Khakha picks one of Thread F's options, and pastes its exact diff as the grant]. Khakha's rule for the choice: the benchmark must still measure its worst case, a bracket object that finds no pair inside the 1 MiB window in either direction, and its name must still say that.
   - Then give Thread F part 2 of its brief with the answers and the granted diff quoted. Full council, then wait for merge.

4. **T-117 (findings from T-112's council).** Khakha's choice of findings: [Khakha fills in, for example "1 and 2" or "1, 2 and 3"]. Write tasks/117-t112-council-fixes.md on the T-114 pattern, with the task file and the fix in one PR. It joins the helm-editor chain after T-115, before the T-113 spec. It touches helm-editor only. Changing any existing test assertion needs a grant that names it. Full council.

5. **PR #49's description.** Yes. Replace only its "Council review: None yet" section with the council table: each delegate's scores, verdict and findings, a note that the council ran after the merge, and which findings went to T-117. Change no other section. Editing a merged PR's description triggers no CI and changes no file.

6. **Unchanged.** The T-113 spec waits for T-115 and T-117 to merge. Phase 2 waits for Khakha's ruling on Phase 1's gate. Threads V, C and D3 and Stream P go on as before.
