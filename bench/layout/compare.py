#!/usr/bin/env python3
"""Says whether a PR changed a benchmark's machine code or only moved it.

Cross-builds helm-bench's Linux benchmarks on a Mac, from two commits, and
compares the executables function by function. It runs nothing and times
nothing. README.md says when to use it and what to do with the answer.

    python3 bench/layout/compare.py <base> <head> <bench target>...
"""

import argparse
import difflib
import json
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

TARGET = "x86_64-unknown-linux-gnu"
# The C libraries rustc asks for. The stubs are empty, and the linker leaves
# their functions undefined, which is enough to compare Rust code.
LIBRARIES = ["c", "gcc_s", "gcc_eh", "util", "rt", "pthread", "m", "dl"]

LINKER = """#!/bin/bash
args=()
for a in "$@"; do
  case "$a" in
    -m64 | -pie | -no-pie | -static-pie | -nodefaultlibs | -nostartfiles | -fuse-ld=* | -B*) ;;
    -Wl,*) IFS=, read -ra parts <<< "${{a#-Wl,}}"; args+=("${{parts[@]}}") ;;
    *) args+=("$a") ;;
  esac
done
export DYLD_FALLBACK_LIBRARY_PATH="{sysroot}/lib"
exec "{sysroot}/lib/rustlib/{host}/bin/gcc-ld/ld.lld" -L "{stubs}" \\
  --unresolved-symbols=ignore-all -pie -e main "${{args[@]}}"
"""

# A dependency of criterion has a C file. An empty object stands in for it.
# The calls with no output file are the cc crate asking which compiler this is.
COMPILER = f"""#!/bin/bash
args=("$@")
while [ $# -gt 0 ]; do [ "$1" = -o ] && out=$2; shift; done
[ -n "$out" ] || exec clang -target {TARGET} "${{args[@]}}"
exec clang -target {TARGET} -x c -c /dev/null -o "$out"
"""


def run(*command, cwd=None, env=None):
    done = subprocess.run(command, cwd=cwd, env=env, capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"{' '.join(map(str, command))} failed:\n{done.stderr[-3000:]}")
    return done.stdout


def write_tools(tree, tools):
    """Writes the linker and C compiler, and returns the environment for them."""
    if TARGET not in run("rustup", "target", "list", "--installed", cwd=tree):
        sys.exit(f"Run `rustup target add {TARGET}` in the repo first.")
    sysroot = run("rustc", "--print", "sysroot", cwd=tree).strip()
    host = re.search(r"^host: (.*)$", run("rustc", "-vV", cwd=tree), re.M)[1]
    for library in LIBRARIES:
        (tools / f"lib{library}.a").write_text("!<arch>\n")
    linker, compiler = tools / "ld.sh", tools / "cc.sh"
    linker.write_text(LINKER.format(sysroot=sysroot, host=host, stubs=tools))
    compiler.write_text(COMPILER)
    for tool in (linker, compiler):
        tool.chmod(0o755)
    name = TARGET.replace("-", "_")
    return os.environ | {
        f"CARGO_TARGET_{name.upper()}_LINKER": str(linker),
        f"CC_{name}": str(compiler),
        f"AR_{name}": "/usr/bin/ar",
    }


def build(tree, env, benches):
    """The executables of `benches`, as bytes, from what `tree` holds now."""
    flags = [flag for bench in benches for flag in ("--bench", bench)]
    out = run("cargo", "bench", "-p", "helm-bench", "--locked", "--no-run", "--target", TARGET,
              "--message-format=json", *flags, cwd=tree, env=env)
    found = {}
    for message in map(json.loads, out.splitlines()):
        if message.get("executable") and "bench" in message["target"]["kind"]:
            found[message["target"]["name"]] = Path(message["executable"]).read_bytes()
    return found


def functions(executable, tools):
    """Counts each (name, instructions) pair, leaving out what depends on
    addresses: call and jump targets, and offsets from the program counter."""
    path = tools / "executable"
    path.write_bytes(executable)
    found, name, body = Counter(), None, []
    for line in run("objdump", "-d", "--no-show-raw-insn", "--demangle", path).splitlines():
        if start := re.match(r"^[0-9a-f]+ <(.*)>:$", line):
            if name:
                found[name, tuple(body)] += 1
            # rustc and LLVM put hashes in names.
            name = re.sub(r" ?\(?\.llvm\.\d+\)?|\[[0-9a-f]{16}\]|::h[0-9a-f]{16}", "", start[1])
            body = []
        elif instruction := re.match(r"^\s*[0-9a-f]+:\s+(\S+)\s*(.*)$", line):
            code, operands = instruction.groups()
            if code.startswith(("j", "call")):
                operands = re.sub(r"^0x[0-9a-f]+ <.*", "", operands)
            operands = re.sub(r"-?0x[0-9a-f]+\(%rip\).*", "", operands)
            body.append(f"{code} {operands}")
    if name:
        found[name, tuple(body)] += 1
    if not any("helm_bench" in n or "criterion" in n for n, _ in found):
        sys.exit("The executable has no benchmark code in it, so there is nothing to compare.")
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("base")
    parser.add_argument("head")
    parser.add_argument("benches", nargs="+", metavar="bench target", help="such as encoding")
    args = parser.parse_args()

    base, head = (run("git", "rev-parse", "--verify", f"{c}^{{commit}}").strip() for c in (args.base, args.head))
    with tempfile.TemporaryDirectory(prefix="helm-layout-") as scratch:
        # One folder for every build, because executables hold paths.
        tree, tools = Path(scratch, "tree"), Path(scratch, "tools")
        tools.mkdir()
        run("git", "worktree", "add", "--detach", tree, base)
        try:
            env = write_tools(tree, tools)
            before = build(tree, env, args.benches)
            manifests = run("git", "diff", "--name-only", "--diff-filter=M", base, head, "--",
                            "Cargo.lock", "Cargo.toml", "crates/*/Cargo.toml").split()
            only_manifests = None
            if manifests:
                run("git", "checkout", head, "--", *manifests, cwd=tree)
                only_manifests = build(tree, env, args.benches)
            run("git", "checkout", "--force", "--detach", head, cwd=tree)
            after = build(tree, env, args.benches)
            for bench in args.benches:
                report(bench, before[bench], only_manifests and only_manifests[bench], after[bench], tools)
        finally:
            run("git", "worktree", "remove", "--force", tree)


def report(bench, before, only_manifests, after, tools):
    print(f"\n{bench}")
    if before == after:
        print("  The executables are the same. Any difference in time is noise.")
        return
    if only_manifests == after:
        print("  The PR's Cargo.toml and Cargo.lock changes alone give head's executable, byte for byte.")
    a, b = functions(before, tools), functions(after, tools)
    gone, new = a - b, b - a
    print(f"  {(a & b).total()} functions have the same instructions on both sides, at other addresses.")
    if gone or new:
        print("  These differ. Check whether the benchmark runs any of them:")
    for side, only in (("base", gone), ("head", new)):
        # Helm's own first.
        for name, body in sorted(only, key=lambda f: ("helm" not in f[0], f[0])):
            print(f"    {side}: {name[:100]}, {len(body)} instructions")
    for name, body in sorted(gone):
        others = [other for new_name, other in new if new_name == name]
        if "helm" in name and len(others) == 1:
            print(f"  {name[:100]}, from base (-) to head (+):")
            lines = difflib.unified_diff(body, others[0], n=1, lineterm="")
            for line in list(lines)[2:42]:
                print(f"    {line}")


if __name__ == "__main__":
    main()
