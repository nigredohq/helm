# Helm: claude.ai project export

This zip holds the whole Helm discussion from the claude.ai project, exported on 2026-12-07 for use in Claude Code and T3 Code. Start with [INDEX.md](INDEX.md).

## What's in it

- 15 thread transcripts (`threads/`), one Markdown file each, with every question, answer and output in order.
- The full project chat (`project-chat/project-chat.md`).
- All project files: research, PRD, plan, techniques, two Excalidraw diagrams, and the 11 orchestrator prompts (`files/`).
- The 4 published artifacts as Markdown (`artifacts/`).
- The 11 uploaded screenshots as PNG (`uploads/`).
- What could be read of the project settings (`project-settings.md`).

## How to use it

1. Unzip it somewhere outside the repo, or into the repo as a folder that isn't `docs/` (AGENTS.md treats `docs/` as protected).
2. Point the agent at `INDEX.md` first. It has the thread summaries, the decisions, the open questions and the state as of the last activity.
3. The repo's own `docs/plan.md`, `docs/prd.md` and `AGENTS.md` are the source of truth. Where this export and the repo disagree, the repo is newer.

## Limits

- Hidden system prompts are not included, only what was visible in the project.
- The three Claude Docs exported without their embedded diagrams. The same diagrams are in `files/diagrams/`.
- The blog post was an HTML page. It's saved as Markdown with its two figures described and their data kept.
- Screenshots are matched to messages by upload time, so each mapping is marked "likely".
