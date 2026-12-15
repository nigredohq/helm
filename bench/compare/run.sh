#!/bin/sh
# Measure Helm, VS Code and Zed (and RSCode, if installed) on this Mac and
# write bench/compare/results/<date>.json. METHOD.md says what it measures.
#
#   bench/compare/run.sh                    every editor: 5 runs of the 90 s scenarios, 7 of the file ones
#   bench/compare/run.sh --long-runs 7      more runs of the 90 s scenarios
#   bench/compare/run.sh --runs 9           more runs of the file scenarios
#   bench/compare/run.sh --editors helm     one editor
#   bench/compare/run.sh --update-readme    also rewrite the README table from the new file
#
# Quit VS Code, Zed and RSCode before running. Leave the Mac alone while it
# runs: every launch opens a window. A full run takes about 50 minutes.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)

[ "$(uname -s)" = Darwin ] || { echo "run.sh: macOS only" >&2; exit 1; }

update_readme=0
out=""
pass=""
while [ $# -gt 0 ]; do
    case "$1" in
        --update-readme) update_readme=1 ;;
        --out) out="$2"; pass="$pass --out $2"; shift ;;
        *) pass="$pass $1" ;;
    esac
    shift
done

for app in "Visual Studio Code" "Zed" "RSCode"; do
    if pgrep -f "/Applications/$app.app/Contents/MacOS/" >/dev/null; then
        echo "run.sh: $app is running. Quit it first, so its windows don't mix with the measured ones." >&2
        exit 1
    fi
done

mkdir -p "$here/.work"
swiftc -O "$here/winwatch.swift" -o "$here/.work/winwatch"
(cd "$repo" && cargo build --release --locked -p helm)

[ -n "$out" ] || out="$here/results/$(date +%Y-%m-%d).json"
# shellcheck disable=SC2086
python3 "$here/compare.py" run --out "$out" $pass

if [ "$update_readme" = 1 ]; then
    python3 "$here/compare.py" render "$out" --update-readme
fi
