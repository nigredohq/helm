#![cfg(target_os = "macos")]
//! T-211 acceptance tests: Vim's `:w`, `:q`, `:e` and the `+` register in the
//! window, under GPUI's test support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::fs;
use std::path::{Path, PathBuf};

use gpui::{Entity, TestAppContext, VisualTestContext};
use helm_ui::RunOptions;
use helm_ui::test_support::{
    RootView, copy_elsewhere, modified, open_window, question, status, text, title, use_vim,
};
use tempfile::TempDir;

struct Fixture<'a> {
    _dir: TempDir,
    path: PathBuf,
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

/// The window on a file holding `one\n`, in Vim's normal mode.
fn open(cx: &mut TestAppContext) -> Fixture<'_> {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    fs::write(&path, "one\n").expect("write");
    let options = RunOptions {
        path: Some(path.clone()),
        ..RunOptions::default()
    };
    let window = cx.update(|cx| open_window(cx, options));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    view.update(cx, |view, _| use_vim(view));
    cx.run_until_parked();
    Fixture {
        _dir: dir,
        path,
        view,
        cx,
    }
}

impl Fixture<'_> {
    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    /// Runs `line` on the command line, with `path` after it.
    fn run(&mut self, line: &str, path: Option<&Path>) {
        self.press(":");
        self.cx.simulate_input(line);
        if let Some(path) = path {
            let path = path.to_str().expect("UTF-8");
            self.cx.simulate_input(&format!(" {path}"));
        }
        self.press("enter");
    }

    fn read<T>(&self, read: impl FnOnce(&RootView) -> T) -> T {
        self.view.read_with(self.cx, |view, _| read(view))
    }

    fn status(&self) -> Option<String> {
        self.read(|view| status(view).map(str::to_owned))
    }

    fn windows(&mut self) -> usize {
        self.cx.run_until_parked();
        self.cx.windows().len()
    }
}

fn on_disk(path: &Path) -> String {
    fs::read_to_string(path).expect("read")
}

#[gpui::test]
fn w_saves(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.press("x");
    assert!(f.read(modified));
    f.run("w", None);
    assert_eq!(on_disk(&f.path), "ne\n");
    assert!(!f.read(modified));
}

#[gpui::test]
fn cmd_s_saves_after_a_half_typed_command(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.press("x d cmd-s");
    assert_eq!(on_disk(&f.path), "ne\n");
    assert_eq!(f.read(text), "ne\n");
}

#[gpui::test]
fn w_with_a_path_saves_there_but_replaces_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.press("x");
    let other = f.path.with_file_name("other.txt");
    fs::write(&other, "theirs").expect("write");
    f.run("w", Some(&other));
    assert_eq!(on_disk(&other), "theirs");
    assert!(f.read(modified));
    let error = f.status().expect("an error");
    assert_eq!(
        error,
        "Couldn't save other.txt: the file exists. Add ! to replace it"
    );

    f.run("w!", Some(&other));
    assert_eq!(on_disk(&other), "ne\n");
    assert_eq!((f.status(), f.read(title)), (None, "other.txt".into()));

    // Now it is the buffer's own file.
    f.press("x");
    f.run("w", Some(&other));
    assert_eq!(on_disk(&other), "e\n");

    let new = f.path.with_file_name("new.txt");
    f.run("w", Some(&new));
    assert_eq!(on_disk(&new), "e\n");
    assert_eq!(on_disk(&f.path), "one\n");
}

#[gpui::test]
fn a_refused_wq_closes_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let other = f.path.with_file_name("other.txt");
    fs::write(&other, "theirs").expect("write");
    f.run("wq", Some(&other));
    assert_eq!((f.windows(), on_disk(&other)), (1, "theirs".into()));
    assert!(f.status().is_some());
}

#[gpui::test]
fn q_asks_about_changes_and_q_bang_does_not(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.press("x");
    f.run("q", None);
    let asked = f.read(question);
    assert_eq!(
        asked.as_deref(),
        Some("Save changes to file.txt before closing?")
    );
    f.press("escape");
    assert_eq!((f.read(question), f.windows()), (None, 1));
    f.press(": q !");
    f.cx.simulate_keystrokes("enter");
    assert_eq!(f.windows(), 0);
}

#[gpui::test]
fn e_bang_reloads(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.press("x");
    fs::write(&f.path, "theirs\n").expect("write");
    f.run("e!", None);
    assert_eq!(f.read(text), "theirs\n");
    assert!(!f.read(modified));
}

#[gpui::test]
fn the_plus_register_is_the_clipboard(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.press("\" + y y");
    let copied = f.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("one\n"));

    f.cx.deactivate_window();
    f.view
        .update(f.cx, |view, cx| copy_elsewhere(view, "two", cx));
    f.cx.update(|window, _| window.activate_window());
    f.cx.run_until_parked();
    f.press("\" + p");
    assert_eq!(f.read(text), "otwone\n");
}
