# T-115: Follow Vim 9.1's forward search for bracket objects

After: T-114 and T-112. This task waits until both are merged. T-114 is, as PR #45. T-112 is PR #49.

## Goal

When no pair of brackets encloses the cursor, Vim 9.1 takes a pair after it, even on a later line, where Helm finds nothing. This task follows Vim's measured rule for bracket objects in normal mode, under `d`, `c` and `y`, and in the visual modes, within the 1 MiB window T-114 set. Quote, word and paragraph objects don't change. Like T-114, the task file and the work land in one PR.

PRD: ED-5, NF-1

## Crates and public interface

Crates: `helm-editor`, in `src/**` and the new `tests/vim_t115.rs`. Also, under Khakha's grant, one test in `tests/vim_t114.rs` and, under Khakha's second grant, one benchmark in `crates/helm-bench/benches/vim_objects.rs`. Nothing in `helm-text`.

No public type, trait or function changes. The work changes crate-private code in `src/motion/vim/object.rs` and the `vim` module docs in `src/vim.rs`:

- `find_pair` returns `Result<(usize, usize), Miss>`, where `Miss` says whether no opening bracket encloses the start (`Unopened`) or one does but its pair isn't there (`Unmatched`). Only `Unopened` looks forward, as Vim does.
- `pair_after` finds the pair after a point, and `closing` finds an opening bracket's closing one before the window's end. `find_pair` and `pair_after` share `closing`.
- `enclosing_or_after` gives the enclosing pair or, failing that, the pair after the start. `pair` (normal mode and operators) and `grow_pair` (visual mode) call it.

## Khakha's grant

Quoted as the orchestrator relayed it:

> "Grant from Khakha for T-115, 29 November 2026:
>
> 1. Follow Vim 9.1's forward search for bracket objects: when no pair encloses the cursor (in visual mode, the selection's start), take the next pair after it, including on later lines, as Vim 9.1 does when measured. Both brackets of that pair must lie in the same 1 MiB window T-114 uses, [start - 1 MiB, start + 1 MiB). A pair outside it counts as no pair. Quote objects, word objects and paragraph objects don't change.
> 2. In crates/helm-editor/tests/vim_t114.rs, the test a_bracket_object_with_no_pair_out_keeps_the_selection may change its two expected results to what Vim 9.1 gives, measured and quoted in the PR. Its name and comment may change to match. Put this in its own commit. No other assertion in any existing test file changes. If another one would, stop and tell me which.
> 3. crates/helm-bench/benches/vim_objects.rs: propose, before writing it, how di_paren_no_pair_10mb should change now that a pair exists after its cursor. Give the exact diff and what the benchmark will measure. Don't edit that file until I grant the diff.
> 4. In crates/helm-editor/src/vim.rs's 'Measured against Vim', remove the forward-search difference and list any case where Helm still differs from Vim 9.1.
> 5. [Delete this item if you don't want it.] PR #47's proposals 1 to 3: replace the stale comments at crates/helm-editor/src/vim.rs lines 263 and 264 and line 340, and at the top of crates/helm-editor/tests/vim_harness/mod.rs (lines 13 to 17), with the wording in PR #47's 'Proposals outside the grant'. Put them in one commit of their own, and change nothing else in vim_harness/mod.rs. If a case such as counts (2di( with no pair), a visual selection, several cursors, or . repeat behaves in Vim 9.1 in a way this grant doesn't settle, list it as an open question with Vim's measured result before implementing it."

Item 5 still carries its "[Delete this item if you don't want it.]" marker, and the orchestrator has asked Khakha to confirm it. Its comment edits wait on that answer. Its last sentence applies either way: the cases it names are open questions 1 to 4 below.

## Khakha's grant for the benchmark and the answers

On 6 December 2026 the orchestrator asked: "Approve the benchmark diff and accept the defaults, or change any of them, and the branch can go up as a PR." Khakha's reply, word for word:

> "Approved"

So the diff under "Proposal for grant item 3" is granted as written, and open questions 1 to 5 take their defaults. Grant item 5's comment edits weren't part of that question. They stay out of this PR until Khakha confirms the item.

## The work

1. **No pair around the cursor.** Measured in Vim 9.1, the rule is:
   - The look forward happens only when no opening bracket before the cursor is unmatched, back to the window's start, and the cursor isn't on an opening bracket. An unmatched opening bracket before the cursor, or fewer than `n` pairs around it, finds nothing, without looking forward. A cursor on a closing bracket with no opening one counts as having none around it.
   - The scan starts after the cursor's char. Counting from 0 there, each opening bracket adds one and each closing one takes one away, so the count can go below 0. The pair is the first opening bracket that brings the count to `n`, with its closing bracket. If that opening bracket has no closing one, there is no pair, and the scan doesn't try a later one.
   - So `di(` takes the first pair after the cursor, `d2i(` the first pair one level inside another, and a closing bracket right after the cursor puts the pairs after it out of reach: `di(` from `a` in `a) (b)` finds nothing.
   - Both brackets must lie in the window `[start - 1 MiB, start + 1 MiB)` (grant item 1). The look forward reads from the cursor to the window's end at most, so with the scan back, one bracket object still reads at most 2 MiB.
   - `a` covers the pair and `i` its inside, by T-109's rules, unchanged. So the block rule holds for a pair after the cursor, and an empty inside still finds nothing (a kept difference, below).
2. **Visual modes.** From a one-char selection, the object acts as from a cursor. From a longer one, T-114's scan starts before the selection's first char. If no pair is out from there, the pair is the one after that char, by the rule above. Then `i` doesn't move out from that pair: if its inside lies within the selection and is more than one char, the object finds nothing and the selection stays. Vim does both when measured. So `va(a(a(` from `c` in `f(a(bc)d)e` selects `(bc)`.
3. **Several cursors.** Each cursor looks forward on its own, as one Vim cursor at its place would. Cursors whose ranges overlap are joined as for any object, so two cursors before the same pair delete it once and become one cursor.
4. **`.` repeat.** `.` runs the object again from the new cursor, which looks forward again from there. No change to `.` itself.
5. **`tests/vim_t114.rs`** (grant item 2). Its own commit. Only the first of the test's two rows changes; Vim 9.1 already gives the second's result:

   ```diff
    #[test]
   -fn a_bracket_object_with_no_pair_out_keeps_the_selection() {
   -    // Helm's rule: where the object finds nothing, the selection stays.
   -    // Vim 9.1 instead leaves `(bc)` selected after the third `a(`, which
   -    // `vim.rs` lists as a difference.
   +fn a_bracket_object_with_no_pair_out_takes_the_pair_after_the_start() {
   +    // No pair is out from `(a(bc)d)`, so the third `a(` takes the pair
   +    // after its first char, `(bc)`, as Vim 9.1 does (T-115). The third
   +    // `i(` starts from `a(bc)d`, which `(a(bc)d)` encloses, finds no pair
   +    // out from that, and the selection stays, as in Vim.
        table(&[
   -        ("f(a(b|c)d)e", "va(a(a(d", "f|e"),
   +        ("f(a(b|c)d)e", "va(a(a(d", "f(a|d)e"),
            ("f(a(b|c)d)e", "vi(i(i(d", "f(|)e"),
        ]);
    }
   ```

   Vim 9.1 gives `f(a|d)e` for `va(a(a(d` and `f(|)e` for `vi(i(i(d` from `c` in `f(a(bc)d)e`. No other assertion in any existing test file changes: every other test in the workspace passes unchanged.
6. **`vim.rs`** (grant item 4). "Measured against Vim" drops the forward-search difference and lists what still differs, below. The bracket rules gain a "No pair around the cursor" paragraph, and the visual-mode paragraph the rule in point 2.
7. **`benches/vim_objects.rs`** (grant item 3). The diff proposed below, under "Performance budget", as Khakha granted it on 6 December 2026.

## Choices made and rejected

- **The count rule.** Picked: the first opening bracket that brings a count from 0 to `n`, measured. Rejected: "the first opening bracket after the cursor". It gives `(b)` for `di(` from `a` in `a) (b)`, where Vim finds nothing, and doesn't say what `d2i(` takes.
- **Where the scan starts.** Picked: after the cursor's char, measured: a cursor on an unmatched `)` looks past it, so `di(` from the `)` in `a b) (c)` leaves `a b) ()`. Rejected: from the cursor, which would count that `)` and find nothing.
- **No look forward after a partial match.** Picked: an unmatched opening bracket before the cursor, or fewer than `n` pairs around it, finds nothing, measured. Rejected: looking forward in those cases too, which Vim doesn't.
- **Visual `i` from a pair after the start.** Picked: no move out, measured: `v4li(` from `a` in `a (bb) c` keeps the selection. Rejected: T-114's move out, which would grow past the pair.
- **The window's floor.** Picked: the scan back stops at the window's start, as in T-114, so an opening bracket further back is never seen and doesn't stop the look forward. Rejected: reading past the floor only to check for such a bracket, which would break T-114's bound. This differs from Vim (open question 5).

## Measured against Vim 9.1

`vim -u NONE -N -i NONE -n -b` (binary), Vim 9.1 with patches 1 to 1752 on macOS arm64. Keys were fed with `feedkeys(..., "xt")`, and a `<Cmd>` mapping at the end recorded the mode and both visual ends, as PR #45 did. The text is written as Rust strings, `|` before the char the cursor is on, `^` and `|` the anchor and head of a visual selection, as in `tests/vim_harness`. "Helm at `23b1862`" is the task's base, before this work. PR #55's base is `a38a6a4`, after T-112 merged. T-112 doesn't touch Vim objects, and the same 16 tests fail there.

Every row with one cursor in `tests/vim_t115.rs`, by test:

`a_bracket_object_takes_the_pair_after_the_cursor`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `a \|b (c) d` | `di(` | `a b (\|) d` | same | `a \|b (c) d` |
| `a \|b (c) d` | `da(` | `a b \| d` | same | `a \|b (c) d` |
| `a \|b (c) d` | `dib` | `a b (\|) d` | same | `a \|b (c) d` |
| `a \|b (c) d` | `dab` | `a b \| d` | same | `a \|b (c) d` |
| `a \|b (c) d` | `ci(X<esc>` | `a b (\|X) d` | same | `a \|Xb (c) d` |
| `a \|b [c] d` | `di[` | `a b [\|] d` | same | `a \|b [c] d` |
| `a \|b [c] d` | `da]` | `a b \| d` | same | `a \|b [c] d` |
| `a \|b {c} d` | `di{` | `a b {\|} d` | same | `a \|b {c} d` |
| `a \|b {c} d` | `daB` | `a b \| d` | same | `a \|b {c} d` |
| `a \|b <c> d` | `di<lt>` | `a b <\|> d` | same | `a \|b <c> d` |
| `a \|b <c> d` | `da>` | `a b \| d` | same | `a \|b <c> d` |
| `\|x (a) y (b)` | `da(` | `x \| y (b)` | same | `\|x (a) y (b)` |
| `\|a ((b) c) d` | `di(` | `a (\|) d` | same | `\|a ((b) c) d` |
| `\|a ((b) c) d` | `da(` | `a \| d` | same | `\|a ((b) c) d` |
| `"\|a (b\nc) d"` | `di(` | `a (\|) d` | same | `"\|a (b\nc) d"` |

`the_pair_after_the_cursor_may_be_on_a_later_line`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `"\|a\nb (c) d"` | `di(` | `"a\nb (\|) d"` | same | `"\|a\nb (c) d"` |
| `"\|a\n\n\nb (c) d"` | `da(` | `"a\n\n\nb \| d"` | same | `"\|a\n\n\nb (c) d"` |
| `"\|a {\n  x\n} b"` | `di{` | `"a {\n\|} b"` | same | `"\|a {\n  x\n} b"` |
| `"\|a {\n  x\n} b"` | `da{` | `a \| b` | same | `"\|a {\n  x\n} b"` |
| `"\|a\n{\n  x\n}"` | `di{` | `"a\n{\n\|}"` | same | `"\|a\n{\n  x\n}"` |
| `"\|a\n{\n  x\n}"` | `ci{X<esc>` | `"a\n{\n\|X\n}"` | same | `"\|Xa\n{\n  x\n}"` |

`the_look_forward_counts_from_after_the_cursors_char`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `a b\|) (c)` | `di(` | `a b) (\|)` | same | `a b\|) (c)` |
| `a \|b ] (c)` | `di(` | `a b ] (\|)` | same | `a \|b ] (c)` |
| `a \|b (c))` | `di(` | `a b (\|))` | same | `a \|b (c))` |
| `\|a (b) c) (d)` | `di(` | `a (\|) c) (d)` | same | `\|a (b) c) (d)` |
| `\| )((b)a` | `di(` | ` )((\|)a` | same | `\| )((b)a` |

`a_bracket_object_finds_nothing_where_vim_finds_nothing`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `a (b) \|c d` | `di(` | `a (b) \|c d` | same | `a (b) \|c d` |
| `"a (b) \|c\nd"` | `da(` | `"a (b) \|c\nd"` | same | `"a (b) \|c\nd"` |
| `\|a b) (c) d` | `di(` | `\|a b) (c) d` | same | `\|a b) (c) d` |
| `"\|a\nb)\n(c)"` | `di(` | `"\|a\nb)\n(c)"` | same | `"\|a\nb)\n(c)"` |
| `(a) \|b ) (c)` | `di(` | `(a) \|b ) (c)` | same | `(a) \|b ) (c)` |
| `( \|a (b) c` | `di(` | `( \|a (b) c` | same | `( \|a (b) c` |
| `\|a (b (c) d` | `di(` | `\|a (b (c) d` | same | `\|a (b (c) d` |
| `a \|b ((c)` | `di(` | `a \|b ((c)` | same | `a \|b ((c)` |
| `\|a "(" (b)` | `di(` | `\|a "(" (b)` | same | `\|a "(" (b)` |
| `\|a ")" (b)` | `di(` | `\|a ")" (b)` | same | `\|a ")" (b)` |

`a_count_takes_the_first_pair_that_deep_after_the_cursor`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `\|a ((b) c) d` | `d2i(` | `a ((\|) c) d` | same | `\|a ((b) c) d` |
| `\|a ((b) c) d` | `2di(` | `a ((\|) c) d` | same | `\|a ((b) c) d` |
| `\|a ((b) c) d` | `d2a(` | `a (\| c) d` | same | `\|a ((b) c) d` |
| `\|a (((b))) d` | `d3i(` | `a (((\|))) d` | same | `\|a (((b))) d` |
| `\|a (((b))) d` | `d4i(` | `\|a (((b))) d` | same | `\|a (((b))) d` |
| `\|a (b) (c) d` | `d2i(` | `\|a (b) (c) d` | same | `\|a (b) (c) d` |
| `\|a (b) ((c)) d` | `d2i(` | `a (b) ((\|)) d` | same | `\|a (b) ((c)) d` |
| `\|a (x) (y(b)) d` | `d2i(` | `a (x) (y(\|)) d` | same | `\|a (x) (y(b)) d` |
| `\|a ((b) (c)) d` | `d2i(` | `a ((\|) (c)) d` | same | `\|a ((b) (c)) d` |
| `\|a ((b) c) (d) e` | `d3i(` | `\|a ((b) c) (d) e` | same | `\|a ((b) c) (d) e` |
| `(\|a ((b) c) d)` | `d2i(` | `(\|a ((b) c) d)` | same | `(\|a ((b) c) d)` |
| `(x) \|a ((b) c) d` | `d2i(` | `(x) a ((\|) c) d` | same | `(x) \|a ((b) c) d` |

`y_takes_the_pair_after_the_cursor`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `a \|b (c) d` | `yi(P` | `a b (\|cc) d` | same | `a \|b (c) d` |
| `a \|b (c) d` | `ya(P` | `a b (c\|)(c) d` | same | `a \|b (c) d` |

`dot_repeats_the_look_forward_from_the_new_cursor`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `\|x (a) y (b)` | `da(.` | `x  y\| ` | same | `\|x (a) y (b)` |
| `\|x (a) y (b) z (c)` | `da(..` | `x  y  z\| ` | same | `\|x (a) y (b) z (c)` |
| `\|x (a) y (b)` | `di(w.` | `x () y (\|)` | same | `x (\|) y (b)` |
| `\|x (a) y (b)` | `di(.` | `x (\|) y (b)` | same | `\|x (a) y (b)` |
| `\|x (a) y (b)` | `da(3.` | `x \| y (b)` | same | `\|x (a) y (b)` |
| `\|x (a) y (b) (c)` | `di(ww2.` | `x () y \|(b) (c)` | same | `x (\|a) y (b) (c)` |

`a_visual_bracket_object_from_one_char_takes_the_pair_after_it`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `a \|b (c) d` | `vi(` | `a b (^c\|) d` | same | `a ^b\| (c) d` |
| `a \|b (c) d` | `va(` | `a b ^(c)\| d` | same | `a ^b\| (c) d` |
| `\|a ((b) c) d` | `v2a(` | `a (^(b)\| c) d` | same | `^a\| ((b) c) d` |
| `\|a ((b) c) d` | `v2i(` | `a ((^b\|) c) d` | same | `^a\| ((b) c) d` |
| `\|a (b) c` | `v2a(` | `^a\| (b) c` | same | `^a\| (b) c` |
| `"\|a b\n(c)"` | `vla(` | `"a b\n^(c)\|"` | same | `"^a \|b\n(c)"` |
| `"\|a b\n(c)"` | `vli(` | `"a b\n(^c\|)"` | same | `"^a \|b\n(c)"` |
| `\|a () b` | `vi(` | `^a\| () b` | same | `^a\| () b` |
| `\|a () b` | `va(` | `a ^()\| b` | same | `^a\| () b` |
| `a \|b (c) d` | `vi(d` | `a b (\|) d` | same | `a \| (c) d` |
| `a \|b (c) d` | `va(d` | `a b \| d` | same | `a \| (c) d` |

`a_visual_bracket_object_with_no_pair_out_takes_the_pair_after_the_start`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `f(a(b\|c)d)e` | `va(a(a(` | `f(a^(bc)\|d)e` | same | `f^(a(bc)d)\|e` |
| `f(a(b\|c)d)e` | `va(a(a(a(` | `f^(a(bc)d)\|e` | same | `f^(a(bc)d)\|e` |
| `f(a(b\|c)d)e` | `vi(i(i(` | `f(^a(bc)d\|)e` | same | `f(^a(bc)d\|)e` |
| `f(a(b\|c)d)e` | `va(a(a(i(` | `f(^a(bc)d\|)e` | same | `f^(a(bc)d)\|e` |
| `\|a (b) c` | `vla(` | `a ^(b)\| c` | same | `^a \|(b) c` |
| `\|a (b) c` | `vli(` | `a (^b\|) c` | same | `^a \|(b) c` |
| `\|a (b) c` | `vllla(` | `a ^(b)\| c` | same | `^a (b\|) c` |
| `\|a ((b) cc) d` | `v10la(` | `a ^((b) cc)\| d` | same | `^a ((b) cc) \|d` |
| `\|a ((b) cc) d` | `vl2i(` | `a ((^b\|) cc) d` | same | `^a \|((b) cc) d` |
| `a\|b (c) (d)` | `v3la(` | `ab ^(c)\| (d)` | same | `a^b (c\|) (d)` |
| `\|a (bb) c` | `v3li(` | `a (^bb\|) c` | same | `^a (b\|b) c` |
| `\|a (b) c` | `v4li(` | `a (^b\|) c` | same | `^a (b)\| c` |
| `\|a (bb) c` | `v4li(` | `^a (bb\|) c` | same | `^a (bb\|) c` |
| `\|a (bb) c` | `v5li(` | `^a (bb)\| c` | same | `^a (bb)\| c` |
| `\|a ((b) cc) d` | `v10li(` | `^a ((b) cc) \|d` | same | `^a ((b) cc) \|d` |
| `\|a ) ((bb)) c` | `v7li(` | `^a ) ((bb\|)) c` | same | `^a ) ((bb\|)) c` |
| `\|a ) ((bb)) c` | `v7la(` | `a ) (^(bb)\|) c` | same | `^a ) ((bb\|)) c` |
| `a\|b (c) (d)` | `vl2a(` | `a^b \|(c) (d)` | same | `a^b \|(c) (d)` |
| `\|a (b) c` | `vlo2a(` | `\|a ^(b) c` | same | `\|a ^(b) c` |
| `f(a(b\|c)d)e` | `va(a(a(d` | `f(a\|d)e` | same | `f\|e` |
| `f(a(b\|c)d)e` | `vi(i(i(d` | `f(\|)e` | same | `f(\|)e` |

`a_bracket_object_on_an_empty_pair_after_the_cursor_finds_nothing`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `\|a () b` | `di(` | `a (\|) b` | `\|a () b` | `\|a () b` |
| `\|a () b` | `ci(X<esc>` | `a (\|X) b` | `\|Xa () b` | `\|Xa () b` |
| `\|a () b` | `da(` | `a \| b` | same | `\|a () b` |
| `"\|a\n(\n)"` | `di(` | `"a\n(\n\|)"` | `"\|a\n(\n)"` | `"\|a\n(\n)"` |
| `"\|a\n(\n)"` | `ci(X<esc>` | `"a\n(\n\|X)"` | `"\|Xa\n(\n)"` | `"\|Xa\n(\n)"` |

`an_a_bracket_object_across_lines_stays_charwise`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `"\|a\n (\nb\n)\nc"` | `da(` | `"a\n\|c"` | `"a\n\| \nc"` | `"\|a\n (\nb\n)\nc"` |

`dot_repeats_a_change_that_found_nothing`:

| Text | Keys | Vim 9.1 | Helm with T-115 | Helm at `23b1862` |
| --- | --- | --- | --- | --- |
| `\|a) b (c)` | `da(W.` | `a) \|b (c)` | `a) b\| ` | `a) \|b (c)` |

Rows at 1 MiB, each `di(` unless it says otherwise. `M` is 1 MiB, and `x…` is that many `x`s. Lengths are bytes after the command.

| Text | Vim 9.1 | Helm with T-115 |
| --- | --- | --- |
| `\|a`, `x…` (`M - 4`), `(b)`: `)` on the window's last byte | `M - 1` | `M - 1` |
| `\|a`, `x…` (`M - 3`), `(b)`: `)` at the window's end | `M` | `M + 1`, no pair |
| `\|a`, `x…` (`M`), `(b)`: both brackets past the window | `M + 3` | `M + 4`, no pair |
| `\|a (`, `x…` (`M - 6`), `(b))` | `4`, `a ()` | `M + 1`, no pair |
| the same, `d2i(` | `M` | `M` |
| `\|a (`, `x…` (`M - 5`), `(b))`, `d2i(` | `M + 1` | `M + 2`, no pair |
| `\|a(`, `x…` (`M - 3`), `é)` or `中)` | `3`, `a()` | `M + 2` or `M + 3`, no pair |
| `\|a(`, `x…` (`M - 5`), `é)` | `3`, `a()` | `3`, `a()` |
| `(`, `x…` (`M`), `\|a (b))` | `2`, `()` | `M + 6`, deletes `b` |
| `(`, `x…` (`M`), `\|a (b)` | `M + 6`, no pair | `M + 5`, deletes `b` |
| `(`, `x…` (`M`), `\|a (b)`, `vla(d` | `M + 4`, deletes `a ` | `M + 3`, deletes `(b)` |

Beyond the table, four runs of 3,000 random cases each compared Helm with Vim, on texts of 1 to 16 chars from `(`, `)`, `a`, `b`, spaces and, in some, `[` and `]` or line breaks. No text had an empty pair `()` to start with. The scripts and results stayed in the scratch directory and are not in the PR.

| Run | Keys | Vim's result reached by T-115 | Still differ |
| --- | --- | --- | --- |
| One line | `di(`, `da(`, `d2i(`, `d2a(`, `2di(`, `d3i(`, `ci(X<Esc>`, `dib`, `da)`, `di[`, `da]` | 66 | 222, every one a `ci(` that finds nothing |
| One line, visual | `v`, up to three of `h`, `l`, `o`, one to three of `i(`, `a(`, `2i(`, `2a(`, `ib`, `a)`, then `d` | 156 | 0 |
| Lines, no blanks | both of the above, without `.` | 76 | 101 `ci(` that find nothing, and 18 whose pair has a line break right before `)` |
| One line, `.` | `di(.`, `da(.`, `di(w.`, `da(w.`, `di(2.`, `d2i(.`, `di(ww.`, `da(W.` | 94 | 48, every one where the first object finds nothing |

What the remaining differences are:

- A `ci(` that finds nothing types where the cursor is here and does nothing in Vim. That is T-109's rule that a `c` whose motion finds nothing still enters insert mode, listed in `vim.rs`.
- The 18 with a line break before `)` are the two kept differences on line breaks: an inside of only a line break counts as empty here, and in a visual mode Vim selects that line break where Helm stops before it (T-108).
- In all 48 `.` cases, the first object finds nothing in both, so Vim's `.` has no change to repeat, and Helm's `.` runs the failed object again from the new cursor (open question 1).

In the visual run, the cursor's line was padded with `zzzz` so that `l` never reaches its end. Vim's visual `l` can move past a line's last char, where Helm never puts a visual end (T-108), and an earlier run without the padding differed only there.

### Differences found, kept

Each is listed under "Measured against Vim" in `vim.rs`:

- The 1 MiB cap holds for a pair after the cursor (grant item 1).
- An opening bracket further back than the window doesn't stop the look forward (open question 5).
- An `i` object whose pair is empty, or has only a line break inside, finds nothing here. Vim moves the cursor onto the closing bracket, and `c` types between the brackets. T-109's rule, now reached from before the pair too.
- Vim's `:help d` exception makes `da(` linewise when only blanks are before `(` and after `)` on their lines. T-111 kept this difference for motions, and it holds for `a` objects, now from before the pair too.
- A change whose object finds nothing is still the last change here, so `.` runs it again (open question 1).

## Acceptance tests

| File | What it proves |
| --- | --- |
| `crates/helm-editor/tests/vim_t115.rs` (17, new) | The rows above: the pair after the cursor for each bracket kind, on the same line and later lines, with the block rule, from after the cursor's char, with counts, under `y`, with `.`, in visual mode from one char and from a longer selection, at several cursors, and where Vim finds nothing. Three test the window: a pair after the cursor that ends just inside and just outside it, a count that shares it, and a multi-byte char across its end. Four pin kept differences: the floor, the empty inside, the charwise `da(` and `.` after a failed object. 16 fail at `23b1862`. The one that passes there, `a_bracket_object_finds_nothing_where_vim_finds_nothing`, guards against looking forward where Vim doesn't. |
| `crates/helm-editor/tests/vim_t114.rs` | One row changes under grant item 2, as point 5 of "The work" shows. |

Every other existing test passes unchanged.

## Performance budget

The look forward reads at most to the window's end, so a bracket object still reads at most 2 MiB per cursor: 1 MiB back and 1 MiB forward. Every benchmark other than the one below stays within the default 5% gate in `budgets.toml`. No budget changes.

`vim_objects/di_paren_no_pair_10mb` can't stay as it is. Its cursor starts the comment line `    // 中文注释: 编辑器`, and the next line is `    println!("{café} 😀 done");`. With T-115, `di(` takes that pair: the first iteration deletes `"{café} 😀 done"`, the benchmark's assertion "di( finds no pair and edits nothing" fails, and `cargo bench` panics at `vim_objects.rs:252`. This was checked locally with `cargo bench -p helm-bench --locked --bench vim_objects -- --test`.

### Proposal for grant item 3

Rename the benchmark to `di_paren_no_pair_either_way_10mb`, and run it on a copy of the text with every `(` and `)` made a space, at the same cursor. Neither scan then finds a bracket, so it measures the new worst case of one bracket object: the scan back reads 1 MiB and finds no opening bracket, then the look forward reads 1 MiB and finds none. Its assertions stay: `di(` edits nothing and the cursor stays. The 10 MiB text the other benchmarks use doesn't change. The blanked copy is a second buffer in the same set, made outside the timed code.

```diff
--- a/crates/helm-bench/benches/vim_objects.rs
+++ b/crates/helm-bench/benches/vim_objects.rs
@@ -6,9 +6,12 @@
 //! to the changed buffer, selections and session, not drawing or input
 //! delay. None has a target: T-109's task file sets none.
 //!
-//! `di_paren_no_pair_10mb` measures the worst case behind open question 6
-//! of `tasks/109-vim-objects.md`: a bracket object with no enclosing pair
-//! scans 1 MiB of the text before the cursor, the cap T-114 set.
+//! `di_paren_no_pair_either_way_10mb` measures the worst case behind open
+//! question 6 of `tasks/109-vim-objects.md`: a bracket object that finds
+//! no pair reads 1 MiB of the text before the cursor, the cap T-114 set,
+//! and then 1 MiB after it for a pair after the cursor (T-115). It runs on
+//! a copy of the text with every `(` and `)` made a space, so neither scan
+//! finds a bracket.
 
 use std::hint::black_box;
 
@@ -109,6 +112,7 @@
     let text = build_text();
     let mut set = BufferSet::new();
     let id = set.add(Buffer::from(text.as_str()));
+    let no_paren_id = set.add(Buffer::from(text.replace(['(', ')'], " ").as_str()));
     let format = FileFormat {
         bom: false,
         line_endings: LineEndings::count(&text),
@@ -244,13 +248,16 @@
         )
     });
 
-    let mut editor = editor_at(&middle_comment);
-    let version = set.version(id);
-    group.bench_function("di_paren_no_pair_10mb", |bench| {
+    // The blanked copy has the same bytes everywhere but its brackets, so
+    // `middle_comment` is the same cursor in it.
+    let mut editor = Editor::new(no_paren_id, format);
+    editor.set_selections(middle_comment.clone());
+    let version = set.version(no_paren_id);
+    group.bench_function("di_paren_no_pair_either_way_10mb", |bench| {
         bench.iter(|| run(&mut editor, &mut set, &mut session, &di_paren))
     });
     assert_eq!(
-        set.version(id),
+        set.version(no_paren_id),
         version,
         "di( finds no pair and edits nothing"
     );
```

Nothing else in the file changes. Khakha granted this diff on 6 December 2026 ("Khakha's grant for the benchmark and the answers", above), and it landed as written. `cargo bench -p helm-bench --locked --bench vim_objects -- --test` runs every benchmark in the file, the renamed one included.

**Why rename it.** CI runs each side's own copy of the bench file, and `bench-compare` compares a benchmark only with the same name on base. With the old name, head's 2 MiB of reading would be compared with base's 1 MiB and fail the 5% gate for work that differs on purpose. With a new name, `bench-compare` lists `di_paren_no_pair_10mb` as removed and `di_paren_no_pair_either_way_10mb` as new, and gates neither on this PR. Later PRs gate the new one. The PR would report the new benchmark's CI criterion means from the bench job's artifact, with no base to compare.

**What to expect.** Local, not CI, and not criterion: in a release build of a scratch test that runs `di(` 60 times through the Vim keymap on the same blanked 10 MiB text at the same kind of cursor, the median was 1.57 ms with T-115 and 0.85 ms at `23b1862`, which reads only the 1 MiB back. Both are under NF-1's 5 ms keypress budget.

**Rejected:**

- Keep the name and text, and accept the change. The benchmark would then time `di(` on the empty pair it leaves after its first iteration, which reads a few bytes, and the final check that the text is unchanged would fail.
- Keep the name with the blanked text. The 5% gate would fail on this PR, as above.
- Move the cursor to a place with no pair after it in the current text. Every 7-line block has a pair in `fn main()`, so there is none within 1 MiB.

## Out of scope

- Quote, word and paragraph objects (grant item 1).
- The kept differences above. The empty inside is T-109's rule, the charwise `da(` is T-111's choice, and `c` that finds nothing entering insert mode is T-109's rule.
- Grant item 5's comment edits, until Khakha confirms the item.

## Open questions for Khakha

The last sentence of grant item 5 asks for these. Each has Vim 9.1's measured result. On 6 December 2026 Khakha accepted every default, so each is now the rule this task follows.

1. **`.` after an object that found nothing.** Helm records a change whose object finds nothing as the last change, so `.` runs it again. Vim's `.` runs the last change that did something. From `x` in `xyz (a`, `xda(.` leaves `z (a` in Vim and `yz (a` here. This was true before T-115, but forward search makes the replay find a pair more often: from `a` in `a) b (c)`, `da(W.` leaves `a) b ` here, and in Vim only moves the cursor to `b`. Default: keep Helm's rule and list it in `vim.rs`. Following Vim would change `.` for every command, not only objects, so it would need its own task.
2. **Counts.** The grant says "the next pair after it". With a count, Vim takes the first opening bracket that brings the count to `n`, as in point 1 of "The work": `d2i(` from `a` in `a ((b) c) d` leaves `a ((|) c) d`, `d2i(` in `a (b) (c) d` finds nothing, and `d2i(` from `a` in `(a ((b) c) d)`, with one pair around the cursor, finds nothing without looking forward. `2di(` acts as `d2i(`. Default: Vim's rule, as implemented.
3. **Visual selections.** From a selection longer than one char, Vim takes the pair after its first char and doesn't move out from it for `i`: `v4li(` from `a` in `a (bb) c` keeps the selection, and `v4li(` from `a` in `a (b) c` selects `b`. `vlo2a(` from `a` in `a (b) c`, which selects `a ` with the cursor on `a`, finds no second pair and keeps the selection. Default: Vim's rule, as implemented.
4. **Several cursors.** Vim has one cursor, so this is Helm's choice: each cursor looks forward on its own, and cursors whose ranges overlap are joined. From `x` and `y` in `x (a) y (b)`, `di(` leaves `x () y ()`. From `a` and `b` in `a b (c) d`, `di(` leaves `a b () d` with one cursor. Default: as implemented.
5. **An opening bracket past the window's start.** The scan back stops 1 MiB before the cursor, so Helm doesn't see an unmatched `(` further back and looks forward. With `(`, then 1 MiB of `x`, then `a (b))`, `di(` from `a` empties the outer pair in Vim and deletes `b` here. Without the last `)`, Vim finds nothing and Helm still deletes `b`. Default: keep it, as it follows from T-114's cap, and list it in `vim.rs`.
