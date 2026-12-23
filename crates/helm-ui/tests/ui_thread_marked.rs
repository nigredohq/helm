//! T-207 Part 2 acceptance test: the real app marks its main thread and no
//! other, and opening and saving a file never trips the assertion.
//!
//! It has no test harness, for the reason `no_ui_wait.rs` gives. macOS only.
//! Elsewhere `main` is empty, because CI also runs `cargo test --workspace`
//! on ubuntu-latest.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    const IGNORED: bool = true;
    if IGNORED {
        println!("ignored, T-212: not implemented yet");
        return;
    }
    use gpui::Keystroke;
    use helm_project::ui_thread;
    use helm_ui::RunOptions;
    use helm_ui::test_support::{modified, run_app, status, text, title, wait_until};

    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    std::fs::write(&path, "text\n").expect("write");
    let options = RunOptions {
        path: Some(path.clone()),
        ..RunOptions::default()
    };
    assert!(!ui_thread::is_marked(), "before the app starts");

    run_app(options, async move |window, cx| {
        assert!(ui_thread::is_marked(), "the main thread");
        let worker = cx
            .background_executor()
            .spawn(async { ui_thread::is_marked() });
        assert!(!worker.await, "a background task's thread");

        // An assertion that trips on a worker aborts the process.
        wait_until(window, cx, |view| title(view) == "file.txt").await;
        let press = |keys: &str, cx: &mut gpui::AsyncApp| {
            let key = Keystroke::parse(keys).expect("a valid key");
            window
                .update(cx, |_, window, cx| {
                    window.defer(cx, |window, cx| {
                        window.dispatch_keystroke(key, cx);
                    });
                })
                .expect("the window is open");
        };
        press("enter", cx);
        wait_until(window, cx, modified).await;
        press("cmd-s", cx);
        wait_until(window, cx, |view| {
            assert_eq!(status(view), None);
            !modified(view)
        })
        .await;
        window
            .read_with(cx, |view, _| assert_eq!(text(view), "\ntext\n"))
            .expect("the window is open");
        assert_eq!(std::fs::read(&path).expect("saved"), b"\ntext\n");
        drop(dir);
    });
}
