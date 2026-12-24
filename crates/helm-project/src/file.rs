//! Reading a file into text and writing text back to a file (T-202).
//!
//! [`load`] is the one way Helm reads a file into text, and [`save`] the one
//! way it writes a buffer back. Both are plain blocking functions that take
//! std types only. They know nothing of threads, GPUI or editors, and they
//! don't pick a thread: callers run them on a worker (NF-9), as `helm-ui`
//! does. In a debug build both panic on a thread marked with
//! [`ui_thread::mark`].
//!
//! # Exact bytes (ED-7)
//!
//! [`load`] decodes with [`FileFormat::decode`] and [`save`] encodes with
//! [`FileFormat::encode`], so line breaks and the UTF-8 BOM are kept as
//! T-104 defines. For any file whose bytes decode, `save(path, &loaded.text,
//! loaded.format)` right after `load(path)` writes the same bytes back.
//!
//! # Atomic save (NF-8)
//!
//! [`save`] never writes the target in place:
//!
//! 1. It resolves the path. If the path is a symlink, the file written is
//!    the one the link points to, and the link stays in place.
//! 2. It creates a temp file in the target's own directory, so the rename
//!    never crosses a file system. The name starts with a dot and holds the
//!    process id and a counter, so it can't collide with a user's file.
//! 3. It writes the encoded bytes in full, gives the temp file the target's
//!    permission bits if the target exists, and calls [`File::sync_all`].
//! 4. It renames the temp file over the target.
//!
//! A save to a path that doesn't exist creates the file. On any failure the
//! target is untouched and the temp file is removed. If removing it fails
//! too, the error returned is the first one.
//!
//! Extended attributes, ACLs and the file's creation date are not kept
//! across the rename. Large files and lazy loading are Phase 4 (FP-7,
//! NF-5): [`load`] reads the whole file in one [`std::fs::read`].
//!
//! [`File::sync_all`]: std::fs::File::sync_all

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use helm_text::{DecodeError, FileFormat};

use crate::ui_thread;

/// A file's text and its [`FileFormat`], as [`load`] returns them.
///
/// The owned form of [`helm_text::Decoded`], which borrows its text from
/// the file's bytes. [`load`] reads those bytes itself, so it can't hand
/// out a borrow of them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Loaded {
    /// The file's text: its bytes without the BOM, if it had one. Line
    /// breaks are exactly as they were in the file.
    pub text: String,
    /// The BOM and line breaks the file had.
    pub format: FileFormat,
}

/// Which step of [`load`] or [`save`] failed.
#[derive(Debug)]
pub enum FileError {
    /// The path doesn't exist. For [`save`], the target's directory
    /// doesn't exist.
    NotFound,
    /// The path is a directory.
    IsDirectory,
    /// The file or its directory doesn't allow the read or write.
    PermissionDenied,
    /// Any other IO error.
    Io(io::Error),
    /// [`load`] only: the file's bytes aren't UTF-8. T-104's
    /// [`DecodeError`] tells UTF-16 from invalid UTF-8.
    Decode(DecodeError),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("no such file or directory"),
            Self::IsDirectory => f.write_str("the path is a directory"),
            Self::PermissionDenied => f.write_str("permission denied"),
            Self::Io(error) => write!(f, "{error}"),
            Self::Decode(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for FileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Decode(error) => Some(error),
            Self::NotFound | Self::IsDirectory | Self::PermissionDenied => None,
        }
    }
}

impl From<io::Error> for FileError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::NotFound,
            io::ErrorKind::IsADirectory => Self::IsDirectory,
            io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            _ => Self::Io(error),
        }
    }
}

/// Reads the file at `path` and decodes it with [`FileFormat::decode`].
///
/// Reads the whole file in one [`std::fs::read`]. Blocks the calling
/// thread; run it on a worker.
///
/// # Errors
///
/// [`FileError::NotFound`] if `path` doesn't exist,
/// [`FileError::IsDirectory`] if it is a directory,
/// [`FileError::PermissionDenied`] if it can't be read,
/// [`FileError::Decode`] if its bytes aren't UTF-8, and [`FileError::Io`]
/// for any other IO error.
///
/// # Panics
///
/// In a debug build, on the UI thread ([`ui_thread::mark`]).
pub fn load(path: &Path) -> Result<Loaded, FileError> {
    ui_thread::assert_not("file::load");
    let bytes = fs::read(path)?;
    let decoded = FileFormat::decode(&bytes).map_err(FileError::Decode)?;
    Ok(Loaded {
        text: decoded.text.to_owned(),
        format: decoded.format,
    })
}

/// Encodes `text` with `format` and writes it to `path` atomically, by a
/// temp file in the same directory renamed over the target. Returns the
/// number of bytes written: the BOM, if `format` has one, plus `text`.
///
/// The steps and what a failure leaves behind are in the
/// [module docs](self). Blocks the calling thread; run it on a worker.
///
/// # Errors
///
/// [`FileError::NotFound`] if the target's directory doesn't exist,
/// [`FileError::IsDirectory`] if `path` is a directory,
/// [`FileError::PermissionDenied`] if the directory or the target doesn't
/// allow the write, and [`FileError::Io`] for any other IO error. Never
/// [`FileError::Decode`].
///
/// # Panics
///
/// In a debug build, on the UI thread ([`ui_thread::mark`]).
pub fn save(path: &Path, text: &str, format: FileFormat) -> Result<usize, FileError> {
    ui_thread::assert_not("file::save");
    let (target, permissions) = save_target(path)?;
    let bytes = format.encode(text);
    let (temp, mut file) = create_temp(&target)?;

    let result = (|| -> io::Result<()> {
        file.write_all(&bytes)?;
        if let Some(permissions) = permissions {
            file.set_permissions(permissions)?;
        }
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, target)
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(temp);
        return Err(error.into());
    }
    Ok(bytes.len())
}

// Follow final symlinks even when the last link names a new file.
fn save_target(path: &Path) -> Result<(PathBuf, Option<fs::Permissions>), FileError> {
    let mut target = path.to_owned();
    for _ in 0..=40 {
        let metadata = match fs::symlink_metadata(&target) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok((target, None)),
            Err(error) => return Err(error.into()),
        };
        if metadata.is_symlink() {
            let link = fs::read_link(&target)?;
            target = target.with_file_name(link);
            continue;
        }
        if metadata.is_dir() {
            return Err(FileError::IsDirectory);
        }
        if !metadata.is_file() {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "expected a regular file").into(),
            );
        }
        // Check write access without truncating or changing the original.
        OpenOptions::new().write(true).open(&target)?;
        return Ok((target, Some(metadata.permissions())));
    }
    Err(io::Error::other("too many symbolic links").into())
}

fn create_temp(target: &Path) -> io::Result<(PathBuf, fs::File)> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    loop {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!(".helm-{}-{id}", std::process::id());
        // The requested target may itself have a generated name.
        if target.file_name().is_some_and(|target| {
            target
                .as_encoded_bytes()
                .eq_ignore_ascii_case(name.as_bytes())
        }) {
            continue;
        }
        let temp = target.with_file_name(name);
        match options.open(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}
