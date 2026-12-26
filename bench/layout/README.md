# When `bench` fails on code a PR didn't change

A benchmark can get slower because its functions sit at other addresses, with the same instructions in them. `compare.py` tells that apart from a real slowdown. It cross-builds the Linux benchmark executables from two commits on a Mac and compares them function by function. It times nothing.

## What to do

1. Compare the PR with its base, naming the benchmark targets that failed. A target is a file in `crates/helm-bench/benches/`, without `.rs`:

   ```sh
   python3 bench/layout/compare.py origin/main HEAD encoding text
   ```

   For a stacked PR, name the branch below it in place of `origin/main`. If the branch is behind its base, name `$(git merge-base origin/main HEAD)`, so that other PRs' changes stay out.

2. Follow the row that matches what it prints:

   | It prints | Meaning | Do |
   | --- | --- | --- |
   | The executables are the same | The time difference is noise | Rerun the job once |
   | A function the benchmark runs differs, even by one instruction | It may be a real slowdown, and its source may be the same on both sides | Read the difference it prints and find the cause. Fix it, or give the numbers and the reason in the PR, as [AGENTS.md](../../AGENTS.md) says |
   | No function the benchmark runs differs | Only addresses moved | Go to step 3. A rerun builds and times the same executables again, so it won't help |

3. Undo the move. If the script says the `Cargo.toml` and `Cargo.lock` changes alone give head's executable, a new dependency did it. Put the dependency in a crate that `helm-bench` doesn't build, such as `helm`, and pass the result down. If the dependency has to stay where it is, or source changes moved the code, stop and ask Khakha. Give the script's output and the CI numbers.

Don't raise a budget, edit a benchmark or reorder code until the number passes. Each of those hides the next real slowdown.

## Why a dependency moves code

`helm-bench` builds every crate that its `Cargo.toml` names, and Cargo puts a hash of a crate's dependencies into its symbol names. A new dependency in any of those crates changes the hash for `helm-bench`, and the compiler and linker then order the functions differently. A source change in the crate leaves the hash alone.

Vim mode's PR (#102) hit this in December 2026. It added `toml` to `helm-ui`, and `encoding/decode_encode_bom_10mb` came out 21% and 36% slower in two CI attempts. The `encoding` executable was byte for byte the one you get from its base plus the `toml` line. Moving the parsing to `helm` took the line out again, and the next CI run gave -0.18%.

## Why a function changes when its source doesn't

rustc can compile a function another way because of who calls it. #102 also made `ui_layout/visible_lines_10k` 22% slower in CI. It added a public generic function that called the crate's private `char_width`. Other crates compile their own copies of a generic function, so rustc has to export what it calls. On Linux, `display_column` then called `char_width` through a pointer, once for each character:

```
-callq
+callq *
```

Putting the part that calls `char_width` into a function that isn't generic brought the direct call back.

## What it needs

- macOS with Xcode's command line tools, and `rustup target add x86_64-unknown-linux-gnu`, run in the repo.
- Room for a release build in the system's temporary folder. The script deletes it at the end.

The executables can't run. The C library is left out, and C code in dependencies is replaced with an empty object, so a change in either doesn't show. CI's compiler flags and linker may order functions in another way than here, so the script shows which code changed, not how fast it is.
