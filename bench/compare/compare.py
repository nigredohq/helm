#!/usr/bin/env python3
"""Compare Helm, VS Code and Zed on one Mac.

Run it through ./run.sh, which builds the window helper and Helm first.

  compare.py run [--runs N] [--editors helm,vscode,zed] [--out FILE]
  compare.py render FILE [--update-readme]

`run` measures every editor and writes one JSON file to results/. `render`
prints the Markdown table for a results file. With --update-readme it writes
the table between the bench-compare markers in the top-level README.md, and
refuses while Helm's column has no measured number.
"""

import argparse
import datetime
import json
import os
import plistlib
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
WORK = HERE / ".work"
WINWATCH = WORK / "winwatch"
README = REPO / "README.md"
START_MARK = "<!-- bench-compare:start -->"
END_MARK = "<!-- bench-compare:end -->"

VSCODE_APP = Path("/Applications/Visual Studio Code.app")
ZED_APP = Path("/Applications/Zed.app")
HELM_BIN = REPO / "target" / "release" / "helm"

SETTLE_SECONDS = 5.0  # wait after the window (or the file's title) before reading memory
LAUNCH_TIMEOUT = 60.0

FIXTURES = {
    # Same shape as T-202's fixture: 10,000 LF lines of Rust-like ASCII, about
    # 51 bytes each, with a line of 中文 and a line with 😀 every 100 lines.
    "10k_lines": "fixture_10k_lines.rs",
    # 10 MiB of the same kind of text, about 205,000 lines.
    "10mb": "fixture_10mb.rs",
}

METRICS = [
    ("launch_to_window_ms", "Launch to first window", "ms",
     "Wall time from starting the process to its first on-screen window of at least 100 x 100 points, checked every 1 ms."),
    ("idle_memory_mib", "Memory after launch, no file", "MiB",
     "phys_footprint summed over the editor's whole process tree, 5 s after the first window."),
    ("open_10k_lines_ms", "Launch and open a 10k-line file", "ms",
     "Wall time from starting the process with the file as its argument to a window title that names the file. "
     "An editor that names the file in its first window's title scores the same as its launch time, "
     "even if the text is drawn later."),
    ("memory_10k_lines_mib", "Memory with the 10k-line file open", "MiB",
     "phys_footprint summed over the process tree, 5 s after the title names the file."),
    ("open_10mb_ms", "Launch and open a 10 MiB file", "ms",
     "As for the 10k-line file, with the 10 MiB file."),
    ("memory_10mb_mib", "Memory with the 10 MiB file open", "MiB",
     "As for the 10k-line file, with the 10 MiB file."),
]


# ---------------------------------------------------------------- fixtures

def fixture_line(i: int) -> str:
    if i % 100 == 50:
        return f"    // 中文 注释 line {i}\n"
    if i % 100 == 99:
        return f"    let face_{i} = \"😀 smile\"; // emoji\n"
    return f"    let value_{i:06} = compute(value_{max(i - 1, 0):06}, {i % 97});\n"


def make_fixtures(directory: Path) -> dict:
    directory.mkdir(parents=True, exist_ok=True)
    paths = {}
    small = directory / FIXTURES["10k_lines"]
    small.write_text("".join(fixture_line(i) for i in range(10_000)), encoding="utf-8")
    paths["10k_lines"] = small
    big = directory / FIXTURES["10mb"]
    target = 10 * 1024 * 1024
    parts, size, i = [], 0, 0
    while True:
        line = fixture_line(i)
        n = len(line.encode("utf-8"))
        if size + n > target:
            break
        parts.append(line)
        size += n
        i += 1
    big.write_text("".join(parts), encoding="utf-8")
    paths["10mb"] = big
    return paths


# ---------------------------------------------------------------- processes

def process_tree(root: int) -> list:
    out = subprocess.run(["ps", "-A", "-o", "pid=,ppid="], capture_output=True, text=True).stdout
    children = {}
    for line in out.splitlines():
        parts = line.split()
        if len(parts) == 2:
            children.setdefault(int(parts[1]), []).append(int(parts[0]))
    tree, stack = [root], [root]
    while stack:
        for child in children.get(stack.pop(), []):
            if child not in tree:
                tree.append(child)
                stack.append(child)
    return tree


def footprint_mib(pids: list) -> float:
    """Sum of phys_footprint over the given processes, in MiB."""
    total = 0
    for pid in pids:
        out = subprocess.run(["footprint", "-f", "bytes", "--noCategories", str(pid)],
                             capture_output=True, text=True).stdout
        for line in out.splitlines():
            line = line.strip()
            if line.startswith("phys_footprint:"):
                total += int(line.split()[1])
                break
    return total / (1024 * 1024)


def alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
        return True
    except OSError:
        return False


def quit_tree(root: int) -> None:
    pids = process_tree(root)
    for sig in (signal.SIGTERM, signal.SIGKILL):
        for pid in pids:
            try:
                os.kill(pid, sig)
            except OSError:
                pass
        deadline = time.time() + 5
        while time.time() < deadline and any(alive(p) for p in pids):
            time.sleep(0.05)
        if not any(alive(p) for p in pids):
            break
    time.sleep(1.0)  # let the window server and disk settle before the next launch


def winwatch(cmd: list, title=None) -> dict:
    args = [str(WINWATCH), "launch", "--timeout", str(LAUNCH_TIMEOUT)]
    if title:
        args += ["--title", title]
    out = subprocess.run(args + ["--"] + cmd, capture_output=True, text=True, check=True).stdout
    return json.loads(out.strip().splitlines()[-1])


# ---------------------------------------------------------------- editors

class Editor:
    key = ""
    name = ""

    def available(self) -> str:
        """Empty when the editor can run, else the reason it can't."""
        return ""

    def version(self) -> str:
        return ""

    def prime(self, state: Path) -> None:
        """Create the editor's fresh config once, so measured launches aren't first runs."""

    def command(self, state: Path, file=None) -> list:
        raise NotImplementedError


class VSCode(Editor):
    key, name = "vscode", "VS Code"
    binary = VSCODE_APP / "Contents" / "MacOS" / "Code"

    def available(self):
        return "" if self.binary.exists() else f"{VSCODE_APP} not found"

    def version(self):
        product = json.loads((VSCODE_APP / "Contents/Resources/app/product.json").read_text())
        return f"{product['version']} ({product['commit'][:7]})"

    def command(self, state, file=None):
        cmd = [str(self.binary), "--disable-extensions", "--user-data-dir", str(state / "ud"),
               "--extensions-dir", str(state / "ext"), "--skip-welcome", "--skip-release-notes",
               "--disable-workspace-trust", "--new-window"]
        return cmd + ([str(file)] if file else [])


class Zed(Editor):
    key, name = "zed", "Zed"
    binary = ZED_APP / "Contents" / "MacOS" / "zed"

    def available(self):
        return "" if self.binary.exists() else f"{ZED_APP} not found"

    def version(self):
        with open(ZED_APP / "Contents" / "Info.plist", "rb") as f:
            return plistlib.load(f)["CFBundleShortVersionString"]

    def command(self, state, file=None):
        # --user-data-dir also moves Zed's config directory, so the user's own
        # settings, themes and extensions are not loaded.
        return [str(self.binary), "--user-data-dir", str(state / "ud")] + ([str(file)] if file else [])


class Helm(Editor):
    key, name = "helm", "Helm"

    def available(self):
        return "" if HELM_BIN.exists() else f"{HELM_BIN} not found; run ./run.sh, which builds it"

    def version(self):
        sha = subprocess.run(["git", "rev-parse", "--short=7", "HEAD"], cwd=REPO,
                             capture_output=True, text=True).stdout.strip()
        dirty = subprocess.run(["git", "status", "--porcelain", "--untracked-files=no"], cwd=REPO,
                               capture_output=True, text=True).stdout.strip()
        return f"{sha}{' (uncommitted changes)' if dirty else ''}"

    def command(self, state, file=None):
        return [str(HELM_BIN)] + ([str(file)] if file else [])


EDITORS = {e.key: e for e in (Helm(), VSCode(), Zed())}


# ---------------------------------------------------------------- measuring

def prime(editor: Editor, template: Path) -> None:
    """Launch once with no file and quit, so the template holds a used, default config."""
    shutil.rmtree(template, ignore_errors=True)
    template.mkdir(parents=True)
    r = winwatch(editor.command(template))
    time.sleep(SETTLE_SECONDS)
    quit_tree(r["pid"])


def one_launch(editor: Editor, template: Path, scratch: Path, file=None) -> dict:
    """One measured launch from a fresh copy of the primed config."""
    state = scratch / "s"
    shutil.rmtree(state, ignore_errors=True)
    # Skip sockets, which can't be copied, and Chromium's lock files, which
    # would point at the quit process from the priming launch.
    shutil.copytree(template, state, symlinks=True,
                    ignore=shutil.ignore_patterns("*.sock", "Singleton*"))
    r = winwatch(editor.command(state, file), title=file.name if file else None)
    try:
        if r.get("exited_without_window") or r.get("timed_out"):
            return r
        time.sleep(SETTLE_SECONDS)
        r["memory_mib"] = footprint_mib(process_tree(r["pid"]))
        return r
    finally:
        quit_tree(r["pid"])


def summarise(values: list) -> dict:
    return {"median": statistics.median(values), "min": min(values), "max": max(values),
            "runs": values}


def measure(editor: Editor, runs: int, fixtures: dict, scratch: Path) -> dict:
    reason = editor.available()
    if reason:
        return {"status": "unavailable", "reason": reason}

    # A probe launch with no config tells us whether the editor opens a window at all.
    # An installed editor that fails gets two more tries; Helm without a window is
    # expected until T-201 lands, and is reported as not built yet.
    for attempt in range(3):
        probe = winwatch(editor.command(scratch / f"p{attempt}"))
        quit_tree(probe["pid"])
        if "window_ms" in probe:
            break
    if probe.get("exited_without_window"):
        status = "not built yet" if editor.key == "helm" else "failed"
        return {"status": status,
                "reason": f"the process exited with status {probe.get('exit_status')} without opening a window"}
    if probe.get("timed_out"):
        return {"status": "failed", "reason": f"no window within {LAUNCH_TIMEOUT:.0f} s"}

    template = scratch / "t"
    prime(editor, template)
    # One discarded launch of each kind warms the disk cache.
    one_launch(editor, template, scratch)
    for path in fixtures.values():
        one_launch(editor, template, scratch, path)

    samples = {key: [] for key, *_ in METRICS}
    notes = []
    for i in range(runs):
        print(f"  {editor.name}: run {i + 1} of {runs}", file=sys.stderr)
        r = one_launch(editor, template, scratch)
        if "window_ms" in r:
            samples["launch_to_window_ms"].append(r["window_ms"])
            samples["idle_memory_mib"].append(r["memory_mib"])
        else:
            notes.append(f"run {i + 1}, no file: {r}")
        for fixture, open_key, mem_key in (("10k_lines", "open_10k_lines_ms", "memory_10k_lines_mib"),
                                           ("10mb", "open_10mb_ms", "memory_10mb_mib")):
            r = one_launch(editor, template, scratch, fixtures[fixture])
            if "title_ms" in r:
                samples[open_key].append(r["title_ms"])
                samples[mem_key].append(r["memory_mib"])
            else:
                notes.append(f"run {i + 1}, {fixture}: {r}")

    result = {"status": "measured", "metrics": {}, "notes": notes}
    for key, values in samples.items():
        if values:
            result["metrics"][key] = summarise(values)
    return result


def machine() -> dict:
    def sysctl(name):
        return subprocess.run(["sysctl", "-n", name], capture_output=True, text=True).stdout.strip()
    return {
        "chip": sysctl("machdep.cpu.brand_string"),
        "memory_gib": int(sysctl("hw.memsize")) // (1024 ** 3),
        "macos": subprocess.run(["sw_vers", "-productVersion"], capture_output=True, text=True).stdout.strip(),
    }


def cmd_run(args) -> None:
    perm = json.loads(subprocess.run([str(WINWATCH), "permission"], capture_output=True, text=True,
                                     check=True).stdout)
    if not perm["screen_recording"]:
        sys.exit("The terminal running this needs Screen Recording permission to read window titles.\n"
                 "Turn it on in System Settings > Privacy & Security > Screen & System Audio Recording,\n"
                 "then quit and reopen the terminal and run this again.")

    fixtures = make_fixtures(WORK / "fixtures")
    report = {
        "date": datetime.date.today().isoformat(),
        "machine": machine(),
        "runs": args.runs,
        "settle_seconds": SETTLE_SECONDS,
        "fixtures": {k: {"file": p.name, "bytes": p.stat().st_size,
                         "lines": p.read_text(encoding="utf-8").count("\n")} for k, p in fixtures.items()},
        "editors": {},
    }
    for key in args.editors.split(","):
        editor = EDITORS[key]
        print(f"{editor.name}", file=sys.stderr)
        # A short path under /tmp: VS Code puts a Unix socket in its user data
        # directory, and macOS limits socket paths to 103 characters. The
        # default temp directory is too long for it.
        with tempfile.TemporaryDirectory(prefix=f"bc-{key}-", dir="/tmp") as scratch:
            entry = {"name": editor.name, "version": editor.version() if not editor.available() else ""}
            entry.update(measure(editor, args.runs, fixtures, Path(scratch)))
        report["editors"][key] = entry

    out = Path(args.out) if args.out else HERE / "results" / f"{report['date']}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"wrote {out.relative_to(REPO) if out.is_relative_to(REPO) else out}", file=sys.stderr)
    print(render(report))


# ---------------------------------------------------------------- rendering

def cell(entry: dict, key: str, unit: str) -> str:
    if entry.get("status") != "measured":
        return entry.get("status", "not measured")
    m = entry["metrics"].get(key)
    if not m:
        return "failed, see the results file"
    return f"{m['median']:.0f} {unit} ({m['min']:.0f} to {m['max']:.0f})"


def render(report: dict) -> str:
    order = [k for k in ("helm", "vscode", "zed") if k in report["editors"]]
    eds = report["editors"]
    m = report["machine"]
    lines = [
        f"Measured on {report['date']} on an {m['chip']} with {m['memory_gib']} GB of memory, macOS {m['macos']}. "
        f"Each cell is the median of {report['runs']} warm launches, with the fastest and slowest run in brackets. "
        "Smaller is better.",
        "",
        "| Metric | " + " | ".join(f"{eds[k]['name']} {eds[k]['version']}".strip() for k in order) + " |",
        "| --- | " + " | ".join("---" for _ in order) + " |",
    ]
    for key, label, unit, _ in METRICS:
        lines.append(f"| {label} | " + " | ".join(cell(eds[k], key, unit) for k in order) + " |")
    lines += ["", "How each metric is measured:", ""]
    for _, label, _, how in METRICS:
        lines.append(f"- {label}: {how}")
    return "\n".join(lines)


def cmd_render(args) -> None:
    report = json.loads(Path(args.file).read_text(encoding="utf-8"))
    table = render(report)
    if not args.update_readme:
        print(table)
        return
    helm = report["editors"].get("helm", {})
    if helm.get("status") != "measured" or not helm.get("metrics"):
        sys.exit("Helm has no measured number in this file, so the README keeps its note. "
                 f"Helm's status: {helm.get('status', 'not run')}.")
    text = README.read_text(encoding="utf-8")
    start, end = text.index(START_MARK) + len(START_MARK), text.index(END_MARK)
    README.write_text(text[:start] + "\n" + table + "\n" + text[end:], encoding="utf-8")
    print(f"updated {README.relative_to(REPO)}", file=sys.stderr)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    run = sub.add_parser("run", help="measure the editors and write a results file")
    run.add_argument("--runs", type=int, default=7)
    run.add_argument("--editors", default="helm,vscode,zed")
    run.add_argument("--out")
    run.set_defaults(func=cmd_run)
    rend = sub.add_parser("render", help="print a results file as a Markdown table")
    rend.add_argument("file")
    rend.add_argument("--update-readme", action="store_true")
    rend.set_defaults(func=cmd_render)
    args = parser.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
