//! The settings file's text (T-211). It names no GPUI type.

/// What the settings file says. The default is what a missing file means.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Vim's keys in place of VS Code's: `vim_mode = true`.
    pub vim_mode: bool,
}

impl Settings {
    /// Reads the text of a settings file, or says on one line what is wrong
    /// with it. It ignores a key it doesn't know.
    pub fn parse(text: &str) -> Result<Self, String> {
        let table: toml::Table = text.parse().map_err(|error: toml::de::Error| {
            let start = error.span().map_or(0, |span| span.start);
            let line = text[..start].matches('\n').count() + 1;
            format!("line {line}: {}", error.message())
        })?;
        let mut settings = Self::default();
        if let Some(value) = table.get("vim_mode") {
            settings.vim_mode = value.as_bool().ok_or("vim_mode has to be true or false")?;
        }
        Ok(settings)
    }
}
