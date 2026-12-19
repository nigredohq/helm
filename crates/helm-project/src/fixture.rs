//! The 10,000-line text that Phase 2's tests and benchmarks share (T-202).
//!
//! It lives here rather than in `helm-bench` because `helm-ui`'s tests need
//! it too, and `helm-ui` can't depend on `helm-bench`. T-202's benchmarks,
//! T-204, T-206, T-207 and T-213 all call [`lines_10k`]. There is no second
//! generator.

/// Number of lines in [`lines_10k`].
pub const LINES_10K: usize = 10_000;

/// The shared 10,000-line text.
///
/// [`LINES_10K`] lines, each ending in LF, so the text ends in LF and has
/// no CR. Lines are about 51 bytes each, about 510 KB in all, of Rust-like
/// ASCII. In every block of 100 lines, one line holds `中文` and one holds
/// 😀, so the text has 100 of each and every other line is ASCII. The text
/// is the same on every call and every platform.
pub fn lines_10k() -> String {
    let mut text = String::with_capacity(51 * LINES_10K);
    for line in 0..LINES_10K {
        text.push_str(match line % 100 {
            98 => "    let label = \"中文\"; // two Chinese characters\n",
            99 => "    let emoji = '😀'; // a four-byte character\n",
            _ => "    let total = items.iter().sum::<usize>() + one;\n",
        });
    }
    text
}
