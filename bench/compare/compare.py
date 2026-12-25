#!/usr/bin/env python3
"""Compare Helm with VS Code and Zed (and RSCode, if installed) on one Mac.

Run it through ./run.sh, which builds the window helper and Helm first.

  compare.py run [--runs N] [--long-runs N] [--editors helm,vscode,zed,rscode] [--out FILE]
  compare.py render FILE [--update-readme]

`run` measures every editor and writes one JSON file to results/. `render`
prints the Markdown tables for a results file. With --update-readme it writes
them between the bench-compare markers in the top-level README.md, and
refuses while Helm's column has no measured number.

METHOD.md says what each metric means and how it is measured.
"""

import argparse
import datetime
import json
import os
import platform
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
RSCODE_APP = Path("/Applications/RSCode.app")
HELM_BIN = REPO / "target" / "release" / "helm"

# The large folder: a pinned public repository, shallow-cloned to a short
# path. Short, because VS Code puts a Unix socket under its user data
# directory and macOS limits socket paths to 103 characters; the same /tmp/bc-*
# prefix keeps every path this script makes short.
FOLDER_REPO = "https://github.com/golang/go"
FOLDER_TAG = "go1.24.0"
FOLDER_DIR = Path("/tmp/bc-go1.24.0")

MEMORY_AFTER_S = 5.0     # memory reading, this long after the window or the file's title
LONG_OBSERVE_S = 90.0    # long scenarios watch the editor this long after launch
IDLE_FROM_S = 60.0       # idle CPU: from here to LONG_OBSERVE_S
READY_SLICE_S = 0.5      # ready: READY_SLICES slices of this length in a row,
READY_SLICES = 4         # each under READY_CPU_FRACTION of one core
READY_CPU_FRACTION = 0.10
READY_GIVE_UP_S = 180.0
LAUNCH_TIMEOUT_S = 60.0
QUIT_TIMEOUT_S = 30.0

# Settings written into every editor's fresh config: AI features, update checks
# and telemetry off, the same three things for each. Zed also runs with
# language servers off, to match VS Code with --disable-extensions, which has
# no language server for Rust or Go.
VSCODE_SETTINGS = {"chat.disableAIFeatures": True, "update.mode": "none",
                   "telemetry.telemetryLevel": "off"}
ZED_SETTINGS = {"disable_ai": True, "auto_update": False,
                "telemetry": {"diagnostics": False, "metrics": False},
                "enable_language_server": False, "auto_install_extensions": {"html": False}}

FIXTURES = {
    # Same shape as T-202's fixture: 10,000 LF lines of Rust-like ASCII, about
    # 51 bytes each, with a line of 中文 and a line with 😀 every 100 lines.
    "10k_lines": "fixture_10k_lines.rs",
    # 10 MiB of the same kind of text, about 211,000 lines.
    "10mb": "fixture_10mb.rs",
}

# The scenarios, in the order each round runs them. A long one watches the
# editor for 90 s; a short one stops once the editor is ready and its memory
# has been read.
SCENARIOS = [
    ("empty", "Launch with no file", True),
    ("10k_lines", "Open a 10k-line file", False),
    ("10mb", "Open a 10 MiB file", False),
    ("folder", f"Open a large folder ({FOLDER_TAG})", True),
]

# (key, scenario, label, unit, what it is). METHOD.md has the full definitions.
METRICS = [
    ("launch_to_window_ms", "empty", "Launch to first window", "ms", "first on-screen window"),
    ("ready_s", "empty", "Ready (CPU settled)", "s", "launch to the start of 2 s under 10% of a core"),
    ("cpu_until_ready_s", "empty", "CPU time until ready", "s", "CPU seconds of the tree at ready"),
    ("idle_memory_mib", "empty", "Memory 5 s after the window", "MiB", "footprint, all processes"),
    ("peak_footprint_mib", "empty", "Peak memory, footprint", "MiB", "largest tree footprint, launch to 90 s"),
    ("peak_rss_mib", "empty", "Peak memory, RSS", "MiB", "largest tree RSS, launch to 90 s"),
    ("footprint_90s_mib", "empty", "Memory at 90 s, footprint", "MiB", "tree footprint 90 s after launch"),
    ("idle_cpu_pct", "empty", "Idle CPU, 60 to 90 s", "%", "% of one core"),
    ("quit_s", "empty", "Quit", "s", "quit event until every process is gone"),
    ("open_10k_lines_ms", "10k_lines", "Launch and open a 10k-line file", "ms", "a window title names the file"),
    ("memory_10k_lines_mib", "10k_lines", "Memory with the 10k-line file open", "MiB", "footprint 5 s after the title"),
    ("open_10mb_ms", "10mb", "Launch and open a 10 MiB file", "ms", "a window title names the file"),
    ("memory_10mb_mib", "10mb", "Memory with the 10 MiB file open", "MiB", "footprint 5 s after the title"),
    ("folder_window_ms", "folder", "Window with the folder", "ms", "first on-screen window"),
    ("folder_ready_s", "folder", "Ready (CPU settled)", "s", "as above"),
    ("folder_cpu_until_ready_s", "folder", "CPU time until ready", "s", "as above"),
    ("folder_peak_footprint_mib", "folder", "Peak memory, footprint", "MiB", "launch to 90 s"),
    ("folder_peak_rss_mib", "folder", "Peak memory, RSS", "MiB", "launch to 90 s"),
    ("folder_footprint_90s_mib", "folder", "Memory at 90 s, footprint", "MiB", "as above"),
    ("folder_idle_cpu_pct", "folder", "Idle CPU, 60 to 90 s", "%", "% of one core"),
    ("folder_quit_s", "folder", "Quit", "s", "as above"),
]

# High variance: a metric is flagged when its spread (max - min) is more than
# SPREAD_FRACTION of its median and more than the unit's floor, or when its
# samples split into two groups (see bimodal()). The floor keeps tiny absolute
# spreads, such as 0.3 to 0.9 % idle CPU, from being flagged.
SPREAD_FRACTION = 0.25
SPREAD_FLOOR = {"ms": 25.0, "s": 0.10, "MiB": 10.0, "%": 1.0}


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


def fetch_folder() -> dict:
    """Shallow-clone the pinned repository once, and describe it."""
    def git(*a):
        return subprocess.run(["git", "-C", str(FOLDER_DIR), *a], capture_output=True, text=True)

    if git("describe", "--tags", "--exact-match").stdout.strip() != FOLDER_TAG:
        shutil.rmtree(FOLDER_DIR, ignore_errors=True)
        print(f"cloning {FOLDER_REPO} at {FOLDER_TAG} to {FOLDER_DIR}", file=sys.stderr)
        subprocess.run(["git", "clone", "--quiet", "--depth", "1", "--branch", FOLDER_TAG,
                        FOLDER_REPO, str(FOLDER_DIR)], check=True)
    if git("status", "--porcelain").stdout.strip():
        sys.exit(f"{FOLDER_DIR} has local changes. Delete it and run again.")
    files = sum(len(names) for root, _, names in os.walk(FOLDER_DIR)
                if ".git" not in Path(root).relative_to(FOLDER_DIR).parts)
    return {"repo": FOLDER_REPO, "tag": FOLDER_TAG, "commit": git("rev-parse", "HEAD").stdout.strip(),
            "path": str(FOLDER_DIR), "files": files}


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


def running(pids: list) -> list:
    """The pids in the list that are still running. A zombie counts as gone."""
    if not pids:
        return []
    out = subprocess.run(["ps", "-o", "pid=,stat=", "-p", ",".join(map(str, pids))],
                         capture_output=True, text=True).stdout
    return [int(p) for p, stat in (line.split()[:2] for line in out.splitlines() if line.strip())
            if not stat.startswith("Z")]


def memory_state() -> dict:
    """The machine's swap in use and memory pressure level (1 normal, 2 warning, 4 critical)."""
    def sysctl(name):
        return subprocess.run(["sysctl", "-n", name], capture_output=True, text=True).stdout.strip()
    swap = sysctl("vm.swapusage")  # "total = 4096.00M  used = 3685.94M  free = ..."
    used = swap.split("used = ")[1].split("M")[0] if "used = " in swap else "nan"
    return {"swap_used_mib": float(used), "pressure_level": int(sysctl("kern.memorystatus_vm_pressure_level") or 0)}


def kill_all(pids: list) -> None:
    for pid in pids:
        try:
            os.kill(pid, signal.SIGKILL)
        except OSError:
            pass


def winwatch_once(cmd: list) -> dict:
    """Launch without sampling, for the probe. The editor keeps running."""
    out = subprocess.run([str(WINWATCH), "launch", "--timeout", str(LAUNCH_TIMEOUT_S), "--"] + cmd,
                         capture_output=True, text=True, check=True).stdout
    return json.loads(out.strip().splitlines()[-1])


# ---------------------------------------------------------------- editors

class Editor:
    key = ""
    name = ""
    optional = False  # skipped without a column when it isn't installed
    skips = {}        # scenarios the editor can't do yet, and what its cells say

    def available(self) -> str:
        """Empty when the editor can run, else the reason it can't."""
        return ""

    def version(self) -> str:
        return ""

    def prepare(self, state: Path) -> None:
        """Write the settings file into a fresh config directory."""

    def command(self, state: Path, target=None) -> list:
        raise NotImplementedError


def write_json(path: Path, value: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


class VSCode(Editor):
    key, name = "vscode", "VS Code"
    app = VSCODE_APP
    binary = VSCODE_APP / "Contents" / "MacOS" / "Code"

    def available(self):
        return "" if self.binary.exists() else f"{self.app} not found"

    def version(self):
        product = json.loads((self.app / "Contents/Resources/app/product.json").read_text())
        return f"{product['version']} ({product['commit'][:7]})"

    def prepare(self, state):
        write_json(state / "ud" / "User" / "settings.json", VSCODE_SETTINGS)

    def command(self, state, target=None):
        cmd = [str(self.binary), "--disable-extensions", "--user-data-dir", str(state / "ud"),
               "--extensions-dir", str(state / "ext"), "--skip-welcome", "--skip-release-notes",
               "--disable-workspace-trust", "--new-window"]
        return cmd + ([str(target)] if target else [])


class RSCode(VSCode):
    # RSCode is a Rust/GPUI port of VS Code and takes VS Code's flags. Measured
    # only when it is already installed; this script never downloads it.
    key, name = "rscode", "RSCode"
    optional = True
    app = RSCODE_APP
    binary = RSCODE_APP / "Contents" / "MacOS" / "rscode"

    def version(self):
        with open(self.app / "Contents" / "Info.plist", "rb") as f:
            return plistlib.load(f)["CFBundleShortVersionString"]


class Zed(Editor):
    key, name = "zed", "Zed"
    binary = ZED_APP / "Contents" / "MacOS" / "zed"

    def available(self):
        return "" if self.binary.exists() else f"{ZED_APP} not found"

    def version(self):
        with open(ZED_APP / "Contents" / "Info.plist", "rb") as f:
            return plistlib.load(f)["CFBundleShortVersionString"]

    def prepare(self, state):
        # With --user-data-dir, Zed reads its settings from <dir>/config.
        write_json(state / "ud" / "config" / "settings.json", ZED_SETTINGS)

    def command(self, state, target=None):
        # --user-data-dir also moves Zed's config directory, so the user's own
        # settings, themes and extensions are not loaded.
        return [str(self.binary), "--user-data-dir", str(state / "ud")] + ([str(target)] if target else [])


class Helm(Editor):
    key, name = "helm", "Helm"
    # Given a folder, Helm opens a window that shows an error. Given a file, it
    # names the file in the title row it draws, and its window title for macOS,
    # which is all winwatch can read, stays "Helm".
    skips = {"folder": "can't open a folder yet",
             "10k_lines": "window title doesn't name the file",
             "10mb": "window title doesn't name the file"}

    def available(self):
        return "" if HELM_BIN.exists() else f"{HELM_BIN} not found; run ./run.sh, which builds it"

    def version(self):
        return helm_commit()["short"]

    def command(self, state, target=None):
        return [str(HELM_BIN)] + ([str(target)] if target else [])


EDITORS = {e.key: e for e in (Helm(), VSCode(), Zed(), RSCode())}


def helm_commit() -> dict:
    def git(*a):
        return subprocess.run(["git", *a], cwd=REPO, capture_output=True, text=True).stdout.strip()
    sha = git("rev-parse", "HEAD")
    dirty = bool(git("status", "--porcelain", "--untracked-files=no"))
    return {"sha": sha, "uncommitted_changes": dirty,
            "short": sha[:7] + (" (uncommitted changes)" if dirty else "")}


# ---------------------------------------------------------------- samples

def load_samples(path: Path) -> list:
    samples = []
    if path.exists():
        for line in path.read_text().splitlines():
            try:
                samples.append(json.loads(line))
            except json.JSONDecodeError:
                pass  # a line the sampler is still writing
    return samples


def cpu_at(samples: list, t: float) -> float:
    """The tree's cumulative CPU seconds at time t, interpolated between samples."""
    prev = samples[0]
    for s in samples:
        if s["t"] >= t:
            if s["t"] == prev["t"]:
                return s["cpu"]
            frac = (t - prev["t"]) / (s["t"] - prev["t"])
            return prev["cpu"] + frac * (s["cpu"] - prev["cpu"])
        prev = s
    return samples[-1]["cpu"]


def find_ready(samples: list, after: float):
    """Start of the first READY_SLICES x READY_SLICE_S stretch, at or after
    `after` (the window), in which the tree used under READY_CPU_FRACTION of a
    core in every slice. Returns (time, CPU seconds at that time) or None."""
    if not samples:
        return None
    last = samples[-1]["t"]
    budget = READY_SLICE_S * READY_CPU_FRACTION
    for s in samples:
        t0 = s["t"]
        if t0 < after:
            continue
        if t0 + READY_SLICE_S * READY_SLICES > last:
            return None
        edges = [cpu_at(samples, t0 + k * READY_SLICE_S) for k in range(READY_SLICES + 1)]
        if all(b - a < budget for a, b in zip(edges, edges[1:])):
            return t0, edges[0]
    return None


def sample_at(samples: list, t: float):
    """The first sample at or after time t."""
    return next((s for s in samples if s["t"] >= t), None)


MIB = 1024 * 1024


# ---------------------------------------------------------------- one launch

def launch(editor: Editor, template: Path, scratch: Path, target=None, title=None, long=False) -> dict:
    """One launch from a fresh copy of the primed config. Watches the editor,
    quits it, and returns what it measured."""
    state = scratch / "s"
    shutil.rmtree(state, ignore_errors=True)
    # Skip sockets, which can't be copied, and Chromium's lock files, which
    # would point at the quit process from the priming launch.
    shutil.copytree(template, state, symlinks=True,
                    ignore=shutil.ignore_patterns("*.sock", "Singleton*"))
    samples_file = scratch / "samples.jsonl"
    samples_file.unlink(missing_ok=True)
    args = [str(WINWATCH), "launch", "--timeout", str(LAUNCH_TIMEOUT_S), "--samples", str(samples_file)]
    if title:
        args += ["--title", title]
    watcher = subprocess.Popen(args + ["--"] + editor.command(state, target),
                               stdout=subprocess.PIPE, text=True)
    r = json.loads(watcher.stdout.readline())
    root = r["pid"]
    try:
        if r.get("exited_without_window") or r.get("timed_out") or r.get("title_timed_out"):
            return r
        shown = (r.get("title_ms") or r["window_ms"]) / 1000
        # Watch until the editor is ready and its memory has been read, and for
        # a long scenario until LONG_OBSERVE_S after launch.
        while True:
            time.sleep(0.25)
            samples = load_samples(samples_file)
            if not samples:
                continue
            t = samples[-1]["t"]
            ready = find_ready(samples, r["window_ms"] / 1000)
            enough = t >= shown + MEMORY_AFTER_S and ready is not None
            if long:
                enough = enough and t >= LONG_OBSERVE_S + 0.2
            if enough or t > READY_GIVE_UP_S:
                break
        pids = samples[-1]["pids"] or [root]
        r["machine_memory"] = memory_state()

        # Quit: the quit Apple event, as Cmd-Q, then wait for every process.
        quit_start = time.monotonic()
        sent = subprocess.run([str(WINWATCH), "quit", str(root)], capture_output=True).returncode == 0
        if not sent:
            r["quit_note"] = "the app took no quit event; sent SIGTERM"
            os.kill(root, signal.SIGTERM)
        while running(pids) and time.monotonic() - quit_start < QUIT_TIMEOUT_S:
            time.sleep(0.02)
        if running(pids):
            r["quit_note"] = f"still running {QUIT_TIMEOUT_S:.0f} s after the quit event; killed"
        elif sent:
            r["quit_s"] = time.monotonic() - quit_start
    finally:
        kill_all(running(process_tree(root)))
        watcher.send_signal(signal.SIGTERM)
        watcher.wait()
        time.sleep(1.0)  # let the window server and disk settle before the next launch

    samples = load_samples(samples_file)
    r["load_1min_max"] = max(s["load"] for s in samples)
    ready = find_ready(samples, r["window_ms"] / 1000)
    if ready:
        r["ready_s"], r["cpu_until_ready_s"] = ready
    mem = sample_at(samples, shown + MEMORY_AFTER_S)
    if mem:
        r["memory_mib"] = mem["fp"] / MIB
    if long:
        observed = [s for s in samples if s["t"] <= LONG_OBSERVE_S + 0.2]
        r["peak_footprint_mib"] = max(s["fp"] for s in observed) / MIB
        r["peak_rss_mib"] = max(s["rss"] for s in observed) / MIB
        at90 = sample_at(samples, LONG_OBSERVE_S)
        if at90 and at90["pids"]:
            r["footprint_90s_mib"] = at90["fp"] / MIB
            r["rss_90s_mib"] = at90["rss"] / MIB
            span = LONG_OBSERVE_S - IDLE_FROM_S
            r["idle_cpu_pct"] = (cpu_at(samples, LONG_OBSERVE_S) - cpu_at(samples, IDLE_FROM_S)) / span * 100
    return r


# What each scenario's launch result feeds: (result field, metric key).
FIELDS = {
    "empty": [("window_ms", "launch_to_window_ms"), ("ready_s", "ready_s"),
              ("cpu_until_ready_s", "cpu_until_ready_s"), ("memory_mib", "idle_memory_mib"),
              ("peak_footprint_mib", "peak_footprint_mib"), ("peak_rss_mib", "peak_rss_mib"),
              ("footprint_90s_mib", "footprint_90s_mib"), ("rss_90s_mib", "rss_90s_mib"),
              ("idle_cpu_pct", "idle_cpu_pct"), ("quit_s", "quit_s")],
    "10k_lines": [("title_ms", "open_10k_lines_ms"), ("memory_mib", "memory_10k_lines_mib")],
    "10mb": [("title_ms", "open_10mb_ms"), ("memory_mib", "memory_10mb_mib")],
    "folder": [("window_ms", "folder_window_ms"), ("ready_s", "folder_ready_s"),
               ("cpu_until_ready_s", "folder_cpu_until_ready_s"),
               ("peak_footprint_mib", "folder_peak_footprint_mib"), ("peak_rss_mib", "folder_peak_rss_mib"),
               ("footprint_90s_mib", "folder_footprint_90s_mib"), ("rss_90s_mib", "folder_rss_90s_mib"),
               ("idle_cpu_pct", "folder_idle_cpu_pct"), ("quit_s", "folder_quit_s")],
}
# rss_90s_mib and folder_rss_90s_mib are kept in the JSON but not in the tables.
UNITS = {key: unit for key, _, _, unit, _ in METRICS}
UNITS.update({"rss_90s_mib": "MiB", "folder_rss_90s_mib": "MiB"})


# ---------------------------------------------------------------- measuring

class Session:
    """One editor's state for a whole run: its scratch directory and primed config."""

    def __init__(self, editor: Editor):
        self.editor = editor
        # A short path under /tmp: VS Code puts a Unix socket in its user data
        # directory, and macOS limits socket paths to 103 characters. The
        # default temp directory is too long for it.
        self.scratch = Path(tempfile.mkdtemp(prefix=f"bc-{editor.key}-", dir="/tmp"))
        self.template = self.scratch / "t"
        self.entry = {"name": editor.name, "version": editor.version(), "skips": editor.skips}
        self.samples = {key: [] for key in UNITS}
        self.launches = []
        self.notes = []

    def probe(self) -> bool:
        """Does the editor open a window at all? An installed editor that fails
        gets two more tries."""
        for attempt in range(3):
            p = winwatch_once(self.editor.command(self.scratch / f"p{attempt}"))
            kill_all(running(process_tree(p["pid"])))
            time.sleep(1.0)
            if "window_ms" in p:
                return True
        if p.get("exited_without_window"):
            self.entry["status"] = "failed"
            self.entry["reason"] = f"the process exited with status {p.get('exit_status')} without opening a window"
        else:
            self.entry["status"] = "failed"
            self.entry["reason"] = f"no window within {LAUNCH_TIMEOUT_S:.0f} s"
        return False

    def prime(self) -> None:
        """Launch once with no file and quit, so the template holds a used, default config."""
        shutil.rmtree(self.template, ignore_errors=True)
        self.template.mkdir(parents=True)
        self.editor.prepare(self.template)
        (self.scratch / "prime").mkdir(exist_ok=True)
        launch(self.editor, self.template, self.scratch / "prime")
        # The priming launch ran in a copy; keep what it wrote as the template.
        shutil.rmtree(self.template)
        shutil.copytree(self.scratch / "prime" / "s", self.template, symlinks=True,
                        ignore=shutil.ignore_patterns("*.sock", "Singleton*"))

    def run(self, scenario: str, round_no: int, target, long: bool, warm_up: bool) -> None:
        title = target.name if scenario in ("10k_lines", "10mb") else None
        r = launch(self.editor, self.template, self.scratch, target, title, long=long and not warm_up)
        if warm_up:
            return
        r["scenario"], r["round"] = scenario, round_no
        self.launches.append(r)
        if "window_ms" not in r or (title and "title_ms" not in r):
            self.notes.append(f"round {round_no}, {scenario}: {r}")
            return
        for field, key in FIELDS[scenario]:
            if field in r:
                self.samples[key].append(r[field])
        if "quit_note" in r:
            self.notes.append(f"round {round_no}, {scenario}: {r['quit_note']}")

    def finish(self) -> dict:
        shutil.rmtree(self.scratch, ignore_errors=True)
        if "status" in self.entry:
            return self.entry
        self.entry["status"] = "measured"
        self.entry["metrics"] = {key: summarise(values, UNITS[key])
                                 for key, values in self.samples.items() if values}
        self.entry["load_1min_max"] = [round(r["load_1min_max"], 2) for r in self.launches
                                       if "load_1min_max" in r]
        self.entry["swap_used_mib"] = [r["machine_memory"]["swap_used_mib"] for r in self.launches
                                       if "machine_memory" in r]
        self.entry["notes"] = self.notes
        self.entry["launches"] = self.launches
        return self.entry


def bimodal(values: list, unit: str) -> bool:
    """True when the sorted samples split at one gap that is most of the range,
    with at least two samples on each side."""
    if len(values) < 4:
        return False
    v = sorted(values)
    spread = v[-1] - v[0]
    if spread <= SPREAD_FLOOR[unit]:
        return False
    gaps = [(v[i + 1] - v[i], i) for i in range(len(v) - 1)]
    gap, i = max(gaps)
    return gap >= 0.6 * spread and gap > 0.15 * statistics.median(v) and 2 <= i + 1 <= len(v) - 2


def summarise(values: list, unit: str) -> dict:
    median = statistics.median(values)
    spread = max(values) - min(values)
    reasons = []
    if spread > SPREAD_FLOOR[unit] and median > 0 and spread > SPREAD_FRACTION * median:
        reasons.append(f"spread {spread:.4g} {unit} is {spread / median:.0%} of the median")
    if bimodal(values, unit):
        reasons.append("samples split into two groups")
    out = {"median": median, "min": min(values), "max": max(values), "runs": values,
           "high_variance": bool(reasons)}
    if reasons:
        out["high_variance_reason"] = "; ".join(reasons)
    return out


def machine() -> dict:
    def sysctl(name):
        return subprocess.run(["sysctl", "-n", name], capture_output=True, text=True).stdout.strip()
    sw = lambda flag: subprocess.run(["sw_vers", flag], capture_output=True, text=True).stdout.strip()  # noqa: E731
    return {
        "chip": sysctl("machdep.cpu.brand_string"),
        "cores": int(sysctl("hw.ncpu")),
        "memory_gib": int(sysctl("hw.memsize")) // (1024 ** 3),
        "macos": sw("-productVersion"),
        "macos_build": sw("-buildVersion"),
        "arch": platform.machine(),
        "load_1min_at_start": round(os.getloadavg()[0], 2),
        "memory_at_start": memory_state(),
    }


def cmd_run(args) -> None:
    perm = json.loads(subprocess.run([str(WINWATCH), "permission"], capture_output=True, text=True,
                                     check=True).stdout)
    if not perm["screen_recording"]:
        sys.exit("The terminal running this needs Screen Recording permission to read window titles.\n"
                 "Turn it on in System Settings > Privacy & Security > Screen & System Audio Recording,\n"
                 "then quit and reopen the terminal and run this again.")

    fixtures = make_fixtures(WORK / "fixtures")
    folder = fetch_folder()
    targets = {"empty": None, "10k_lines": fixtures["10k_lines"], "10mb": fixtures["10mb"],
               "folder": FOLDER_DIR}
    report = {
        "date": datetime.date.today().isoformat(),
        "machine": machine(),
        "helm_commit": {k: v for k, v in helm_commit().items() if k != "short"},
        "runs": args.runs,
        "long_runs": args.long_runs,
        "settings": {"vscode": VSCODE_SETTINGS, "zed": ZED_SETTINGS, "rscode": VSCODE_SETTINGS},
        "method": {"memory_after_s": MEMORY_AFTER_S, "long_observe_s": LONG_OBSERVE_S,
                   "idle_from_s": IDLE_FROM_S, "sample_interval_s": 0.1,
                   "ready": f"{READY_SLICES} slices of {READY_SLICE_S} s, each under "
                            f"{READY_CPU_FRACTION:.0%} of one core",
                   "high_variance": f"spread over {SPREAD_FRACTION:.0%} of the median and over the unit's "
                                    f"floor {SPREAD_FLOOR}, or two groups of samples"},
        "fixtures": {k: {"file": p.name, "bytes": p.stat().st_size,
                         "lines": p.read_text(encoding="utf-8").count("\n")} for k, p in fixtures.items()},
        "folder": folder,
        "skipped": {},
        "editors": {},
    }

    sessions = []
    for key in args.editors.split(","):
        editor = EDITORS[key]
        reason = editor.available()
        if reason and editor.optional:
            report["skipped"][key] = f"not installed: {reason}"
            print(f"{editor.name}: skipped, {reason}", file=sys.stderr)
            continue
        if reason:
            report["editors"][key] = {"name": editor.name, "version": "", "status": "unavailable",
                                      "reason": reason}
            continue
        s = Session(editor)
        print(f"{editor.name}: probe and prime", file=sys.stderr)
        if s.probe():
            s.prime()
        sessions.append(s)
    live = [s for s in sessions if "status" not in s.entry]

    # Round 0 is a discarded warm-up. Then each round runs every scenario once
    # per editor, editors in a rotating order, so a slow patch of the machine
    # doesn't land on one editor only.
    rounds = max(args.runs, args.long_runs)
    for round_no in range(rounds + 1):
        order = live[round_no % len(live):] + live[:round_no % len(live)] if live else []
        for s in order:
            for scenario, label, long in SCENARIOS:
                wanted = args.long_runs if long else args.runs
                if round_no > wanted or scenario in s.editor.skips:
                    continue
                print(f"round {round_no} of {rounds} (0 is the warm-up): {s.editor.name}, {label}",
                      file=sys.stderr)
                s.run(scenario, round_no, targets[scenario], long, warm_up=round_no == 0)

    for s in sessions:
        report["editors"][s.editor.key] = s.finish()
    report["high_variance"] = [f"{e['name']}: {key}: {m['high_variance_reason']}"
                               for e in report["editors"].values()
                               for key, m in e.get("metrics", {}).items() if m["high_variance"]]

    out = Path(args.out) if args.out else HERE / "results" / f"{report['date']}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"wrote {out.relative_to(REPO) if out.is_relative_to(REPO) else out}", file=sys.stderr)
    print(render(report))


# ---------------------------------------------------------------- rendering

def fmt(value: float, unit: str) -> str:
    if unit == "s":
        return f"{value:.2f}"
    if unit == "%":
        return f"{value:.1f}"
    return f"{value:.0f}"


def cell(entry: dict, key: str, unit: str) -> str:
    if entry.get("status") != "measured":
        return entry.get("status", "not measured")
    scenario = next(sc for k, sc, _, _, _ in METRICS if k == key)
    if scenario in entry.get("skips", {}):
        return entry["skips"][scenario]
    m = entry["metrics"].get(key)
    if not m:
        return "failed, see the results file"
    flag = " *" if m.get("high_variance") else ""
    return f"{fmt(m['median'], unit)} {unit} ({fmt(m['min'], unit)} to {fmt(m['max'], unit)}){flag}"


def render(report: dict) -> str:
    order = [k for k in ("helm", "vscode", "zed", "rscode") if k in report["editors"]]
    eds = report["editors"]
    m = report["machine"]
    f = report.get("folder", {})
    helm = report.get("helm_commit", {})
    lines = [
        f"Measured on {report['date']} on an {m['chip']} with {m['memory_gib']} GB of memory, "
        f"macOS {m['macos']}, 1-minute load {m.get('load_1min_at_start', '?')} and "
        f"{m.get('memory_at_start', {}).get('swap_used_mib', 0):.0f} MiB of swap in use at the start. "
        f"Helm at {helm.get('sha', '?')[:12]}. Each cell is the median of {report['long_runs']} launches "
        f"(90 s scenarios) or {report['runs']} launches (file scenarios), all warm, "
        "with the smallest and largest run in brackets. Smaller is better. "
        "The method is in bench/compare/METHOD.md.",
    ]
    flagged = [(e["name"], key) for e in eds.values() for key, mm in e.get("metrics", {}).items()
               if mm.get("high_variance")]
    if flagged:
        labels = {key: label for key, _, label, _, _ in METRICS}
        labels.update({"rss_90s_mib": "Memory at 90 s, RSS", "folder_rss_90s_mib": "Memory at 90 s, RSS (folder)"})
        lines += ["", "High variance, read with care (marked *): " +
                  "; ".join(f"{name}, {labels.get(key, key)} ({key})" for name, key in flagged) + "."]
    if report.get("skipped"):
        lines += ["", "Not measured: " + "; ".join(f"{k}, {v}" for k, v in report["skipped"].items()) + "."]
    for scenario, label, _ in SCENARIOS:
        rows = [(key, lab, unit) for key, sc, lab, unit, _ in METRICS if sc == scenario]
        heading = label if scenario != "folder" else (
            f"Open {f.get('repo', '').removeprefix('https://github.com/')} at {f.get('tag', '?')} "
            f"({f.get('files', '?'):,} files)")
        lines += ["", f"**{heading}**", "",
                  "| Metric | " + " | ".join(f"{eds[k]['name']} {eds[k]['version']}".strip() for k in order) + " |",
                  "| --- | " + " | ".join("---" for _ in order) + " |"]
        for key, lab, unit in rows:
            lines.append(f"| {lab} | " + " | ".join(cell(eds[k], key, unit) for k in order) + " |")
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
    run.add_argument("--runs", type=int, default=7, help="launches per file scenario (default 7)")
    run.add_argument("--long-runs", type=int, default=5, help="launches per 90 s scenario (default 5)")
    run.add_argument("--editors", default="helm,vscode,zed,rscode")
    run.add_argument("--out")
    run.set_defaults(func=cmd_run)
    rend = sub.add_parser("render", help="print a results file as Markdown tables")
    rend.add_argument("file")
    rend.add_argument("--update-readme", action="store_true")
    rend.set_defaults(func=cmd_render)
    args = parser.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
