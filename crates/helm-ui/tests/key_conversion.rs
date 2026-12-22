#![cfg(target_os = "macos")]
//! T-205 acceptance tests: GPUI keystrokes as `helm-editor` key events.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use helm_editor::KeyEvent;
use helm_ui::test_support::key_event;

/// A keystroke as GPUI's macOS code builds it: `keys` is in GPUI's notation,
/// and `text` is what it says the key types.
fn gpui_key(keys: &str, text: Option<&str>) -> gpui::Keystroke {
    let mut keystroke = gpui::Keystroke::parse(keys).expect("valid GPUI notation");
    keystroke.key_char = text.map(str::to_owned);
    keystroke
}

/// Checks that a GPUI key gives what `expected` parses to.
#[track_caller]
fn assert_key(keys: &str, text: Option<&str>, expected: &str) {
    assert_eq!(
        key_event(&gpui_key(keys, text), false),
        Some(KeyEvent::parse(expected).expect("valid Helm notation")),
        "GPUI's {keys}"
    );
}

#[test]
#[ignore = "T-205: not implemented yet"]
fn letters_and_digits_type_themselves() {
    for c in ('a'..='z').chain('0'..='9') {
        let key = c.to_string();
        assert_key(&key, Some(&key), &key);
    }
    for c in ["é", "ü", "я"] {
        assert_key(c, Some(c), c);
    }
}

#[test]
#[ignore = "T-205: not implemented yet"]
fn shift_folds_into_the_character() {
    // GPUI keeps Shift apart for a to z only.
    for c in 'a'..='z' {
        let upper = c.to_ascii_uppercase().to_string();
        assert_key(&format!("shift-{c}"), Some(&upper), &upper);
    }
    for c in ["!", "@", "$", "%", "_", "+", "{", "\"", "?", "-", "É"] {
        let mut keystroke = gpui_key("a", Some(c));
        keystroke.key = c.to_owned();
        assert_eq!(
            key_event(&keystroke, false),
            Some(KeyEvent::parse(c).unwrap()),
            "GPUI's {c}"
        );
    }
}

#[test]
#[ignore = "T-205: not implemented yet"]
fn named_keys_keep_their_names_and_type_nothing() {
    for name in [
        "backspace",
        "delete",
        "escape",
        "left",
        "right",
        "up",
        "down",
        "home",
        "end",
        "pageup",
        "pagedown",
    ] {
        assert_key(name, None, name);
        assert_key(&format!("shift-{name}"), None, &format!("shift-{name}"));
    }
    // GPUI gives these two text. Enter is a command and Tab is unbound.
    assert_key("enter", Some("\n"), "enter");
    assert_key("tab", Some("\t"), "tab");
    assert_key("shift-tab", None, "shift-tab");
    assert_key("space", Some(" "), "space");
    for n in 1..=20 {
        assert_key(&format!("f{n}"), None, &format!("f{n}"));
    }
}

#[test]
#[ignore = "T-205: not implemented yet"]
fn modifiers_carry_over_alone_and_combined() {
    for bits in 1..16 {
        let mut modifiers = String::new();
        for (bit, name) in ["ctrl-", "alt-", "shift-", "cmd-"].iter().enumerate() {
            if bits & (1 << bit) != 0 {
                modifiers.push_str(name);
            }
        }
        for key in ["left", "f5"] {
            let keys = format!("{modifiers}{key}");
            assert_key(&keys, None, &keys);
        }
        if modifiers != "shift-" {
            let keys = format!("{modifiers}k");
            assert_key(&keys, None, &keys);
        }
    }
}

#[test]
#[ignore = "T-205: not implemented yet"]
fn option_letters_carry_the_text_they_type() {
    let event = key_event(&gpui_key("alt-a", Some("å")), false).expect("a key");
    let keystroke = KeyEvent::parse("alt-a").unwrap().keystroke;
    assert_eq!(event.keystroke, keystroke);
    assert_eq!(event.text, KeyEvent::with_text(keystroke, "å").text);
}

#[test]
#[ignore = "T-205: not implemented yet"]
fn caps_lock_changes_the_text_and_not_the_keystroke() {
    let caps = |keys, text| key_event(&gpui_key(keys, text), true).expect("a key");
    let a = caps("a", Some("a"));
    assert_eq!(a.keystroke, KeyEvent::parse("a").unwrap().keystroke);
    assert_eq!(a.text.as_deref(), Some("A"));
    // On macOS, Shift doesn't undo Caps Lock.
    assert_eq!(caps("shift-a", Some("A")).text.as_deref(), Some("A"));
    assert_eq!(caps("1", Some("1")).text.as_deref(), Some("1"));
    assert_eq!(caps("ß", Some("ß")).text.as_deref(), Some("ß"));
    assert_eq!(caps("cmd-z", None), KeyEvent::parse("cmd-z").unwrap());
}

#[test]
#[ignore = "T-205: not implemented yet"]
fn keys_helm_has_no_name_for_are_dropped() {
    // `insert`, `f21` and `f35` are GPUI's names. A modifier alone parses to
    // its own name, and an unknown media key can come with an empty one.
    for name in ["insert", "f21", "f35", "shift", "cmd", "fn"] {
        assert_eq!(key_event(&gpui_key(name, None), false), None, "{name}");
    }
    let mut unknown = gpui_key("a", None);
    unknown.key = String::new();
    assert_eq!(key_event(&unknown, false), None);
}
