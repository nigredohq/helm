//! Which thread is the UI thread, so a debug build can catch a blocking call
//! on it (NF-9, T-207 Part 2).
//!
//! `helm-ui` calls [`mark`] once, on GPUI's main thread, before it opens a
//! window. [`crate::file::load`] and [`crate::file::save`] call [`assert_not`]
//! first.

/// Marks the calling thread as the UI thread, for as long as it runs.
pub fn mark() {
    todo!()
}

/// Whether the calling thread is marked.
pub fn is_marked() -> bool {
    todo!()
}

/// Panics in a debug build if the calling thread is marked. `call` is the
/// blocking function's name, for the message. Does nothing in a release build.
#[track_caller]
pub fn assert_not(_call: &str) {
    todo!()
}
