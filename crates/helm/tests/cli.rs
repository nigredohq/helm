//! T-201 acceptance tests: `helm`'s command line.

use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn helm(args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_helm"));
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

/// Runs `helm` with `args`, killing it if it runs past `limit`.
fn run_within(args: &[&str], limit: Duration) -> Output {
    let mut child = helm(args).spawn().expect("helm starts");
    let start = Instant::now();
    loop {
        if child.try_wait().expect("helm can be waited on").is_some() {
            return child.wait_with_output().expect("helm's output is readable");
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            panic!("helm {args:?} still running after {limit:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn version_prints_the_version_and_exits_0() {
    let output = run_within(&["--version"], Duration::from_secs(10));
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout, format!("helm {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
#[ignore = "T-201: not implemented yet"]
fn an_unknown_flag_exits_2_with_a_usage_line() {
    let output = run_within(&["--no-such-flag"], Duration::from_secs(10));
    assert_eq!(output.status.code(), Some(2), "stderr: {}", stderr(&output));
    let err = stderr(&output);
    assert!(
        err.lines().any(|line| line.starts_with("usage: helm")),
        "stderr has a usage line: {err:?}"
    );
    assert!(!err.contains("panicked"), "no panic: {err:?}");
    assert!(output.stdout.is_empty(), "nothing on stdout");
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "T-201: not implemented yet"]
fn exit_after_first_frame_exits_0_within_10_s() {
    let output = run_within(&["--exit-after-first-frame"], Duration::from_secs(10));
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "T-201: not implemented yet"]
fn exit_after_first_frame_has_no_window_off_macos() {
    let output = run_within(&["--exit-after-first-frame"], Duration::from_secs(10));
    let err = stderr(&output);
    assert!(!output.status.success(), "exits non-zero: {err:?}");
    assert!(
        output.status.code().is_some(),
        "exits, not killed by a signal"
    );
    assert!(
        err.contains("Helm has no window on this platform yet"),
        "says why: {err:?}"
    );
    assert!(!err.contains("panicked"), "no panic: {err:?}");
}
