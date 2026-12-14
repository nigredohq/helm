#!/bin/sh
# Measure Helm, VS Code and Zed on this Mac and write bench/compare/results/<date>.json.
#
#   bench/compare/run.sh                    all three editors, 7 runs each
#   bench/compare/run.sh --runs 9           more runs
#   bench/compare/run.sh --editors helm     one editor
#   bench/compare/run.sh --update-readme    also rewrite the README table from the new file
#
# Quit VS Code and Zed before running. Leave the Mac alone while it runs:
# every launch opens a window.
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

for app in "Visual Studio Code" "Zed"; do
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
