//! The settings file (T-211): where it is, and its text.

use std::{env, path::PathBuf};

use helm_ui::settings::{Settings, SettingsSource};

/// The settings file, in `$XDG_CONFIG_HOME` or else in `~/.config`.
pub(crate) fn source() -> Option<SettingsSource> {
    let config = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let config = config.filter(|path| path.is_absolute());
    let config = config.or_else(|| Some(env::home_dir()?.join(".config")))?;
    Some(SettingsSource {
        path: config.join("helm/settings.toml"),
        parse,
    })
}

/// Reads the text of a settings file, or says on one line what is wrong with
/// it. It ignores a key it doesn't know.
fn parse(text: &str) -> Result<Settings, String> {
    let table: toml::Table = text.parse().map_err(|error: toml::de::Error| {
        let start = error.span().map_or(0, |span| span.start);
        let line = text[..start].matches('\n').count() + 1;
        format!("line {line}: {}", error.message())
    })?;
    let mut settings = Settings::default();
    if let Some(value) = table.get("vim_mode") {
        settings.vim_mode = value.as_bool().ok_or("vim_mode has to be true or false")?;
    }
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OFF: Settings = Settings { vim_mode: false };
    const ON: Settings = Settings { vim_mode: true };

    #[test]
    fn vim_mode_is_off_unless_the_file_turns_it_on() {
        for (text, settings) in [
            ("", OFF),
            ("vim_mode = false", OFF),
            ("vim_mode = true", ON),
            ("# Keys\r\nvim_mode = true\r\n", ON),
            ("font = \"Menlo\"\n\n[terminal]\nvim_mode = true", OFF),
        ] {
            assert_eq!(parse(text), Ok(settings), "{text:?}");
        }
        assert_eq!(Settings::default(), OFF);
    }

    #[test]
    fn a_wrong_file_says_what_is_wrong() {
        for text in ["vim_mode = 1", "vim_mode = \"true\""] {
            let error = parse(text).expect_err(text);
            assert_eq!(error, "vim_mode has to be true or false");
        }
        let error = parse("vim_mode = true\nfont = ").expect_err("no value");
        assert!(error.starts_with("line 2: "), "{error}");
        let error = parse("vim_mode = true\nvim_mode = true").expect_err("twice");
        assert!(!error.contains('\n'), "{error}");
    }
}
