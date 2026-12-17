# 0021. gpui's non-permissive dependencies are allowed by name in deny.toml

- Status: Accepted. The `dwrote` and `libfuzzer-sys` exceptions are superseded by [0024](0024-deny-checks-only-macos-and-linux.md)
- Date: 2026-12-08 (first three crates), 2026-12-14 (three more)
- Decided by: Khakha

## Context

`deny.toml` allows permissive licenses only (NF-12). gpui 0.2.2, which T-201 adds to `helm-ui` on macOS only, pulls in six crates under other licenses:

| Crate | License | How it gets in |
| --- | --- | --- |
| cbindgen | MPL-2.0 | gpui's macOS build-dependency |
| option-ext | MPL-2.0 | dirs-sys, dirs and zed-font-kit |
| hexf-parse | CC0-1.0 | naga |
| dwrote | MPL-2.0 | zed-font-kit, on Windows |
| libfuzzer-sys | (MIT OR Apache-2.0) AND NCSA | rav1e, ravif and image |
| tiny-keccak | CC0-1.0 | const-random-macro, const-random, ahash and zed-xim (gpui's `x11` feature, which `test-support` turns on) |

The GPUI spike checked `aarch64-apple-darwin` only and found the first three. `deny.toml` names no `[graph] targets`, so cargo-deny also checks gpui's Windows and Linux dependencies. T-201's spec PR (#67) found the last three that way. None of the last three is in the macOS build.

## Decision

Allow each crate by name, with only its own license. The `allow` list doesn't change.

Khakha, 8 December 2026, on the first three:

> **Allow these crates by name.** Add an exception for just these crates to `deny.toml` in its own PR, which needs your grant. Using an MPL crate as an unchanged dependency doesn't copy MPL code into Helm's source. The rule is strict because you set it under NF-12 (license hygiene).

Khakha, 14 December 2026, on the last three:

> Okay then allow the three crates by name

## Consequences

- `cargo deny --all-features --locked check` passes with gpui 0.2.2 in the tree.
- `deny.toml` keeps checking every platform. Adding a `[graph] targets` list was the other option. It would have dropped dwrote and libfuzzer-sys, but not tiny-keccak, and Windows-only dependencies would no longer be checked.
- Until gpui is on main, cargo-deny warns `license-exception-not-encountered` for each of the six. Warnings don't fail the job.
- A newer gpui (0.3.0 is out) may change this list. Any new crate needs its own grant.

## Sources

- PR #65 (first three) and the PR that adds this record (last three).
- `tasks/201-gpui-window.md`, open question 1.
- PR #67, question B.
