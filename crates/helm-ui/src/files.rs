//! Opening, saving and closing the window's one file (T-207).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use gpui::{AppContext, Context, SharedString, Window};
use helm_editor::{Editor, Request};
use helm_project::file::{self, FileError};
use helm_text::{Buffer, BufferSet, FileFormat, Version};

use crate::WINDOW_TITLE;
use crate::app::RootView;
use crate::editor_view::EditorView;
use crate::save_prompt::Answer;

/// What a worker is doing for the window. One thing at a time.
enum Work {
    Load,
    Save,
}

/// The window's file, and the requests being carried out on it.
///
/// Requests run in the order they came, each once the one before it is done.
/// The first that fails drops the rest, so a failed `:wq` closes nothing.
pub(crate) struct Files {
    /// The buffer's file, or `None` if it has none yet.
    path: Option<PathBuf>,
    /// The buffer's version when it was last loaded or saved.
    saved: Version,
    running: Option<Work>,
    /// The requests waiting for `running` or for the prompt's answer.
    queue: VecDeque<Request>,
    /// The request the open save prompt asks about.
    pub(crate) prompt: Option<Request>,
    /// Why the file Helm was started with didn't open. The view shows it
    /// until the first edit.
    pub(crate) open_error: Option<SharedString>,
    /// Why the last save or open failed.
    pub(crate) status: Option<SharedString>,
}

impl Files {
    pub(crate) fn new(saved: Version) -> Self {
        Self {
            path: None,
            saved,
            running: None,
            queue: VecDeque::new(),
            prompt: None,
            open_error: None,
            status: None,
        }
    }

    /// Whether an edit made now could be lost: a load is about to replace the
    /// buffer, or the window will leave it once the saves are done.
    pub(crate) fn blocks_keys(&self) -> bool {
        matches!(self.running, Some(Work::Load))
            || self
                .queue
                .iter()
                .any(|r| !matches!(r, Request::Save { .. }))
    }
}

impl RootView {
    pub(crate) fn version(&self) -> Version {
        self.set
            .version(self.editor.buffer())
            .expect("the editor's buffer is in the set")
    }

    /// Whether the buffer has changed since it was last loaded or saved.
    pub(crate) fn modified(&self) -> bool {
        self.version() != self.files.saved
    }

    /// The title row's text.
    pub(crate) fn title(&self) -> String {
        let path = self.files.path.as_deref();
        let name = path.map_or_else(|| WINDOW_TITLE.to_owned(), file_name);
        if self.modified() {
            format!("{name} •")
        } else {
            name
        }
    }

    /// Gives macOS the file's name for its own lists of windows.
    fn name_window(&self, window: &mut Window) {
        if let Some(path) = &self.files.path {
            window.set_window_title(&file_name(path));
        }
    }

    /// The question the save prompt asks, if it is open.
    pub(crate) fn question(&self) -> Option<String> {
        let to = self.files.prompt.as_ref()?;
        let name = self.files.path.as_deref().map_or_else(
            || "Save changes".to_owned(),
            |path| format!("Save changes to {}", file_name(path)),
        );
        Some(match to {
            Request::Open {
                path: Some(path), ..
            } => format!("{name} before opening {}?", file_name(path)),
            Request::Open { path: None, .. } => format!("{name} before reloading?"),
            _ => format!("{name} before closing?"),
        })
    }

    /// Does what one command asked of the window, after what is still to do.
    pub(crate) fn carry_out(
        &mut self,
        requests: impl IntoIterator<Item = Request>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for request in requests {
            if let Request::SetClipboard { text } = request {
                // It has nothing to wait for, and can't fail.
                self.set_clipboard(text, cx);
            } else if self.files.queue.back() != Some(&request) {
                // Holding Cmd+S down needs one more save, not one per repeat.
                self.files.queue.push_back(request);
            }
        }
        self.run_queue(window, cx);
    }

    /// Starts the requests that can run now.
    fn run_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        while self.files.running.is_none() && self.files.prompt.is_none() {
            let Some(request) = self.files.queue.pop_front() else {
                return;
            };
            match request {
                Request::Save { path, force } => self.save(path, force, window, cx),
                Request::Close { force: false } | Request::Open { force: false, .. }
                    if self.modified() =>
                {
                    self.files.prompt = Some(request);
                    cx.notify();
                }
                Request::Close { .. } => {
                    window.remove_window();
                    return;
                }
                Request::Open { path, .. } => self.load(path, false, window, cx),
                Request::SetClipboard { .. } => {}
            }
        }
    }

    /// Shows why a request failed and drops the ones after it.
    fn failed(&mut self, error: String, cx: &mut Context<Self>) {
        self.files.status = Some(error.into());
        self.files.queue.clear();
        cx.notify();
    }

    /// Whether the window's close button may close it now. If not, it asks as
    /// [`Request::Close`] does. It waits for saves, running or queued. A load
    /// needn't end first, because the buffer it replaces has nothing to lose.
    pub(crate) fn should_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.files.prompt.is_some() {
            return false;
        }
        self.cancel_marked(cx);
        let saving = matches!(self.files.running, Some(Work::Save))
            || self
                .files
                .queue
                .iter()
                .any(|r| matches!(r, Request::Save { .. }));
        if !saving && !self.modified() {
            return true;
        }
        self.carry_out([Request::Close { force: false }], window, cx);
        false
    }

    /// Starts loading `path`, or the buffer's own file when `None`. `launch`
    /// says it is the file Helm was started with.
    pub(crate) fn load(
        &mut self,
        path: Option<PathBuf>,
        launch: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.files.status = None;
        cx.notify();
        let Some(path) = path.or_else(|| self.files.path.clone()) else {
            return self.failed("Couldn't reload: this buffer has no file name".into(), cx);
        };
        self.files.running = Some(Work::Load);
        let load = cx.background_executor().spawn({
            let path = path.clone();
            let own = self.files.path.clone();
            async move {
                #[cfg(feature = "test-support")]
                crate::test_support::record("load");
                match file::load(&path) {
                    // Building the buffer takes time in a large file too.
                    Ok(loaded) => Ok((Buffer::from(loaded.text.as_str()), loaded.format)),
                    // A new file, unless it is the window's own, now deleted.
                    Err(FileError::NotFound) if !own.is_some_and(|own| same_path(&own, &path)) => {
                        Ok((Buffer::from(""), FileFormat::default()))
                    }
                    Err(error) => Err(error),
                }
            }
        });
        cx.spawn_in(window, async move |root, cx| {
            let loaded = load.await;
            // It fails only if the window has closed.
            let _ = root.update_in(cx, |root, window, cx| {
                root.files.running = None;
                match loaded {
                    Ok((buffer, format)) => root.show(buffer, format, path, cx),
                    Err(error) => {
                        let error = format!("Couldn't open {}: {error}", file_name(&path));
                        if launch {
                            root.files.open_error = Some(error.into());
                            root.files.queue.clear();
                        } else {
                            root.failed(error, cx);
                        }
                    }
                }
                root.name_window(window);
                cx.notify();
                root.run_queue(window, cx);
            });
        })
        .detach();
    }

    /// Replaces the window's buffer with `buffer`, the text of `path`.
    fn show(&mut self, buffer: Buffer, format: FileFormat, path: PathBuf, cx: &mut Context<Self>) {
        // A new set, because a set keeps every buffer it was given.
        let mut set = BufferSet::new();
        let id = set.add(buffer);
        let old_editor = std::mem::replace(&mut self.editor, Editor::new(id, format));
        let old_set = std::mem::replace(&mut self.set, set);
        self.keys.cancel();
        self.typed.clear();
        self.drag = None;
        let snapshot = self.set.snapshot(id).expect("just added");
        let version = snapshot.version();
        let selections = self.editor.selections().clone();
        let (theme, cursor_style) = (self.theme, self.cursor_style());
        let old_view = std::mem::replace(
            &mut self.view,
            cx.new(|cx| {
                let mut view = EditorView::new(snapshot.clone(), version, selections.clone());
                view.set_theme(theme, cx);
                view.set_cursor_style(cursor_style, cx);
                view
            }),
        );
        // The old text and undo history can be large, so a worker drops them.
        // The old view lets go of the text first, or it could be the last to.
        old_view.update(cx, |view, cx| {
            view.set_buffer(snapshot, version, selections, cx);
        });
        cx.background_executor()
            .spawn(async move { drop((old_set, old_editor)) })
            .detach();
        self.files.path = Some(path);
        self.files.saved = version;
        self.files.open_error = None;
    }

    /// Starts saving the buffer to `path`, or to its own file when `None`. It
    /// replaces another file only with `force`.
    fn save(
        &mut self,
        path: Option<PathBuf>,
        force: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.files.status = None;
        cx.notify();
        let Some(path) = path.or_else(|| self.files.path.clone()) else {
            return self.failed("Couldn't save: this buffer has no file name".into(), cx);
        };
        let snapshot = self
            .set
            .snapshot(self.editor.buffer())
            .expect("the editor's buffer is in the set");
        let version = snapshot.version();
        let format = self.editor.format();
        self.files.running = Some(Work::Save);
        let save = cx.background_executor().spawn({
            let (path, own) = (path.clone(), self.files.path.clone());
            async move {
                #[cfg(feature = "test-support")]
                crate::test_support::record("save");
                if !force && is_another_file(&path, own.as_deref()) {
                    return Err("the file exists. Add ! to replace it".to_owned());
                }
                let saved = file::save(&path, &snapshot.to_string(), format);
                saved.map_err(|error| error.to_string())
            }
        });
        cx.spawn_in(window, async move |root, cx| {
            let saved = save.await;
            let _ = root.update_in(cx, |root, window, cx| {
                root.files.running = None;
                match saved {
                    Ok(_) => {
                        root.files.path = Some(path);
                        root.files.saved = version;
                        root.files.open_error = None;
                        // It may have been the settings file.
                        root.read_settings(window, cx);
                    }
                    Err(error) => {
                        let error = format!("Couldn't save {}: {error}", file_name(&path));
                        root.failed(error, cx);
                    }
                }
                root.name_window(window);
                cx.notify();
                root.run_queue(window, cx);
            });
        })
        .detach();
    }

    /// Closes the save prompt and does what `answer` says.
    pub(crate) fn answer(&mut self, answer: Answer, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut asked) = self.files.prompt.take() else {
            return;
        };
        cx.notify();
        match answer {
            Answer::Cancel => self.files.queue.clear(),
            Answer::DontSave => {
                if let Request::Close { force } | Request::Open { force, .. } = &mut asked {
                    *force = true;
                }
                self.files.queue.push_front(asked);
            }
            Answer::Save => {
                self.files.queue.push_front(asked);
                self.files.queue.push_front(Request::Save {
                    path: None,
                    force: false,
                });
            }
        }
        self.run_queue(window, cx);
    }
}

/// Whether a file is at `path` and it isn't `own`.
fn is_another_file(path: &Path, own: Option<&Path>) -> bool {
    let own = own.and_then(|own| own.canonicalize().ok());
    path.canonicalize().is_ok_and(|path| Some(path) != own)
}

/// Whether two paths to a file that isn't there name the same file. It reads
/// the disk, so it runs on a worker.
///
/// It ignores case, as macOS's volumes do unless they were set up otherwise.
/// On one that doesn't, a new file whose name differs only in case won't open.
fn same_path(a: &Path, b: &Path) -> bool {
    let resolve = |path: &Path| {
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
        // The file is gone, but its directory may still resolve.
        let directory = path.parent().and_then(|dir| dir.canonicalize().ok());
        let path = match (directory, path.file_name()) {
            (Some(directory), Some(name)) => directory.join(name),
            _ => path,
        };
        path.to_string_lossy().to_lowercase()
    };
    resolve(a) == resolve(b)
}

/// `path`'s last part, or all of it if it has none, as `/` doesn't.
fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
