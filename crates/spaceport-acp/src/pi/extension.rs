// ABOUTME: Writes the pi extension that keeps a request's pictures in bytes.
//! pi sends every picture its session stores with each request, and compacts
//! by tokens, so a conversation of screenshots eventually makes a request the
//! provider refuses with `413 request_too_large`. The extension shipped here
//! leaves the oldest pictures out of what pi sends. It is written from this
//! program's own copy, so starting pi needs no install step and changes no
//! one's pi configuration.

use std::{
    fs,
    hash::{DefaultHasher, Hash as _, Hasher as _},
    io::{self, Write as _},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// The extension's source, as pi loads it: an ES module with a default
/// factory that hooks the conversation pi is about to send.
pub(super) const SOURCE: &str = include_str!("extension/trim_pictures.js");

/// Names staging files apart when one process writes the extension twice.
static STAGED: AtomicU64 = AtomicU64::new(0);

/// The extension's file, written when it is not there yet, for pi's
/// `--extension`.
pub(super) fn path() -> io::Result<PathBuf> {
    let directory = std::env::temp_dir().join(format!(
        "{}-pi-extensions",
        spaceport_client::APP_NAME.to_ascii_lowercase()
    ));
    private(&directory)?;
    let path = directory.join(format!("trim-pictures-{:016x}.js", hash()));
    // A regular file of ours under that name is this content: the name holds
    // the hash of the source. A link or anything else there is replaced.
    if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file()) {
        return Ok(path);
    }
    let staged = directory.join(format!(
        ".trim-pictures-{}-{}.tmp",
        std::process::id(),
        STAGED.fetch_add(1, Ordering::Relaxed)
    ));
    write(&staged)?;
    // Renaming over the name replaces a link there rather than following it.
    fs::rename(&staged, &path)?;
    Ok(path)
}

/// A hash of the source, so two versions of it never share a name.
fn hash() -> u64 {
    let mut hasher = DefaultHasher::new();
    SOURCE.hash(&mut hasher);
    hasher.finish()
}

/// Creates `directory` readable only by the person running this program, or
/// checks that what is already there is a directory and not a link to one.
fn private(directory: &Path) -> io::Result<()> {
    match fs::create_dir(directory) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    if !fs::symlink_metadata(directory)?.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "the pi extensions directory is not a directory",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Writes the source to `staged`, which no other run is writing.
fn write(staged: &Path) -> io::Result<()> {
    let options = || {
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        options
    };
    let mut file = match options().open(staged) {
        Ok(file) => file,
        // A run that stopped before its rename left this name behind.
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            fs::remove_file(staged)?;
            options().open(staged)?
        }
        Err(error) => return Err(error),
    };
    file.write_all(SOURCE.as_bytes())
}
