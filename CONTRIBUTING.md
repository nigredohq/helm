# Contributing to Helm

Helm has one maintainer, Khakha, who writes the task specs, makes the design calls and reviews every PR. Coding agents write most of the code. The same rules apply to people and to agents. Everyone who takes part follows the [code of conduct](CODE_OF_CONDUCT.md).

## Before you start

- Read [AGENTS.md](AGENTS.md). It has the crate map, the rules and the commands CI runs.
- Read [ARCHITECTURE.md](ARCHITECTURE.md) for how the crates fit together, and [ROADMAP.md](ROADMAP.md) for what's in progress.
- Read the [PRD](docs/prd.md) for what v1 must do and the [plan](docs/plan.md) for how it gets built. Neither changes without Khakha. The reasons behind each decision are in [docs/adr/](docs/adr/README.md).
- Work starts from a task file in [tasks/](tasks/) that Khakha wrote or approved. For something that has no task yet, open an issue with the "Task proposal" form. Khakha decides whether it becomes a task and writes the spec. No code starts from an issue.

## How a task goes

```mermaid
flowchart TB
    spec["Khakha writes the task file in tasks/"] --> specpr["Spec PR: task file, interface with todo!() bodies,<br/>acceptance tests marked #[ignore]"]
    specpr --> approve{"Khakha approves<br/>and merges"}
    approve --> plan["Implementer posts a plan:<br/>files, interface changes, tests, risks"]
    plan --> go{"Khakha's go-ahead"}
    go --> impl["Implementation PR, draft:<br/>fills the stubs, deletes the #[ignore] lines"]
    impl --> ci["CI: fmt, clippy, tests on macOS and Linux,<br/>cargo-deny, protected paths, speed gate"]
    ci --> council["Council review: three agents for core changes,<br/>one otherwise, at most two rounds"]
    council --> review{"Khakha reviews<br/>the diff and merges"}
    impl -. "spec unclear" .-> ask["Stop and ask Khakha,<br/>with options and a recommendation"]
    ask -. "answer, recorded as an ADR" .-> impl
```

## Making a change

1. Branch from `main`. Touch only the crates the task file names.
2. Post your plan on the task's issue or PR before writing code, and wait for Khakha's go-ahead.
3. Don't edit the task's acceptance tests or any perf budget. If one looks wrong, say so in the PR description.
4. When the spec doesn't settle a case, stop and ask. Give the options and the one you'd pick.
5. Run every command in AGENTS.md: build, test, fmt, clippy with warnings as errors, `cargo deny` and `cargo test -p helm-bench -p helm-project --benches`.
6. Open a draft PR with the [PR template](.github/pull_request_template.md) filled in. Mark it ready once CI is green.
7. When Khakha makes a design call for your PR, add an ADR for it in `docs/adr/`, using the template in its README.

## What CI checks

- fmt, clippy and the tests on macOS and Linux.
- `cargo-deny` for licenses, advisories, bans and sources.
- The protected-paths check. A PR that changes a path in [.github/protected-paths.txt](.github/protected-paths.txt) fails until Khakha adds the `approved-protected` label. The paths include task files, docs, CI, existing acceptance tests, benchmarks and budgets.
- The speed gate. Each benchmark runs on the PR's base and head on one runner, and the PR fails if one gets more than its budget slower (5% by default).

## Rules that catch people out

- Copy no code from Zed's editor crates (GPL) or Helix (MPL-2.0). Depending on the `gpui` crate is fine, since it's Apache-2.0.
- For Vim behaviour, use the task file, Vim's `:help` and Vim 9.1 itself. Don't read another editor's Vim emulation.
- Name every outside source you followed in the PR description.
- Explain every new dependency in the PR description.
- Use `unsafe` only in a crate that [docs/unsafe.md](docs/unsafe.md) names (none yet). Put each block under a `// SAFETY:` comment that names the fact it relies on, and add the file to that inventory.
- If your change makes a measured number worse, name the number, before and after, and why in the PR. A change to a per-keystroke or per-frame path reports its benchmark numbers from before and after, and does no disk or network I/O and no whole-document work on the UI thread.
- Before writing something new to Helm from scratch, read how 2 or 3 open-source projects do it and log it in [docs/decisions.md](docs/decisions.md).
- In docs, cite code by path and symbol name, never by line number.
- Report benchmark numbers with where they came from. A number from your machine is labelled local and never stands in for a CI number.

## Reporting bugs

Use the "Bug report" issue form. Give the commit, the shortest way to reproduce the bug, and for a Vim bug what Vim 9.1 does with the same keys. Report security problems privately, as [SECURITY.md](SECURITY.md) says.

## Commits

Break this work down into incremental commits on top of each other. We don't want anything too small, but we don't want one mega commit either. We want to prioritize each commit shipping incremental work that is reviewable.

## Commit messages

One short subject line in the style of the history (`editor: group VS Code typing into undo steps`), an optional body, and a last line naming the task and PRD IDs:

```
editor: group VS Code typing into undo steps

Refs: T-112, ED-2, ED-4
```

## License

By contributing, you agree that your contribution is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), as the rest of Helm is.
