//! The Helm binary: startup, settings file and wiring the crates together.

use std::{env, process::ExitCode};

use helm_ui::RunOptions;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let options = match (args.next(), args.next()) {
        (None, None) => RunOptions::default(),
        (Some(arg), None) if arg == "--version" => {
            println!("helm {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        (Some(arg), None) if arg == "--exit-after-first-frame" => RunOptions {
            exit_after_first_frame: true,
            ..RunOptions::default()
        },
        _ => {
            eprintln!("usage: helm [--version | --exit-after-first-frame]");
            return ExitCode::from(2);
        }
    };

    match helm_ui::run(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
