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

/// Something that takes the buffer out of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Leave {
    /// Close the window.
    Close,
    /// Open this file in its place, or reload its own when `None`.
    Open(Option<PathBuf>),
}

/// The window's file, and what is being done with it.
pub(crate) struct Files {
    /// The buffer's file, or `None` if it has none yet.
    path: Option<PathBuf>,
    /// The buffer's version when it was last loaded or saved.
    saved: Version,
    /// The file a worker is loading.
    loading: Option<PathBuf>,
    /// The version a worker is saving. One save runs at a time.
    saving: Option<Version>,
    /// The saves waiting for that one, by [`Request::Save`]'s path.
    queued: VecDeque<Option<PathBuf>>,
    /// What the open save prompt asks about.
    pub(crate) prompt: Option<Leave>,
    /// What to do once no save is running. Unless the flag is set, only if
    /// the buffer has no unsaved changes by then.
    leaving: Option<(Leave, bool)>,
    /// Why the file Helm was started with didn't open.
    pub(crate) open_error: Option<SharedString>,
    /// Why the last save or open failed.
    pub(crate) status: Option<SharedString>,
}

impl Files {
    pub(crate) fn new(saved: Version) -> Self {
        Self {
            path: None,
            saved,
            loading: None,
            saving: None,
            queued: VecDeque::new(),
            prompt: None,
            leaving: None,
            open_error: None,
            status: None,
        }
    }

    /// Whether an edit made now could be lost: a load is about to replace the
    /// buffer, or the window is waiting for a save to leave it.
    pub(crate) fn blocks_keys(&self) -> bool {
        self.loading.is_some() || self.leaving.is_some()
    }
}

impl RootView {
    fn version(&self) -> Version {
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
        let path = self.files.loading.as_ref().or(self.files.path.as_ref());
        let name = path.map_or_else(|| WINDOW_TITLE.to_owned(), |path| file_name(path));
        if self.modified() {
            format!("{name} •")
        } else {
            name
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
            Leave::Close => format!("{name} before closing?"),
            Leave::Open(Some(path)) => format!("{name} before opening {}?", file_name(path)),
            Leave::Open(None) => format!("{name} before reloading?"),
        })
    }

    /// Does what a command asked of the window.
    pub(crate) fn carry_out(
        &mut self,
        request: Request,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match request {
            Request::Save { path, .. } => self.save(path, window, cx),
            Request::Close { force } => self.leave(Leave::Close, force, window, cx),
            Request::Open { path, force } => self.leave(Leave::Open(path), force, window, cx),
            // T-209 does the clipboard.
            Request::SetClipboard { .. } => {}
        }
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
        let reload = path.is_none();
        self.files.status = None;
        cx.notify();
        let Some(path) = path.or_else(|| self.files.path.clone()) else {
            self.files.status = Some("Couldn't reload: this buffer has no file name".into());
            return;
        };
        self.files.loading = Some(path.clone());
        let load = cx.background_executor().spawn({
            let path = path.clone();
            async move {
                #[cfg(feature = "test-support")]
                crate::test_support::record("load");
                // Building the buffer takes time in a large file too.
                file::load(&path).map(|loaded| (Buffer::from(loaded.text.as_str()), loaded.format))
            }
        });
        cx.spawn_in(window, async move |root, cx| {
            let loaded = load.await;
            // It fails only if the window has closed.
            let _ = root.update(cx, |root, cx| {
                root.files.loading = None;
                match loaded {
                    Ok((buffer, format)) => root.show(buffer, format, path, cx),
                    Err(FileError::NotFound) if !reload => {
                        root.show(Buffer::from(""), FileFormat::default(), path, cx);
                    }
                    Err(error) => {
                        let error = format!("Couldn't open {}: {error}", file_name(&path)).into();
                        if launch {
                            root.files.open_error = Some(error);
                        } else {
                            root.files.status = Some(error);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Replaces the window's buffer with `buffer`, the text of `path`.
    fn show(&mut self, buffer: Buffer, format: FileFormat, path: PathBuf, cx: &mut Context<Self>) {
        // A new set, because a set keeps every buffer it was given.
        let mut set = BufferSet::new();
        let id = set.add(buffer);
        self.editor = Editor::new(id, format);
        self.set = set;
        self.keys.cancel();
        let snapshot = self.set.snapshot(id).expect("just added");
        let version = snapshot.version();
        let selections = self.editor.selections().clone();
        let theme = self.theme;
        self.view = cx.new(|cx| {
            let mut view = EditorView::new(snapshot, version, selections);
            view.set_theme(theme, cx);
            view
        });
        self.files = Files::new(version);
        self.files.path = Some(path);
    }

    /// Starts saving the buffer to `path`, or to its own file when `None`. If
    /// a save is running, this one waits for it and saves the text of then.
    fn save(&mut self, path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        if self.files.loading.is_some() {
            // The buffer isn't the file's text yet.
            return;
        }
        if self.files.saving.is_some() {
            // Holding Cmd+S down needs one more save, not one per repeat.
            if self.files.queued.back() != Some(&path) {
                self.files.queued.push_back(path);
            }
            return;
        }
        self.files.status = None;
        cx.notify();
        let Some(path) = path.or_else(|| self.files.path.clone()) else {
            self.files.status = Some("Couldn't save: this buffer has no file name".into());
            self.saves_done(window, cx);
            return;
        };
        let snapshot = self
            .set
            .snapshot(self.editor.buffer())
            .expect("the editor's buffer is in the set");
        let version = snapshot.version();
        let format = self.editor.format();
        self.files.saving = Some(version);
        let save = cx.background_executor().spawn({
            let path = path.clone();
            async move {
                #[cfg(feature = "test-support")]
                crate::test_support::record("save");
                file::save(&path, &snapshot.to_string(), format)
            }
        });
        cx.spawn_in(window, async move |root, cx| {
            let saved = save.await;
            let _ = root.update_in(cx, |root, window, cx| {
                root.files.saving = None;
                match saved {
                    Ok(_) => {
                        root.files.path = Some(path);
                        root.files.saved = version;
                    }
                    Err(error) => {
                        let error = format!("Couldn't save {}: {error}", file_name(&path));
                        root.files.status = Some(error.into());
                    }
                }
                cx.notify();
                if let Some(next) = root.files.queued.pop_front() {
                    root.save(next, window, cx);
                } else {
                    root.saves_done(window, cx);
                }
            });
        })
        .detach();
    }

    /// With no save running or waiting, does what was waiting for that.
    fn saves_done(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((to, force)) = self.files.leaving.take()
            && (force || !self.modified())
        {
            self.go(to, window, cx);
        }
    }

    /// Does `to`, first asking about unsaved changes unless `force` is set.
    fn leave(&mut self, to: Leave, force: bool, window: &mut Window, cx: &mut Context<Self>) {
        // One load at a time. Closing needn't wait for it.
        if self.files.loading.is_some() && to != Leave::Close {
            return;
        }
        if self.can_leave(&to, force, cx) {
            self.go(to, window, cx);
        }
    }

    /// Whether `to` can happen now. If not, it opens the prompt, or keeps
    /// `to` until the running save ends.
    fn can_leave(&mut self, to: &Leave, force: bool, cx: &mut Context<Self>) -> bool {
        if self.files.prompt.is_some() || self.files.leaving.is_some() {
            return false;
        }
        let saving = self.files.saving;
        if !force && self.modified() && saving != Some(self.version()) {
            self.files.prompt = Some(to.clone());
            cx.notify();
            false
        } else if saving.is_some() {
            self.files.leaving = Some((to.clone(), force));
            false
        } else {
            true
        }
    }

    /// Whether the window's close button may close it now.
    pub(crate) fn should_close(&mut self, cx: &mut Context<Self>) -> bool {
        self.can_leave(&Leave::Close, false, cx)
    }

    fn go(&mut self, to: Leave, window: &mut Window, cx: &mut Context<Self>) {
        match to {
            Leave::Close => window.remove_window(),
            Leave::Open(path) => self.load(path, false, window, cx),
        }
    }

    /// Closes the save prompt and does what `answer` says.
    pub(crate) fn answer(&mut self, answer: Answer, window: &mut Window, cx: &mut Context<Self>) {
        let Some(to) = self.files.prompt.take() else {
            return;
        };
        cx.notify();
        match answer {
            Answer::Cancel => {}
            Answer::DontSave => self.leave(to, true, window, cx),
            Answer::Save => {
                self.files.leaving = Some((to, false));
                self.save(None, window, cx);
            }
        }
    }
}

/// `path`'s last part, or all of it if it has none, as `/` doesn't.
fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
