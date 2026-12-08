# Helm architecture diagrams

- Thread id: cmsg_01Ndp4Z52cV76CtZXxoRRnJhGdPqzG49LG2M3Rr8CDyJde
- Started: 2026-10-21 17:54 UTC · Last activity: 2026-10-21 17:58 UTC · Resolved
- Outputs: `helm-architecture.excalidraw`, `helm-system-design.excalidraw` (see `../files/diagrams/`)

---

### Khakha · 2026-10-21 17:54 UTC

Can you draw the system design and system architecture for Helm using Excalaidraw!

### Claude · 2026-10-21 17:54 UTC

I'll read the current code on main and the plan first, then draw the two diagrams.

### Claude · progress (final state) · 2026-10-21 17:58 UTC

Helm architecture diagrams
- ✓ Read the plan, PRD and what's on main
- ✓ Draw the system architecture (crate layers, built vs planned)
- ✓ Draw the system design (runtime: UI thread, workers, snapshots)
- ✓ Deliver the diagrams

### Claude · 2026-10-21 17:58 UTC

I drew both diagrams in Excalidraw. They're rendered above in this thread, and the editable files are attached.

- [helm-architecture.excalidraw](../files/diagrams/helm-architecture.excalidraw) shows the crate layers from the `helm` binary down to `helm-text`, the "no window below this line" boundary, and CI, helm-bench and AGENTS.md beside the stack.
- [helm-system-design.excalidraw](../files/diagrams/helm-system-design.excalidraw) shows runtime. A keypress goes through the keymap and a command to a BufferSet transaction on the UI thread. Snapshots go to worker threads, results come back tagged with a version, and language servers, the shell and ACP agents run as outside processes.

The colors follow main as of today. Green is built: helm-text (T-101 to T-104, T-110), selections and multi-cursor (T-105), the command registry and keymap engine (T-106), CI and benches. Yellow is in progress: T-107, whose tests are merged but whose code still has `todo!()` stubs. Grey dashed is planned: Vim, GPUI, and every service crate from Phase 3 onward.

To edit one, go to excalidraw.com, choose File > Open (or drag the file onto the page). I checked that both files are valid JSON with correctly linked labels, but I couldn't open them in excalidraw.com from here.
