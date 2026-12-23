//! T-207 acceptance test: no load or save runs on the UI thread, in the real
//! app.
//!
//! It has no test harness, because the app needs the process's main thread.
//! GPUI's test support won't do: it runs background work on the test's own
//! thread. macOS only. Elsewhere `main` is empty, because CI also runs
//! `cargo test --workspace` on ubuntu-latest.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    const IGNORED: bool = true;
    if IGNORED {
        println!("ignored, T-207: not implemented yet");
        return;
    }
    use helm_editor::Request;
    use helm_ui::RunOptions;
    use helm_ui::test_support::{
        file_calls, modified, request, run_app, status, title, wait_until,
    };

    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    let copy = dir.path().join("copy.txt");
    std::fs::write(&path, "text\n").expect("write");
    let options = RunOptions {
        path: Some(path.clone()),
        ..RunOptions::default()
    };
    let ui_thread = std::thread::current().id();

    run_app(options, async move |window, cx| {
        assert_eq!(std::thread::current().id(), ui_thread);
        wait_until(window, cx, |_| !file_calls().is_empty()).await;
        wait_until(window, cx, |view| title(view) == "file.txt").await;
        let send = |to_send, cx: &mut _| {
            window
                .update(cx, |view, window, cx| request(view, to_send, window, cx))
                .expect("the window is open");
        };
        let save = Request::Save {
            path: Some(copy.clone()),
            force: false,
        };
        send(save, cx);
        wait_until(window, cx, |view| {
            assert_eq!(status(view), None);
            title(view) == "copy.txt" && !modified(view)
        })
        .await;
        assert_eq!(std::fs::read(&copy).expect("saved"), b"text\n");

        let calls = file_calls();
        let names: Vec<_> = calls.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, ["load", "save"]);
        for (name, thread) in calls {
            assert_ne!(thread, ui_thread, "{name} ran on the UI thread");
        }
        drop(dir);
    });
}
