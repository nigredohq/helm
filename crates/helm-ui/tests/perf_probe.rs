//! T-213 acceptance test: both scripts run to the end in the real app, on
//! T-202's fixture, and report what they should.
//!
//! It has no test harness, for the reason `no_ui_wait.rs` gives. macOS only.
//! Elsewhere `main` is empty, because CI also runs `cargo test --workspace`
//! on ubuntu-latest.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    the_report_has_the_documented_fields();
    the_scripts_run_to_the_end();
}

#[cfg(target_os = "macos")]
fn the_report_has_the_documented_fields() {
    use std::time::Duration;

    use helm_ui::perf_probe::{Report, Script};

    let ms = Duration::from_millis;
    let report = Report {
        script: Script::Scroll,
        lines: 7,
        samples: vec![ms(3), ms(1), ms(2), ms(10)],
    };
    assert_eq!(report.mean(), ms(4));
    let percentiles = [0, 25, 50, 75, 99, 100].map(|p| report.percentile(p));
    assert_eq!(percentiles, [ms(1), ms(1), ms(2), ms(3), ms(10), ms(10)]);
    assert_eq!(
        report.to_json(),
        r#"{"script":"scroll","lines":7,"count":4,"mean_ms":4.0000,"p50_ms":2.0000,"p99_ms":10.0000,"max_ms":10.0000,"samples_ms":[3.0000,1.0000,2.0000,10.0000]}"#
    );
    assert_eq!(Script::from_name("type"), Some(Script::Type));
    assert_eq!(Script::from_name("scroll"), Some(Script::Scroll));
    assert_eq!(Script::from_name("Type"), None);
}

#[cfg(target_os = "macos")]
fn the_scripts_run_to_the_end() {
    use std::time::Duration;

    use helm_project::fixture::{LINES_10K, lines_10k};
    use helm_ui::RunOptions;
    use helm_ui::layout::{LINE_HEIGHT, ScrollPosition};
    use helm_ui::perf_probe::{KEYS, Script};
    use helm_ui::test_support::{perf_script, run_app_within, scroll, text, viewport_height};

    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("fixture.rs");
    std::fs::write(&path, lines_10k()).expect("write");
    let options = RunOptions {
        path: Some(path),
        ..RunOptions::default()
    };
    // A debug build takes about a minute, and a CI runner is slower.
    run_app_within(
        Duration::from_secs(300),
        options,
        async move |window, cx| {
            let report = perf_script(Script::Type, window, cx).await;
            assert_eq!(report.lines, LINES_10K + 1);
            assert_eq!(report.samples.len(), KEYS);
            assert!(report.samples.iter().all(|time| *time > Duration::ZERO));

            // The Enter of each round of 29 keys is gone again after its
            // Backspace, and the last round ends before its own.
            let letters: String = ('a'..='z').collect();
            let mut typed = format!("{letters} ").repeat(KEYS / 29);
            typed.push_str(&letters[..KEYS % 29]);
            let fixture = lines_10k();
            let middle = fixture
                .split_inclusive('\n')
                .take(LINES_10K.div_ceil(2))
                .map(str::len)
                .sum();
            let (before, after) = fixture.split_at(middle);
            let expected = format!("{before}{typed}{after}");
            let height = window
                .read_with(cx, |view, cx| {
                    assert!(text(view) == expected, "the text is not what the keys type");
                    viewport_height(view, cx)
                })
                .expect("the window is open");

            let report = perf_script(Script::Scroll, window, cx).await;
            // Down and back by one line a step, and then by 20.
            let lines = (LINES_10K + 1) as f32 - height / LINE_HEIGHT;
            let steps = 2.0 * (lines.ceil() + (lines / 20.0).ceil());
            assert_eq!(report.samples.len(), steps as usize);
            window
                .read_with(cx, |view, cx| {
                    assert_eq!(scroll(view, cx), ScrollPosition::default());
                })
                .expect("the window is open");
            drop(dir);
        },
    );
}
