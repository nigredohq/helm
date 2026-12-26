//! The Helm binary: startup, settings file and wiring the crates together.

mod settings;

use std::{env, process::ExitCode};

#[cfg(feature = "perf-probe")]
use helm_ui::perf_probe::{self, Script};
use helm_ui::{RunError, RunOptions};

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args == ["--version"] {
        println!("helm {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    #[cfg(feature = "perf-probe")]
    if let [flag, name, path] = args.as_slice()
        && flag == "--perf-script"
        && let Some(script) = name.to_str().and_then(Script::from_name)
    {
        return exit_code(perf_probe::run(script, path.into()));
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

    exit_code(helm_ui::run(options))
}

fn exit_code(result: Result<(), RunError>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
