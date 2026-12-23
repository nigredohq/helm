//! T-207 Part 2 acceptance tests: `load` and `save` panic on a thread marked
//! as the UI thread in a debug build, and work on any other.
//!
//! Each case runs on a thread of its own, so the test harness's threads stay
//! unmarked.

use std::fs;
use std::thread;

use helm_project::{file, ui_thread};
use helm_text::FileFormat;

/// Runs `case` on a new thread and returns its panic message, if it panicked.
fn on_a_new_thread(case: impl FnOnce() + Send + 'static) -> Option<String> {
    let panic = thread::spawn(case).join().err()?;
    Some(match panic.downcast::<String>() {
        Ok(message) => *message,
        Err(panic) => (*panic.downcast::<&str>().expect("a text message")).to_owned(),
    })
}

#[cfg(debug_assertions)]
#[test]
#[ignore = "T-212: not implemented yet"]
fn load_panics_on_the_ui_thread() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    fs::write(&path, "text\n").expect("write");
    let message = on_a_new_thread(move || {
        ui_thread::mark();
        let _ = file::load(&path);
    })
    .expect("load panics");
    assert!(message.contains("file::load"), "{message}");
}

#[cfg(debug_assertions)]
#[test]
#[ignore = "T-212: not implemented yet"]
fn save_panics_on_the_ui_thread_and_writes_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    let message = on_a_new_thread(move || {
        ui_thread::mark();
        let _ = file::save(&path, "text\n", FileFormat::default());
    })
    .expect("save panics");
    assert!(message.contains("file::save"), "{message}");
    let left = fs::read_dir(dir.path()).expect("read dir").count();
    assert_eq!(left, 0, "no file and no temp file");
}

#[test]
#[ignore = "T-212: not implemented yet"]
fn load_and_save_work_on_an_unmarked_thread() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    let panic = on_a_new_thread(move || {
        assert!(!ui_thread::is_marked());
        file::save(&path, "text\n", FileFormat::default()).expect("save");
        assert_eq!(file::load(&path).expect("load").text, "text\n");
    });
    assert_eq!(panic, None);
}

#[test]
#[ignore = "T-212: not implemented yet"]
fn marking_one_thread_leaves_the_others_unmarked() {
    let panic = on_a_new_thread(|| {
        assert!(!ui_thread::is_marked(), "before the mark");
        ui_thread::mark();
        assert!(ui_thread::is_marked(), "after it");
        let other = thread::spawn(ui_thread::is_marked)
            .join()
            .expect("no panic");
        assert!(!other, "a thread the marked one starts");
    });
    assert_eq!(panic, None);
}
