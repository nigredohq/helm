//! The Helm binary: startup, settings file and wiring the crates together.

mod settings;

use std::{env, process::ExitCode};

use helm_ui::RunOptions;

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args == ["--version"] {
        println!("helm {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let mut options = RunOptions {
        settings: settings::source(),
        ..RunOptions::default()
    };
    for arg in args {
        if arg == "--exit-after-first-frame" {
            options.exit_after_first_frame = true;
        } else if options.path.is_none() && !arg.as_encoded_bytes().starts_with(b"-") {
            options.path = Some(arg.into());
        } else {
            eprintln!("usage: helm [--version] [--exit-after-first-frame] [path]");
            return ExitCode::from(2);
        }
    }

    match helm_ui::run(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
