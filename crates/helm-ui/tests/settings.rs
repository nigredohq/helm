//! T-211 acceptance test: the settings file's text, on every platform.

use helm_ui::settings::Settings;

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
        assert_eq!(Settings::parse(text), Ok(settings), "{text:?}");
    }
    assert_eq!(Settings::default(), OFF);
}

#[test]
fn a_wrong_file_says_what_is_wrong() {
    for text in ["vim_mode = 1", "vim_mode = \"true\""] {
        let error = Settings::parse(text).expect_err(text);
        assert_eq!(error, "vim_mode has to be true or false");
    }
    let error = Settings::parse("vim_mode = true\nfont = ").expect_err("no value");
    assert!(error.starts_with("line 2: "), "{error}");
    let error = Settings::parse("vim_mode = true\nvim_mode = true").expect_err("twice");
    assert!(!error.contains('\n'), "{error}");
}
