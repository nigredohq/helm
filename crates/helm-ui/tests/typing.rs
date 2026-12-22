#![cfg(target_os = "macos")]
//! T-205 acceptance tests: keys pressed in the window, under GPUI's test
//! support.
//!
//! macOS only. GPUI is a macOS-only dependency, and CI also runs
//! `cargo test --workspace` on ubuntu-latest.

use std::time::Duration;

use gpui::{Entity, Keystroke, TestAppContext, VisualTestContext};
use helm_editor::{
    CommandRegistry, Dispatcher, Editor, KeyEvent, KeyState, Session, editor_commands, vscode,
};
use helm_text::{Buffer, BufferSet, FileFormat, LineEndings};
use helm_ui::test_support::{
    RootView, bind, frames_drawn, key_state, open_window_on, selections, text,
};

/// The window, and an editor with no window that gets the same keys.
struct Pair<'a> {
    view: Entity<RootView>,
    cx: &'a mut VisualTestContext,
    dispatcher: Dispatcher,
    state: KeyState,
    session: Session,
    set: BufferSet,
    editor: Editor,
    now: Duration,
}

fn open<'a>(cx: &'a mut TestAppContext, content: &str) -> Pair<'a> {
    let window = cx.update(|cx| open_window_on(cx, content));
    let view = window.root(cx).expect("the window is open");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();

    let dispatcher = Dispatcher::new(CommandRegistry::with_vim_commands(), vscode::keymap());
    let state = dispatcher.key_state();
    let mut set = BufferSet::new();
    let id = set.add(Buffer::from(content));
    let format = FileFormat {
        bom: false,
        line_endings: LineEndings::count(content),
    };
    Pair {
        view,
        cx,
        dispatcher,
        state,
        session: Session::new(),
        set,
        editor: Editor::new(id, format),
        now: Duration::ZERO,
    }
}

impl Pair<'_> {
    /// Presses each of `keys`, separated by spaces, in both, and checks that
    /// text and selections match after every one. The names used here are the
    /// same in GPUI's notation and in Helm's.
    #[track_caller]
    fn press(&mut self, keys: &str) {
        for key in keys.split(' ') {
            self.cx.simulate_keystrokes(key);
            self.editor.set_time(self.now);
            self.dispatcher
                .dispatch_in(
                    &mut self.state,
                    &KeyEvent::parse(key).expect("valid Helm notation"),
                    &[],
                    &mut self.editor,
                    &mut self.set,
                    &mut self.session,
                )
                .expect("the command runs");
            let expected = self.set.get(self.editor.buffer()).unwrap().to_string();
            assert_eq!(self.text(), expected, "text after {key} of {keys:?}");
            self.view.read_with(self.cx, |view, _| {
                assert_eq!(
                    selections(view),
                    self.editor.selections(),
                    "selections after {key} of {keys:?}"
                );
            });
        }
    }

    fn wait(&mut self, duration: Duration) {
        self.cx.executor().advance_clock(duration);
        self.now += duration;
    }

    fn text(&self) -> String {
        self.view.read_with(self.cx, |view, _| text(view))
    }

    fn frames(&self) -> usize {
        self.view.read_with(self.cx, |view, _| frames_drawn(view))
    }

    fn pending(&self) -> usize {
        self.view
            .read_with(self.cx, |view, _| key_state(view).pending().len())
    }
}

#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn typing_inserts_text(cx: &mut TestAppContext) {
    let mut f = open(cx, "");
    f.press("h e l l o space W !");
    assert_eq!(f.text(), "hello W!");
}

#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn enter_writes_the_buffers_line_break(cx: &mut TestAppContext) {
    let mut f = open(cx, "a\r\nb\r\n");
    f.press("right enter x");
    assert_eq!(f.text(), "a\r\nx\r\nb\r\n");
}

#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn backspace_and_arrows_match_headless(cx: &mut TestAppContext) {
    let mut f = open(cx, "one\ntwo\nthree");
    f.press("down right right backspace left up x down down end backspace");
    f.press("shift-left shift-left shift-up y shift-right shift-down backspace");
    f.press("cmd-left alt-right shift-alt-left cmd-a z");
    assert_eq!(f.text(), "z");
}

#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn undo_and_redo_match_headless(cx: &mut TestAppContext) {
    let mut f = open(cx, "");
    f.press("a b left c cmd-z");
    assert_eq!(f.text(), "ab");
    f.press("cmd-z");
    assert_eq!(f.text(), "");
    f.press("cmd-shift-z cmd-shift-z");
    assert_eq!(f.text(), "acb");
}

#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn cmd_d_adds_a_cursor_and_typing_goes_to_both(cx: &mut TestAppContext) {
    let mut f = open(cx, "foo bar foo");
    f.press("cmd-d cmd-d x y");
    assert_eq!(f.text(), "xy bar xy");
    f.view.read_with(f.cx, |view, _| {
        assert_eq!(selections(view).as_slice().len(), 2)
    });
}

/// GPUI hands a key's text to the platform's text input only when the key was
/// not handled, so a handled key is inserted once.
#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn a_handled_key_goes_no_further(cx: &mut TestAppContext) {
    let f = open(cx, "");
    let mut handled = |keys: &str| {
        let keystroke = Keystroke::parse(keys).expect("valid GPUI notation");
        f.cx.update(|window, cx| window.dispatch_keystroke(keystroke, cx))
    };
    assert!(handled("a"));
    assert!(handled("left"));
    assert!(!handled("cmd-j"), "an unbound key is left to the platform");
    assert!(!handled("insert"), "so is a key Helm has no name for");
    assert_eq!(f.text(), "a");
}

#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn losing_focus_drops_a_pending_chord(cx: &mut TestAppContext) {
    let f = open(cx, "");
    f.view.update(f.cx, |view, _| {
        bind(view, "cmd-k cmd-s", editor_commands::NEWLINE);
    });
    // GPUI's test platform opens a window without activating it.
    f.cx.update(|window, _| window.activate_window());
    f.cx.run_until_parked();
    f.cx.simulate_keystrokes("cmd-k");
    assert_eq!(f.pending(), 1, "cmd-k starts the chord");
    f.cx.deactivate_window();
    assert_eq!(f.pending(), 0);
    f.cx.simulate_keystrokes("cmd-s");
    assert_eq!(f.text(), "", "the chord's second key alone does nothing");
}

#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn a_typing_pause_starts_a_new_undo_step(cx: &mut TestAppContext) {
    let mut f = open(cx, "");
    f.press("a b");
    f.wait(Editor::TYPING_PAUSE + Duration::from_millis(1));
    f.press("c d cmd-z");
    assert_eq!(f.text(), "ab");
    f.press("cmd-z");
    assert_eq!(f.text(), "");
}

#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn typing_with_no_pause_is_one_undo_step(cx: &mut TestAppContext) {
    let mut f = open(cx, "");
    f.press("a b c d cmd-z");
    assert_eq!(f.text(), "");
}

#[gpui::test]
#[ignore = "T-205: not implemented yet"]
fn the_window_redraws_only_when_something_changed(cx: &mut TestAppContext) {
    let mut f = open(cx, "");
    let start = f.frames();
    f.press("a");
    assert_eq!(f.frames(), start + 1, "text changed");
    f.press("left");
    assert_eq!(f.frames(), start + 2, "only the selections changed");
    f.press("left tab");
    assert_eq!(f.frames(), start + 2, "nothing changed");
}
