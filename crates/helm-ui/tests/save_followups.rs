#![cfg(target_os = "macos")]
//! What was found in T-207 after it merged (PR #95), under GPUI's test
//! support: a window too short for the error row, the save prompt's buttons
//! outside its card, a close button refused during a load, and a deleted file
//! opened by another path.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::fs;
use std::path::PathBuf;

use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use helm_editor::Request;
use helm_ui::RunOptions;
use helm_ui::layout::LINE_HEIGHT;
use helm_ui::test_support::{RootView, open_window, requests, status, text, viewport_height};
use tempfile::TempDir;

const CLOSE: Request = Request::Close { force: false };

struct Fixture<'a> {
    dir: TempDir,
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

/// The window on `file.txt` holding `text`.
fn window(cx: &mut TestAppContext) -> Fixture<'_> {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    fs::write(&path, "text").expect("write");
    let options = RunOptions {
        path: Some(path),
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
}

/// `:e` with the window's own file, by paths that don't compare equal to it.
#[gpui::test]
fn another_spelling_of_the_deleted_file_keeps_its_text(cx: &mut TestAppContext) {
    let mut f = window(cx);
    let path = f.path("file.txt");
    fs::create_dir(f.path("sub")).expect("mkdir");
    std::os::unix::fs::symlink(f.dir.path(), f.path("link")).expect("symlink");
    fs::remove_file(&path).expect("remove");
    for spelling in [
        "sub/../file.txt",
        "link/file.txt",
        "FILE.txt",
        "SUB/../file.TXT",
    ] {
        let spelling = f.path(spelling);
        assert_ne!(spelling, path);
        let open = Request::Open {
            path: Some(spelling.clone()),
            force: false,
        };
        f.send([open]);
        f.finish();
        assert_eq!(f.read(text), "text", "{spelling:?}");
        let status = f.status().to_lowercase();
        assert!(status.starts_with("couldn't open file.txt: "), "{status}");
    }

    // A file of the same name in another directory is a new one.
    let open = Request::Open {
        path: Some(f.path("sub/file.txt")),
        force: false,
    };
    f.send([open]);
    f.finish();
    assert_eq!((f.read(text), f.status()), (String::new(), String::new()));
}

/// The same when the file's directory is gone too, by a relative path.
#[gpui::test]
fn a_relative_path_to_a_deleted_directory_keeps_the_text(cx: &mut TestAppContext) {
    let mut f = window(cx);
    // Under the working directory, so that a relative path reaches it.
    let relative = PathBuf::from("no-such-directory/file.txt");
    let path = std::path::absolute(&relative).expect("a working directory");
    let open = |path| Request::Open {
        path: Some(path),
        force: false,
    };
    f.send([open(path)]);
    f.finish();
    f.cx.simulate_keystrokes("a");
    f.send([Request::Open {
        path: Some(relative),
        force: true,
    }]);
    f.finish();
    assert_eq!(f.read(text), "a");
    assert!(f.status().starts_with("Couldn't open file.txt: "));
}

#[gpui::test]
fn the_close_button_works_when_a_close_waits_for_a_load(cx: &mut TestAppContext) {
    let mut f = window(cx);
    let reload = Request::Open {
        path: None,
        force: false,
    };
    f.send([reload, CLOSE]);
    assert!(f.cx.simulate_close());
}

/// The buttons stay inside the prompt's card, at every width where they wrap
/// differently.
#[gpui::test]
fn the_prompts_buttons_stay_in_its_card(cx: &mut TestAppContext) {
    let mut f = window(cx);
    f.cx.simulate_keystrokes("x");
    f.send([CLOSE]);
    f.finish();
    for (width, height) in [
        (800.0, 500.0),
        (400.0, 500.0),
        (350.0, 500.0),
        (300.0, 90.0),
        (250.0, 500.0),
        (160.0, 500.0),
    ] {
        f.cx.simulate_resize(size(px(width), px(height)));
        f.finish();
        let card = f.cx.debug_bounds("save-prompt").expect("it is drawn");
        assert!(card.left() >= px(0.0) && card.right() <= px(width));
        assert!(card.bottom() <= px(height));
        for button in ["Cancel", "Don't Save", "Save"] {
            let bounds = f.cx.debug_bounds(button).expect("it is drawn");
            assert!(
                bounds.is_contained_within(&card),
                "{button} at {width}x{height}: {bounds:?} in {card:?}"
            );
            assert!(bounds.top() >= px(0.0), "{button} at {width}x{height}");
        }
    }
}

/// At the minimum height, 114 points, one line still shows above an error,
/// and the save prompt shows its question.
#[gpui::test]
fn the_smallest_window_has_room_for_an_error_and_the_prompt(cx: &mut TestAppContext) {
    let mut f = window(cx);
    f.cx.simulate_resize(size(px(800.0), px(114.0)));
    let directory = Some(f.path(""));
    f.send([Request::Open {
        path: directory,
        force: false,
    }]);
    f.finish();
    assert!(f.cx.debug_bounds("status-row").is_some());
    assert_eq!(f.view.read_with(f.cx, viewport_height), LINE_HEIGHT);

    f.cx.simulate_keystrokes("x");
    f.send([CLOSE]);
    f.finish();
    let card = f.cx.debug_bounds("save-prompt").expect("it is drawn");
    // The 20 points above the question are padding.
    assert!(card.top() >= px(-20.0), "{card:?}");
}
