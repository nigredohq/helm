#![cfg(target_os = "macos")]
//! T-207: requests made while a load, a save or the prompt is still going,
//! under GPUI's test support. They run in order, and the first that fails
//! drops the rest, as `helm_editor::Request` says.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::fs;
use std::path::{Path, PathBuf};

use gpui::{Entity, KeyDownEvent, Keystroke, TestAppContext, VisualTestContext, px, size};
use helm_editor::Request;
use helm_ui::RunOptions;
use helm_ui::test_support::{
    RootView, frames_drawn, open_error, open_window, question, requests, status, text, title,
};
use tempfile::TempDir;

const CLOSE: Request = Request::Close { force: false };
const SAVE: Request = Request::Save {
    path: None,
    force: false,
};

fn save_as(path: &Path) -> Request {
    Request::Save {
        path: Some(path.to_owned()),
        force: false,
    }
}

struct Fixture<'a> {
    dir: TempDir,
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

/// The window on `file.txt` holding `bytes`, or on no file.
fn window<'a>(cx: &'a mut TestAppContext, bytes: Option<&[u8]>) -> Fixture<'a> {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = bytes.map(|bytes| {
        let path = dir.path().join("file.txt");
        fs::write(&path, bytes).expect("write");
        path
    });
    let options = RunOptions {
        path,
        ..RunOptions::default()
    };
    let window = cx.update(|cx| open_window(cx, options));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    Fixture { dir, view, cx }
}

impl Fixture<'_> {
    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn on_disk(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).expect("the file is there")
    }

    /// Sends `to_send` as one command would, before any worker runs.
    fn send(&mut self, to_send: impl Into<Vec<Request>>) {
        self.view.update_in(self.cx, |view, window, cx| {
            requests(view, to_send.into(), window, cx);
        });
    }

    fn finish(&mut self) {
        self.cx.run_until_parked();
    }

    fn read<R>(&self, read: impl FnOnce(&RootView) -> R) -> R {
        self.view.read_with(self.cx, |view, _| read(view))
    }

    fn status(&self) -> String {
        self.read(|view| status(view).unwrap_or_default().to_owned())
    }

    fn is_open(&self) -> bool {
        !self.cx.windows().is_empty()
    }
}

#[gpui::test]
fn a_failed_save_drops_the_requests_after_it(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.cx.simulate_keystrokes("x");
    let (bad, copy) = (f.path("missing/bad.txt"), f.path("copy.txt"));
    f.send([save_as(&bad), SAVE, save_as(&copy), CLOSE]);
    f.finish();
    assert!(f.is_open());
    assert_eq!(
        f.status(),
        "Couldn't save bad.txt: no such file or directory"
    );
    assert_eq!(f.on_disk("file.txt"), "text");
    f.cx.simulate_keystrokes("y cmd-s");
    assert_eq!(f.on_disk("file.txt"), "xytext", "typing works again");
    assert!(!copy.exists(), "no save was left behind");
}

#[gpui::test]
fn a_save_with_no_file_name_drops_the_requests_after_it(cx: &mut TestAppContext) {
    let mut f = window(cx, None);
    f.cx.simulate_keystrokes("x");
    let copy = f.path("copy.txt");
    f.send([SAVE, CLOSE]);
    f.finish();
    assert!(f.is_open());
    assert_eq!(f.read(question), None);
    f.send([save_as(&copy), CLOSE]);
    f.finish();
    assert!(!f.is_open());
    assert_eq!(f.on_disk("copy.txt"), "x");
}

/// What Vim's `:wq path` asks for.
#[gpui::test]
fn a_failed_save_as_keeps_an_unmodified_window_open(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    let bad = f.path("missing/bad.txt");
    f.send([save_as(&bad), CLOSE]);
    f.finish();
    assert!(f.is_open());
    assert_eq!(
        f.status(),
        "Couldn't save bad.txt: no such file or directory"
    );
}

#[gpui::test]
fn closing_while_another_file_fails_to_open_keeps_the_edits(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.cx.simulate_keystrokes("x");
    let binary = f.path("binary");
    fs::write(&binary, b"\xff").expect("write");
    let open = Request::Open {
        path: Some(binary),
        force: true,
    };
    f.send([open]);
    assert!(!f.cx.simulate_close());
    f.finish();
    assert!(f.is_open());
    assert!(f.status().starts_with("Couldn't open binary: "));
    f.cx.simulate_keystrokes("y");
    assert_eq!(f.read(text), "xytext", "typing works again");
    f.send([CLOSE]);
    f.finish();
    f.cx.simulate_keystrokes("enter");
    assert!(!f.is_open());
    assert_eq!(f.on_disk("file.txt"), "xytext");
}

#[gpui::test]
fn the_prompt_waits_for_the_saves_before_it(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b""));
    f.cx.update(|window, cx| {
        for key in ["a", "cmd-s", "b", "cmd-s", "c"] {
            let key = Keystroke::parse(key).expect("a valid key");
            window.dispatch_keystroke(key.with_simulated_ime(), cx);
        }
    });
    f.send([CLOSE]);
    assert_eq!(f.read(question), None, "the saves may leave nothing to ask");
    f.finish();
    assert!(!f.is_open());
    assert_eq!(f.on_disk("file.txt"), "abc");
}

#[gpui::test]
fn the_close_button_works_while_a_file_loads(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    let reload = Request::Open {
        path: None,
        force: false,
    };
    f.send([reload]);
    assert!(f.cx.simulate_close());
}

#[gpui::test]
fn an_edit_takes_the_place_of_the_launch_error(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"\xff"));
    let error = |view: &RootView| open_error(view).is_some();
    assert!(f.read(error));
    assert!(f.cx.debug_bounds("launch-error").is_some());
    let frames = f.read(frames_drawn);
    f.cx.simulate_keystrokes("x");
    assert!(!f.read(error));
    assert!(f.cx.debug_bounds("launch-error").is_none());
    assert!(f.read(frames_drawn) > frames, "the edit is drawn");
    let copy = f.path("copy.txt");
    f.send([save_as(&copy)]);
    f.finish();
    assert!(!f.read(error), "saving doesn't bring it back");

    let mut f = window(cx, Some(b"\xff"));
    let copy = f.path("copy.txt");
    f.send([save_as(&copy)]);
    f.finish();
    assert!(!f.read(error), "a buffer with a file has no error to show");
}

#[gpui::test]
fn the_title_names_a_file_once_its_text_is_there(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"one"));
    let other = f.path("other.txt");
    fs::write(&other, "two").expect("write");
    let open = Request::Open {
        path: Some(other),
        force: false,
    };
    f.send([open]);
    assert_eq!(
        f.read(|v| (title(v), text(v))),
        ("file.txt".into(), "one".into())
    );
    f.finish();
    assert_eq!(
        f.read(|v| (title(v), text(v))),
        ("other.txt".into(), "two".into())
    );
}

#[gpui::test]
fn a_held_return_does_not_answer_the_prompt(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.cx.simulate_keystrokes("x");
    f.send([CLOSE]);
    f.finish();
    let mut enter = KeyDownEvent {
        keystroke: Keystroke::parse("enter").expect("a valid key"),
        is_held: true,
    };
    f.cx.simulate_event(enter.clone());
    f.finish();
    assert!(f.is_open());
    assert!(f.read(question).is_some());
    enter.is_held = false;
    f.cx.simulate_event(enter);
    f.finish();
    assert!(!f.is_open());
    assert_eq!(f.on_disk("file.txt"), "xtext");
}

#[gpui::test]
fn the_prompts_buttons_fit_the_smallest_window(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.cx.simulate_resize(size(px(800.0), px(90.0)));
    f.cx.simulate_keystrokes("x");
    f.send([CLOSE]);
    f.finish();
    for button in ["Cancel", "Don't Save", "Save"] {
        let bounds = f.cx.debug_bounds(button).expect("it is drawn");
        assert!(
            bounds.top() >= px(0.0) && bounds.bottom() <= px(90.0),
            "{button}: {bounds:?}"
        );
    }
}

#[gpui::test]
fn the_prompts_buttons_fit_a_narrow_window(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.cx.simulate_resize(size(px(160.0), px(500.0)));
    f.cx.simulate_keystrokes("x");
    f.send([CLOSE]);
    f.finish();
    for button in ["Cancel", "Don't Save", "Save"] {
        let bounds = f.cx.debug_bounds(button).expect("it is drawn");
        assert!(
            bounds.left() >= px(0.0) && bounds.right() <= px(160.0),
            "{button}: {bounds:?}"
        );
    }
}

/// `:e file.txt` in file.txt is a reload, whatever the request calls it.
#[gpui::test]
fn opening_the_windows_own_deleted_file_keeps_its_text(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    let path = f.path("file.txt");
    fs::remove_file(&path).expect("remove");
    let open = Request::Open {
        path: Some(path),
        force: false,
    };
    f.send([open]);
    f.finish();
    assert_eq!(f.read(text), "text");
    assert!(f.status().starts_with("Couldn't open file.txt: "));
}

#[gpui::test]
fn the_close_button_waits_for_a_save_behind_a_load(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    let reload = Request::Open {
        path: None,
        force: false,
    };
    let copy = f.path("copy.txt");
    f.send([reload, save_as(&copy)]);
    assert!(!f.cx.simulate_close());
    f.finish();
    assert!(!f.is_open());
    assert_eq!(f.on_disk("copy.txt"), "text");
}
