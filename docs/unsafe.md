# unsafe inventory

AGENTS.md's "Speed, memory and safety" section sets the rule: `unsafe` appears only in the crates this file names, each block sits under a `// SAFETY:` comment that names the fact it relies on, and every file that contains `unsafe` is a row below.

## Crates allowed to use unsafe

None yet. Only Khakha adds a crate to this list, in a PR that quotes the decision. A crate that needs `unsafe` (a PTY in `helm-terminal`, say, or a platform call in `helm-ui`) asks for it in its task spec.

| Crate | Why it needs unsafe | Decided in |
| --- | --- | --- |

## Files that contain unsafe

None yet. Add a row in the PR that brings a file its first `unsafe` block, and remove the row in the PR that takes its last one out. Cite blocks by function or type name, never by line number.

| File | Functions or types with unsafe | What the SAFETY comments rely on |
| --- | --- | --- |

## Checking it

`cargo clippy --workspace --all-targets --locked -- -D warnings` is the gate, as for all code. To list every file that contains `unsafe` and compare it with the table above:

```sh
grep -rlw unsafe crates --include='*.rs'
```
