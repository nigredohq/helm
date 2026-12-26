//! The settings (T-211), and where they come from. `helm` reads the file's
//! text, so its format is no concern of this crate.

use std::path::PathBuf;

/// What the settings file says. The default is what a missing file means.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Vim's keys in place of VS Code's: `vim_mode = true`.
    pub vim_mode: bool,
}

/// The settings file, and how to read its text.
#[derive(Clone, Debug)]
pub struct SettingsSource {
    /// The file, which may not exist.
    pub path: PathBuf,
    /// Gives what the text says, or on one line what is wrong with it. Runs
    /// on a worker.
    pub parse: fn(&str) -> Result<Settings, String>,
}
