#![cfg(target_os = "macos")]
//! T-207 acceptance tests: opening, editing, saving and closing one file in
//! the window, under GPUI's test support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use gpui::{Entity, Keystroke, Modifiers, TestAppContext, VisualTestContext};
use helm_editor::Request;
use helm_project::fixture::lines_10k;
use helm_ui::RunOptions;
use helm_ui::test_support::{
    RootView, file_format, open_error, open_window, question, request, status, text, title,
};
use tempfile::TempDir;

const CLOSE: Request = Request::Close { force: false };
const CLOSE_NOW: Request = Request::Close { force: true };

fn save_as(path: Option<&Path>) -> Request {
    Request::Save {
        path: path.map(Path::to_owned),
        force: false,
    }
}

fn open(path: Option<&Path>, force: bool) -> Request {
    Request::Open {
        path: path.map(Path::to_owned),
        force,
    }
}

struct Fixture<'a> {
    dir: TempDir,
    /// The file the window was opened with.
    path: PathBuf,
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

/// The window on `file.txt` in a new directory, holding `bytes`, or missing.
fn window<'a>(cx: &'a mut TestAppContext, bytes: Option<&[u8]>) -> Fixture<'a> {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    if let Some(bytes) = bytes {
        fs::write(&path, bytes).expect("write");
    }
    window_on(cx, dir, Some(path))
}

fn window_on(cx: &mut TestAppContext, dir: TempDir, path: Option<PathBuf>) -> Fixture<'_> {
    let options = RunOptions {
        path: path.clone(),
        ..RunOptions::default()
    };
    let window = cx.update(|cx| open_window(cx, options));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    Fixture {
        dir,
        path: path.unwrap_or_default(),
        view,
        cx,
    }
}

impl Fixture<'_> {
    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
    }

    /// Sends `requests` with nothing in between, so no worker runs until the
    /// last is sent, and then lets the workers finish.
    fn send(&mut self, requests: impl IntoIterator<Item = Request>) {
        self.view.update_in(self.cx, |view, window, cx| {
            for to_send in requests {
                request(view, to_send, window, cx);
            }
        });
        self.cx.run_until_parked();
    }

    /// Presses `keys` with no worker running in between.
    fn press_at_once(&mut self, keys: &str) {
        self.cx.update(|window, cx| {
            for key in keys.split(' ') {
                let key = Keystroke::parse(key).expect("a valid key");
                window.dispatch_keystroke(key.with_simulated_ime(), cx);
            }
        });
    }

    fn click(&mut self, button: &'static str) {
        let bounds = self.cx.debug_bounds(button).expect("the button is drawn");
        self.cx
            .simulate_click(bounds.center(), Modifiers::default());
    }

    fn read<R>(&self, read: impl FnOnce(&RootView) -> R) -> R {
        self.view.read_with(self.cx, |view, _| read(view))
    }

    fn text(&self) -> String {
        self.read(text)
    }

    fn title(&self) -> String {
        self.read(title)
    }

    fn status(&self) -> Option<String> {
        self.read(|view| status(view).map(str::to_owned))
    }

    fn question(&self) -> Option<String> {
        self.read(question)
    }

    fn on_disk(&self) -> Vec<u8> {
        fs::read(&self.path).expect("the file is there")
    }

    fn is_open(&mut self) -> bool {
        self.cx.run_until_parked();
        !self.cx.windows().is_empty()
    }

    fn another_file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.dir.path().join(name);
        fs::write(&path, bytes).expect("write");
        path
    }

    /// Makes the directory refuse new files, so a save fails.
    fn lock_directory(&self, locked: bool) {
        let mode = if locked { 0o555 } else { 0o755 };
        fs::set_permissions(self.dir.path(), fs::Permissions::from_mode(mode)).expect("chmod");
    }
}

/// Files with each kind of line break, and with a BOM.
fn files() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("10k lines", lines_10k().into_bytes()),
        ("CRLF", b"one\r\ntwo\r\n".to_vec()),
        ("lone CR", b"one\rtwo\r".to_vec()),
        ("mixed", b"one\r\ntwo\nthree\rfour".to_vec()),
        ("BOM", b"\xef\xbb\xbfone\r\ntwo\r\n".to_vec()),
        ("empty", Vec::new()),
    ]
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn a_save_writes_the_buffer_in_the_files_format(cx: &mut TestAppContext) {
    for (name, bytes) in files() {
        let mut f = window(cx, Some(&bytes));
        f.press("x enter y down z cmd-s");
        let (text, format) = f.read(|view| (text(view), file_format(view)));
        assert!(text.starts_with('x'), "{name}: the edit is there");
        assert_ne!(f.on_disk(), bytes, "{name}: the file changed");
        assert_eq!(f.on_disk(), format.encode(&text), "{name}");
        assert_eq!(f.status(), None, "{name}");
        assert_eq!(f.title(), "file.txt", "{name}");
    }
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn a_save_with_no_edits_leaves_the_bytes_unchanged(cx: &mut TestAppContext) {
    for (name, bytes) in files() {
        let mut f = window(cx, Some(&bytes));
        f.press("cmd-s");
        assert_eq!(f.on_disk(), bytes, "{name}");
        assert_eq!(f.status(), None, "{name}");
    }
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn the_first_save_creates_a_missing_file(cx: &mut TestAppContext) {
    let mut f = window(cx, None);
    assert_eq!((f.text(), f.title()), (String::new(), "file.txt".into()));
    assert!(!f.path.exists(), "opening creates nothing");
    f.press("h i cmd-s");
    assert_eq!(f.on_disk(), b"hi");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn the_marker_is_on_from_the_first_edit_to_the_save(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    assert_eq!(f.title(), "file.txt");
    f.press("right");
    assert_eq!(f.title(), "file.txt", "moving is no edit");
    f.press("x");
    assert_eq!(f.title(), "file.txt •");
    f.press("cmd-s");
    assert_eq!(f.title(), "file.txt");
    f.press("x cmd-z");
    assert_eq!(f.title(), "file.txt •", "undoing keeps it on");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn a_failed_save_shows_why_and_keeps_the_marker(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.lock_directory(true);
    f.press("cmd-s");
    let (status, title) = (f.status(), f.title());
    let row = f.cx.debug_bounds("status-row").expect("it is drawn");
    f.lock_directory(false);
    let error = "Couldn't save file.txt: permission denied";
    assert_eq!(status.as_deref(), Some(error));
    assert_eq!(title, "file.txt •");
    assert_eq!(f32::from(row.size.height), 36.0);
    assert_eq!(f.on_disk(), b"text");

    f.press("cmd-s");
    assert_eq!((f.status(), f.title()), (None, "file.txt".into()));
    assert_eq!(f.on_disk(), b"xtext");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn typing_during_a_save_stays_in_the_buffer(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b""));
    f.press("a");
    f.press_at_once("cmd-s b");
    f.cx.run_until_parked();
    assert_eq!(f.text(), "ab");
    assert_eq!(f.on_disk(), b"a", "the text when the save began");
    assert_eq!(f.title(), "file.txt •");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn a_save_during_a_save_writes_the_newer_text(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b""));
    f.press("a");
    f.press_at_once("cmd-s b cmd-s cmd-s c");
    f.cx.run_until_parked();
    assert_eq!(f.on_disk(), b"abc", "the text when the second save began");
    assert_eq!(f.title(), "file.txt");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn a_save_with_a_path_makes_it_the_buffers_file(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    let other = f.dir.path().join("other.txt");
    f.press("x");
    f.send([save_as(Some(&other))]);
    assert_eq!(fs::read(&other).expect("saved"), b"xtext");
    assert_eq!(f.on_disk(), b"text", "the first file is as it was");
    assert_eq!(f.title(), "other.txt");
    f.press("y cmd-s");
    assert_eq!(fs::read(&other).expect("saved"), b"xytext");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn a_buffer_with_no_file_cant_be_saved_until_it_gets_one(cx: &mut TestAppContext) {
    let mut f = window_on(cx, tempfile::tempdir().expect("temp dir"), None);
    assert_eq!(f.title(), "Helm");
    f.press("x cmd-s");
    let error = "Couldn't save: this buffer has no file name";
    assert_eq!(f.status().as_deref(), Some(error));
    assert_eq!((f.text(), f.title()), ("x".into(), "Helm •".into()));

    f.send([CLOSE]);
    let question = "Save changes before closing?";
    assert_eq!(f.question().as_deref(), Some(question));
    f.press("enter");
    assert!(f.is_open(), "the save failed");
    assert_eq!(f.status().as_deref(), Some(error));
    f.press("y");
    assert_eq!(f.text(), "xy", "typing works again");

    f.path = f.dir.path().join("new.txt");
    f.send([save_as(Some(&f.path.clone()))]);
    assert_eq!(f.on_disk(), b"xy");
    assert_eq!((f.status(), f.title()), (None, "new.txt".into()));
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn a_file_that_doesnt_open_at_launch_shows_why(cx: &mut TestAppContext) {
    for (name, error) in [
        (
            "directory",
            "Couldn't open directory: the path is a directory",
        ),
        ("binary", "Couldn't open binary: "),
        ("locked", "Couldn't open locked: permission denied"),
    ] {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join(name);
        match name {
            "directory" => fs::create_dir(&path).expect("mkdir"),
            "binary" => fs::write(&path, b"\xff\xfe\x00").expect("write"),
            _ => {
                fs::write(&path, b"text").expect("write");
                fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).expect("chmod");
            }
        }
        let mut f = window_on(cx, dir, Some(path));
        let shown = f.read(|view| open_error(view).map(str::to_owned));
        let shown = shown.expect("an error");
        assert!(shown.starts_with(error), "{name}: {shown}");
        assert_eq!((f.text(), f.title()), (String::new(), "Helm".into()));
        f.press("cmd-s");
        assert!(f.status().is_some(), "{name}: no path to save to");
    }
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn keys_do_nothing_until_the_file_has_loaded(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.view.update_in(f.cx, |view, window, cx| {
        request(view, open(None, false), window, cx);
    });
    f.press_at_once("x cmd-s");
    f.cx.run_until_parked();
    assert_eq!((f.text(), f.title()), ("text".into(), "file.txt".into()));
    f.press("x");
    assert_eq!(f.text(), "xtext");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn open_replaces_the_buffer(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"one\n"));
    f.press("down");
    let other = f.another_file("other.txt", b"\xef\xbb\xbftwo\r\n");
    f.send([open(Some(&other), false)]);
    assert_eq!(
        (f.text(), f.title()),
        ("two\r\n".into(), "other.txt".into())
    );
    f.press("x cmd-s");
    assert_eq!(fs::read(&other).expect("saved"), b"\xef\xbb\xbfxtwo\r\n");
    assert_eq!(f.on_disk(), b"one\n");
    f.press("cmd-z cmd-z cmd-z");
    assert_eq!(f.text(), "two\r\n", "undo stops at this file's text");

    f.send([open(Some(&f.dir.path().join("missing.txt")), true)]);
    assert_eq!((f.text(), f.title()), (String::new(), "missing.txt".into()));
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn open_with_no_path_reloads_the_file(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"one"));
    fs::write(&f.path, "two").expect("write");
    f.send([open(None, false)]);
    assert_eq!((f.text(), f.title()), ("two".into(), "file.txt".into()));
    f.press("x");
    f.send([open(None, true)]);
    assert_eq!(f.text(), "two", "force drops the edit");
    assert_eq!(f.title(), "file.txt");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn an_open_that_fails_keeps_the_buffer(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    let binary = f.another_file("binary", b"\xff");
    f.send([open(Some(&binary), true)]);
    let shown = f.status().expect("an error");
    assert!(shown.starts_with("Couldn't open binary: "), "{shown}");
    assert_eq!((f.text(), f.title()), ("xtext".into(), "file.txt •".into()));

    fs::remove_file(&f.path).expect("remove");
    f.send([open(None, true)]);
    let error = "Couldn't open file.txt: no such file or directory";
    assert_eq!(f.status().as_deref(), Some(error));
    assert_eq!(f.text(), "xtext", "reloading a deleted file");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn open_asks_about_a_modified_buffer(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"one"));
    let other = f.another_file("other.txt", b"two");
    f.press("x");
    f.send([open(Some(&other), false)]);
    let question = "Save changes to file.txt before opening other.txt?";
    assert_eq!(f.question().as_deref(), Some(question));
    assert_eq!(f.text(), "xone");
    f.press("enter");
    assert_eq!(f.on_disk(), b"xone");
    assert_eq!((f.text(), f.title()), ("two".into(), "other.txt".into()));
    assert_eq!(f.question(), None);

    f.press("x");
    f.send([open(None, false)]);
    let question = "Save changes to other.txt before reloading?";
    assert_eq!(f.question().as_deref(), Some(question));
    f.click("Don't Save");
    f.cx.run_until_parked();
    assert_eq!((f.text(), f.title()), ("two".into(), "other.txt".into()));
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn close_closes_an_unmodified_buffer(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.send([CLOSE]);
    assert!(!f.is_open());

    let f = window(cx, Some(b"text"));
    assert!(f.cx.simulate_close(), "the close button may close it");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn a_forced_close_drops_the_edits(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.send([CLOSE_NOW]);
    assert!(!f.is_open());
    assert_eq!(f.on_disk(), b"text");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn the_close_button_asks_about_a_modified_buffer(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    assert!(!f.cx.simulate_close());
    f.cx.run_until_parked();
    let question = "Save changes to file.txt before closing?";
    assert_eq!(f.question().as_deref(), Some(question));
    assert!(!f.cx.simulate_close(), "a second click changes nothing");
    assert_eq!(f.question().as_deref(), Some(question));
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn return_saves_and_closes(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.send([CLOSE]);
    f.press("enter");
    assert!(!f.is_open());
    assert_eq!(f.on_disk(), b"xtext");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn escape_cancels_and_typing_doesnt_reach_the_editor(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.send([CLOSE]);
    f.press("y down cmd-z cmd-s space");
    assert_eq!(f.text(), "xtext");
    assert_eq!(f.on_disk(), b"text");
    assert!(f.question().is_some());
    f.press("escape");
    assert_eq!(f.question(), None);
    assert!(f.is_open());
    f.press("y");
    assert_eq!(f.text(), "xytext");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn the_prompts_buttons_work(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.send([CLOSE]);
    let [cancel, dont_save, save] = ["Cancel", "Don't Save", "Save"]
        .map(|button| f.cx.debug_bounds(button).expect("it is drawn"));
    assert!(cancel.right() < dont_save.left(), "Cancel is on the left");
    assert!(dont_save.right() < save.left(), "Save is last");
    f.click("Cancel");
    assert_eq!(f.question(), None);
    assert!(f.is_open());

    f.send([CLOSE]);
    f.click("Don't Save");
    assert!(!f.is_open());
    assert_eq!(f.on_disk(), b"text");

    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.send([CLOSE]);
    f.click("Save");
    assert!(!f.is_open());
    assert_eq!(f.on_disk(), b"xtext");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn the_prompt_is_centered_a_little_above_the_middle(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.send([CLOSE]);
    let prompt = f.cx.debug_bounds("save-prompt").expect("it is drawn");
    let size = f.cx.update(|window, _| window.viewport_size());
    assert_eq!(f32::from(prompt.size.width), 400.0);
    assert_eq!(prompt.center().x, size.width / 2.0);
    let height = prompt.center().y / size.height;
    assert!((0.4..0.5).contains(&height), "{height}");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn a_failed_save_in_the_prompt_keeps_the_window_open(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.send([CLOSE]);
    f.lock_directory(true);
    f.press("enter");
    f.lock_directory(false);
    assert!(f.is_open());
    assert!(f.status().is_some());
    assert_eq!((f.text(), f.title()), ("xtext".into(), "file.txt •".into()));
    f.press("y");
    assert_eq!(f.text(), "xytext", "typing works again");
}

#[gpui::test]
#[ignore = "T-207: not implemented yet"]
fn closing_waits_for_a_running_save(cx: &mut TestAppContext) {
    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.press_at_once("cmd-s");
    assert!(!f.cx.simulate_close(), "the save is still running");
    f.press_at_once("y");
    assert!(!f.is_open(), "it closes once the save is done");
    assert_eq!(f.on_disk(), b"xtext");

    let mut f = window(cx, Some(b"text"));
    f.press("x");
    f.send([save_as(None), CLOSE_NOW]);
    assert!(!f.is_open());
    assert_eq!(f.on_disk(), b"xtext", "a forced close waits too");
}
