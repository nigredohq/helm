# Fast Rust editor research

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJh6Cm5h4FphipPLg7k6SDVeb
- Started: 2026-10-13 05:15 UTC · Last activity: 2026-10-13 05:20 UTC · Resolved
- Outputs: artifact "Helm: making a fast, light Rust editor" (https://claude.ai/code/artifact/770f6871-5b61-4f26-8792-053363292830), saved in `../artifacts/`

---

### Khakha · 2026-10-13 05:15 UTC

I have been fed up with vs-code its slow bulky, and is not actually great for agentic coding, even tho we have cursor but it's still a vs-code fork and has all those bottlenecks as vs-code.

So i want to Re-write own editor in Rust with inital support to TypeScript, JavaScript, Go and Rust.

I want these editor to be fast and less bulky, plus i wanna benchmark the agents via these project so this will be entirely built by them (i.e Claude Code, Codex, etc) and reviewed by me.

Research on how we can make it faster, and less bulkier.

### Claude · 2026-10-13 05:16 UTC

Looking at how Zed, Helix and Lapce get their speed and small footprint.

### Claude · progress (final state) · 2026-10-13 05:20 UTC

Researching how to make Helm fast and light
- ✓ Opened the doc outline
- ✓ Gathered sources on Zed, Helix, Lapce and VS Code
- ✓ Filled each section and drew the architecture

### Claude · 2026-10-13 05:20 UTC

Nothing needed from you. The research is in [Helm: making a fast, light Rust editor](https://claude.ai/code/artifact/770f6871-5b61-4f26-8792-053363292830). You can edit it inline or leave comments.

The main recommendations:
- Draw the UI natively on the GPU and reuse a toolkit (GPUI from Zed, or Floem from Lapce). Don't write your own.
- Store text in a rope with cheap snapshots. The UI thread only handles input, layout and paint, and everything else runs on workers against snapshots.
- Use tree-sitter for syntax and the official language servers for everything semantic. For TS and JS that's TypeScript 7, the native Go port released in July, so Helm needs no Node at all.
- Skip plugins in v1 and build the four languages in.
- Use the Agent Client Protocol for agents. Claude Code, Codex and Gemini CLI already speak it, and it gives you one log format for benchmarking them.
- Put numeric budgets for latency, frame time, startup and RAM in CI from day one.

The hard part is that the language servers, not the editor, set the memory floor. One user reported rust-analyzer using 12 to 16 GB on the Zed repo, and no editor design fixes that. Also, the editor comparisons I found are either old or vendor claims with no stated method, so Helm's own benchmarks will be the first data you can trust.
