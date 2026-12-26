# 0048. Vim mode is a setting

- Status: Accepted
- Date: 2026-12-25
- Decided by: Khakha

## Context

T-211 puts Vim in the window. Its spec had no settings file to use, so it proposed a `--keymap` flag and the key `cmd-k cmd-v` as a toggle, and asked Khakha which key to use. ED-6 already asks for the switch in settings.

## Decision

Khakha said "It should be an option in the settings to toggle Vim mode."

- T-211 brings the settings file with one setting, `vim_mode`, which is off by default. There is no toggle key and no flag.
- The change applies to the open window without a restart.

Khakha left the details with "Take your judgment for the next questions." Claude Code chose these:

- The file is `~/.config/helm/settings.toml`, or in `$XDG_CONFIG_HOME/helm` if that is set.
- Helm reads the file at launch, when its window becomes active, and after each of its own saves. It doesn't watch the file.
- `helm` finds the file and parses it, and `helm-ui` decides when to read it. On 26 December 2026 the `bench` check failed because `helm-ui` had the `toml` dependency. Khakha left the fix to Claude Code with "Do what your judgement tells is the correct thing".

## Consequences

- Part of ST-1 comes in Phase 2. Later tasks add their settings to the same file.
- A change made in another app while Helm's window is active applies when the user next comes back to the window.
- The setup page (ADR 0036) can write `vim_mode`. The palette command it needs for the keys is still open.
- Kubernetes' Helm also uses a `helm` configuration directory on some systems. It has no `settings.toml`, so the two don't collide.

## Sources

- The overnight thread with Khakha, 25 December 2026.
- [prd.md](../prd.md), ED-6 and ST-1, and [T-211](../../tasks/211-vim-in-window.md).
