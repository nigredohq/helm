//! Scripted runs that time keys (NF-1) and frames (NF-2) inside the real app
//! (T-213). Only the `perf-probe` feature builds this module.
//!
//! GPUI 0.2.2 calls `Window::on_next_frame`'s callbacks when the display asks
//! for a frame, before it draws that frame. The probe does its steps in that
//! callback and calls `Window::draw` itself, so a time ends when GPUI has
//! painted into its scene. The same frame request then hands the scene to
//! Metal. No time includes that or the display's scan-out, and GPUI has no
//! callback for when the display shows a frame.

use std::fmt::{self, Write};
use std::path::PathBuf;
use std::time::Duration;

use crate::RunError;

#[cfg(target_os = "macos")]
pub(crate) use mac::start;

/// What a run does, once the file is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    /// Types [`KEYS`] keys at one cursor, at the start of the middle line, one
    /// for each frame the display asks for. A sample is from a key entering
    /// GPUI's dispatch to the end of the paint that shows its result. It
    /// leaves out the observers GPUI runs after the callback.
    Type,
    /// Scrolls to the end and back by one line a step, and then by 20. A
    /// sample is one frame, from the start of GPUI's draw to its end.
    ///
    /// It draws [`FRAMES_PER_REQUEST`] frames for each one the display asks
    /// for, and only the last of them reaches Metal.
    Scroll,
}

/// How many keys [`Script::Type`] types.
pub const KEYS: usize = 1000;

/// One would make [`Script::Scroll`] take almost six minutes on 10,000 lines
/// and a 60 Hz display.
pub const FRAMES_PER_REQUEST: usize = 16;

impl Script {
    /// The script `helm --perf-script` calls `name`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "type" => Some(Self::Type),
            "scroll" => Some(Self::Scroll),
            _ => None,
        }
    }
}

impl fmt::Display for Script {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Type => "type",
            Self::Scroll => "scroll",
        })
    }
}

/// What a run measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub script: Script,
    /// How many lines the file has.
    pub lines: usize,
    /// The time of each key or frame, in the order they ran. Never empty.
    pub samples: Vec<Duration>,
}

impl Report {
    pub fn mean(&self) -> Duration {
        self.samples.iter().sum::<Duration>() / self.samples.len() as u32
    }

    /// The smallest sample that at least `percent` percent of the samples
    /// don't exceed.
    pub fn percentile(&self, percent: usize) -> Duration {
        let mut sorted = self.samples.clone();
        sorted.sort_unstable();
        let rank = (sorted.len() * percent).div_ceil(100);
        sorted[rank.max(1) - 1]
    }

    /// One JSON object on one line. Times are in milliseconds.
    pub fn to_json(&self) -> String {
        let ms = |time: Duration| time.as_secs_f64() * 1000.0;
        let mut json = format!(
            "{{\"script\":\"{}\",\"lines\":{},\"count\":{},\"mean_ms\":{:.4},\"p50_ms\":{:.4},\"p99_ms\":{:.4},\"max_ms\":{:.4},\"samples_ms\":[",
            self.script,
            self.lines,
            self.samples.len(),
            ms(self.mean()),
            ms(self.percentile(50)),
            ms(self.percentile(99)),
            ms(self.percentile(100)),
        );
        for (i, sample) in self.samples.iter().enumerate() {
            let comma = if i == 0 { "" } else { "," };
            write!(json, "{comma}{:.4}", ms(*sample)).expect("a String takes any text");
        }
        json.push_str("]}");
        json
    }
}

/// Opens `path`, runs `script` on it, prints the report's JSON to stdout and
/// exits. Exits with code 1 if the file isn't there, doesn't open or is too
/// short to scroll.
///
/// The display asks for no frame while the screen is locked or the window is
/// hidden, so the run then waits until it shows again.
pub fn run(script: Script, path: PathBuf) -> Result<(), RunError> {
    #[cfg(target_os = "macos")]
    {
        // Helm opens a path that isn't there as an empty file.
        if !path.is_file() {
            eprintln!("{} isn't a file", path.display());
            std::process::exit(1);
        }
        let options = crate::RunOptions {
            path: Some(path),
            ..crate::RunOptions::default()
        };
        crate::app::run(options, move |window, cx| {
            start(script, window, cx, |result| match result {
                Ok(report) => {
                    println!("{}", report.to_json());
                    std::process::exit(0);
                }
                Err(error) => {
                    eprintln!("{error}");
                    std::process::exit(1);
                }
            });
        });
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (script, path);
        Err(RunError::NoWindowOnPlatform)
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::time::Instant;

    use gpui::{
        App, Entity, Keystroke, ScrollDelta, ScrollWheelEvent, Window, WindowHandle, point, px,
    };
    use helm_editor::{Selection, Selections};
    use helm_text::TextBuffer;

    use super::{FRAMES_PER_REQUEST, KEYS, Report, Script};
    use crate::app::RootView;
    use crate::layout::{LINE_HEIGHT, ScrollPosition};

    type Done = Box<dyn FnOnce(Result<Report, String>)>;

    struct Run {
        root: Entity<RootView>,
        report: Report,
        /// The deltas, in points, [`Script::Scroll`] still has to go through,
        /// the next one last. It scrolls by one until the text stops moving.
        deltas: Vec<f32>,
        done: Done,
    }

    /// Runs `script` in `window` once its file is open, and then `done`.
    pub(crate) fn start(
        script: Script,
        window: WindowHandle<RootView>,
        cx: &mut App,
        done: impl FnOnce(Result<Report, String>) + 'static,
    ) {
        let root = window.entity(cx).expect("the window is open");
        let run = Run {
            root,
            report: Report {
                script,
                lines: 0,
                samples: Vec::new(),
            },
            deltas: [20.0, -20.0, 1.0, -1.0]
                .map(|lines| lines * LINE_HEIGHT)
                .into(),
            done: Box::new(done),
        };
        window
            .update(cx, |_, window, _| {
                window.on_next_frame(|window, cx| run.wait(window, cx));
            })
            .expect("the window is open");
    }

    impl Run {
        /// Waits for the file, and then starts the script.
        fn wait(mut self, window: &mut Window, cx: &mut App) {
            let root = self.root.read(cx);
            if let Some(error) = &root.files.open_error {
                let error = error.to_string();
                return (self.done)(Err(error));
            }
            if root.files.blocks_keys() {
                return window.on_next_frame(|window, cx| self.wait(window, cx));
            }
            self.report.lines = self.root.update(cx, |root, cx| {
                let id = root.editor.buffer();
                let buffer = root.set.get(id).expect("the editor's buffer is in the set");
                let lines = buffer.len_lines();
                let middle = buffer.line_to_byte(lines / 2).expect("a line of the text");
                match self.report.script {
                    Script::Type => {
                        let cursor = Selections::single(Selection::cursor(middle));
                        root.editor.set_selections(cursor);
                        root.show_changes(cx);
                    }
                    Script::Scroll => root.view.update(cx, |view, cx| {
                        view.set_scroll(ScrollPosition::default(), cx);
                    }),
                }
                lines
            });
            // So that the first step's time doesn't include the jump.
            window.draw(cx).clear();
            window.on_next_frame(|window, cx| self.step(window, cx));
        }

        fn step(mut self, window: &mut Window, cx: &mut App) {
            let more = match self.report.script {
                Script::Type => self.key(window, cx),
                Script::Scroll => (0..FRAMES_PER_REQUEST).all(|_| self.scroll(window, cx)),
            };
            if more {
                window.on_next_frame(|window, cx| self.step(window, cx));
            } else if self.report.samples.is_empty() {
                (self.done)(Err("the file fits in the window".to_owned()));
            } else {
                (self.done)(Ok(self.report));
            }
        }

        /// Types one key. Returns whether there are more.
        fn key(&mut self, window: &mut Window, cx: &mut App) -> bool {
            let key = match self.report.samples.len() % 29 {
                26 => "space".to_owned(),
                27 => "enter".to_owned(),
                28 => "backspace".to_owned(),
                letter => char::from(b'a' + letter as u8).to_string(),
            };
            let key = Keystroke::parse(&key).expect("a valid key");
            let start = Instant::now();
            window.dispatch_keystroke(key, cx);
            window.draw(cx).clear();
            self.report.samples.push(start.elapsed());
            self.report.samples.len() < KEYS
        }

        /// Scrolls one step. Returns whether there are more.
        fn scroll(&mut self, window: &mut Window, cx: &mut App) -> bool {
            let Some(&delta) = self.deltas.last() else {
                return false;
            };
            let view = self.root.read(cx).view.clone();
            let before = view.read(cx).scroll();
            let wheel = ScrollWheelEvent {
                // A positive delta moves the text down, towards its start.
                delta: ScrollDelta::Pixels(point(px(0.0), px(delta))),
                ..ScrollWheelEvent::default()
            };
            // `Window::dispatch_event` returns a type GPUI keeps private.
            view.update(cx, |view, cx| view.scroll_wheel(&wheel, cx));
            if view.read(cx).scroll() == before {
                self.deltas.pop();
                return !self.deltas.is_empty();
            }
            let start = Instant::now();
            window.draw(cx).clear();
            self.report.samples.push(start.elapsed());
            true
        }
    }
}
