//! Which thread is the UI thread, so a debug build can catch a blocking call
//! on it (NF-9, T-207 Part 2).
//!
//! `helm-ui` calls [`mark`] once, on GPUI's main thread, before it opens a
//! window. [`crate::file::load`] and [`crate::file::save`] call [`assert_not`]
//! first.

use std::cell::Cell;

thread_local! {
    static IS_UI_THREAD: Cell<bool> = const { Cell::new(false) };
}

/// Marks the calling thread as the UI thread, for as long as it runs.
pub fn mark() {
    IS_UI_THREAD.set(true);
}

/// Whether the calling thread is marked.
pub fn is_marked() -> bool {
    IS_UI_THREAD.get()
}

/// Panics in a debug build if the calling thread is marked. `call` is the
/// blocking function's name, for the message. Does nothing in a release build.
#[track_caller]
pub fn assert_not(call: &str) {
    debug_assert!(!is_marked(), "{call} blocks, and this is the UI thread");
}
