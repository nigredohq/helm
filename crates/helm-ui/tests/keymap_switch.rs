#![cfg(target_os = "macos")]
//! T-211 acceptance tests: the settings file, and the switch between VS Code's
//! keymap and Vim's in the window, under GPUI's test support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::fs;
use std::path::PathBuf;

use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use helm_ui::RunOptions;
use helm_ui::layout::CursorStyle;
use helm_ui::settings::{Settings, SettingsSource};
use helm_ui::test_support::{
    RootView, cursor_style, key_state, mode_text, open_window, status, text, typed,
};
use tempfile::TempDir;

const VIM: &str = "vim_mode = true\n";
const VSCODE: &str = "vim_mode = false\n";

/// The settings file at `path`. `helm`'s own tests cover how it reads TOML.
fn source(path: PathBuf) -> SettingsSource {
    SettingsSource {
        path,
        parse: |text| match text.trim() {
            "vim_mode = true" => Ok(Settings { vim_mode: true }),
            "vim_mode = false" => Ok(Settings { vim_mode: false }),
            _ => Err("a wrong value".to_owned()),
        },
    }
}

struct Fixture<'a> {
    _dir: TempDir,
    settings: PathBuf,
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
}

/// The window with a settings file holding `settings`, or none, and the file
/// that `file` picks, or none.
fn open<'a>(
    cx: &'a mut TestAppContext,
    settings: Option<&str>,
    file: impl FnOnce(&TempDir) -> Option<PathBuf>,
) -> Fixture<'a> {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("settings.toml");
    if let Some(settings) = settings {
        fs::write(&path, settings).expect("write");
    }
    let options = RunOptions {
        path: file(&dir),
        settings: Some(source(path.clone())),
        ..RunOptions::default()
    };
    let window = cx.update(|cx| open_window(cx, options));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    Fixture {
        _dir: dir,
        settings: path,
        view,
        cx,
    }
}

impl Fixture<'_> {
    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    /// Changes the settings file in another app, and comes back to Helm.
    fn change_settings(&mut self, settings: &str) {
        self.cx.deactivate_window();
        fs::write(&self.settings, settings).expect("write");
        self.come_back();
    }

    fn come_back(&mut self) {
        self.cx.deactivate_window();
        self.cx.update(|window, _| window.activate_window());
        self.cx.run_until_parked();
    }

    fn read<T>(&self, read: impl FnOnce(&RootView) -> T) -> T {
        self.view.read_with(self.cx, |view, _| read(view))
    }

    fn text(&self) -> String {
        self.read(text)
    }

    fn mode(&self) -> Option<String> {
        self.read(mode_text)
    }

    fn status(&self) -> Option<String> {
        self.read(|view| status(view).map(str::to_owned))
    }

    fn style(&self) -> CursorStyle {
        self.view.read_with(self.cx, cursor_style)
    }
}

#[gpui::test]
fn no_file_means_vs_codes_keys(cx: &mut TestAppContext) {
    let mut f = open(cx, None, |_| None);
    assert_eq!((f.mode(), f.status()), (None, None));
    assert_eq!(f.style(), CursorStyle::Bar);
    f.press("x");
    assert_eq!(f.text(), "x");
}

#[gpui::test]
fn vim_mode_starts_in_normal_mode(cx: &mut TestAppContext) {
    let mut f = open(cx, Some(VIM), |_| None);
    assert_eq!(f.mode().as_deref(), Some("Normal"));
    assert_eq!(f.style(), CursorStyle::Block);
    f.press("x i x");
    assert_eq!(f.text(), "x");
    assert_eq!(f.mode().as_deref(), Some("Insert"));
}

#[gpui::test]
fn keys_wait_for_the_first_read(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("settings.toml");
    fs::write(&path, VIM).expect("write");
    let options = RunOptions {
        settings: Some(source(path)),
        ..RunOptions::default()
    };
    let window = cx.update(|cx| open_window(cx, options));
    // No worker has run yet.
    let key = gpui::Keystroke::parse("a").expect("a key");
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_keystroke(key, cx);
    })
    .expect("the window is open");
    let view = window.root(cx).expect("the window is open");
    assert_eq!(view.read_with(cx, |view, _| text(view)), "");
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |view, _| text(view)), "");
    let mode = view.read_with(cx, |view, _| mode_text(view));
    assert_eq!(mode.as_deref(), Some("Normal"));
}

#[gpui::test]
fn a_switch_ends_the_open_undo_group(cx: &mut TestAppContext) {
    let mut f = open(cx, Some(VIM), |_| None);
    f.press("i h e l l o");
    f.change_settings(VSCODE);
    assert_eq!((f.mode(), f.style()), (None, CursorStyle::Bar));
    f.press("a b c");
    assert_eq!(f.text(), "helloabc");
    f.change_settings(VIM);
    f.press("x");
    let after_x = f.text();
    assert_eq!(after_x.len(), "helloabc".len() - 1);
    f.press("u");
    assert_eq!(f.text(), "helloabc");
    f.press("u");
    assert_eq!(f.text(), "hello");
    f.press("u");
    assert_eq!(f.text(), "");
}

#[gpui::test]
fn a_change_applies_when_helm_saves_the_file(cx: &mut TestAppContext) {
    let mut f = open(cx, Some(VSCODE), |dir| {
        Some(dir.path().join("settings.toml"))
    });
    f.press("cmd-a");
    f.cx.simulate_input("vim_mode = true");
    assert_eq!(f.mode(), None);
    f.press("cmd-s");
    assert_eq!(f.mode().as_deref(), Some("Normal"));
    assert_eq!(f.style(), CursorStyle::Block);
}

#[gpui::test]
fn a_broken_file_keeps_the_last_good_settings(cx: &mut TestAppContext) {
    let mut f = open(cx, Some(VIM), |_| None);
    for broken in ["vim_mode = ", "vim_mode = 1"] {
        f.change_settings(broken);
        assert_eq!(f.mode().as_deref(), Some("Normal"), "{broken}");
        let status = f.status().expect("an error");
        assert!(
            status.starts_with("Couldn't read settings.toml: "),
            "{status}"
        );
    }
    // It isn't about the last key, so a key doesn't clear it.
    f.press("j");
    assert!(f.status().is_some());
    f.change_settings(VIM);
    assert_eq!(f.status(), None);
}

#[gpui::test]
fn a_removed_file_means_the_defaults(cx: &mut TestAppContext) {
    let mut f = open(cx, Some(VIM), |_| None);
    fs::remove_file(&f.settings).expect("remove");
    f.come_back();
    assert_eq!((f.mode(), f.status()), (None, None));
}

#[gpui::test]
fn a_switch_drops_a_half_typed_command(cx: &mut TestAppContext) {
    for keys in ["2 d", "\" a", "g", ": w"] {
        let mut f = open(cx, Some(VIM), |_| None);
        f.press("i a b c escape");
        f.press(keys);
        // While Helm stays active, so that only the switch can drop it.
        fs::write(&f.settings, VSCODE).expect("write");
        f.view.update_in(f.cx, |view, window, cx| {
            helm_ui::test_support::read_settings(view, window, cx);
        });
        f.cx.run_until_parked();
        f.read(|view| {
            assert_eq!(typed(view), "", "{keys}");
            let state = key_state(view);
            assert_eq!(state.mode().as_str(), "default", "{keys}");
            assert!(state.pending().is_empty(), "{keys}");
            assert_eq!((state.count(), state.line()), (None, None), "{keys}");
        });
        f.press("d");
        assert_eq!(f.text().len(), "abcd".len(), "{keys}");
    }
}

#[gpui::test]
fn helms_own_keys_work_after_any_number_of_switches(cx: &mut TestAppContext) {
    let mut f = open(cx, Some(VSCODE), |dir| Some(dir.path().join("a.txt")));
    let path = f.settings.with_file_name("a.txt");
    for (at, settings) in [VIM, VSCODE, VIM, VSCODE].into_iter().enumerate() {
        f.change_settings(settings);
        if settings == VIM {
            f.press("i");
        }
        let before = f.text();
        f.press("x cmd-c cmd-v cmd-s");
        let copied = f.cx.read_from_clipboard().and_then(|item| item.text());
        let copied = copied.expect("text on the clipboard");
        let text = f.text();
        assert_eq!(text.len(), before.len() + 1 + copied.len(), "round {at}");
        let saved = fs::read_to_string(&path).expect("saved");
        assert_eq!(saved, text, "round {at}");
    }
}
