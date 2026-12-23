//! What this machine holds where a preset points.
//!
//! The device opens the project directory and starts the agent, so a preview
//! adds what this machine finds there as one more reason not to launch now: a
//! directory it lacks and an agent it cannot find are named beside the steps
//! Rex revision 31 cannot create. The check reads the file system and `PATH`
//! only, so it never contacts a device.

use std::{
    env,
    ffi::OsStr,
    fs,
    io::ErrorKind,
    os::unix::fs::MetadataExt,
    path::{MAIN_SEPARATOR, Path},
};

/// What a machine finds at a preset's project directory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Located {
    Directory,
    File,
    Missing,
    /// The path could not be inspected at all: a parent without search
    /// permission, or another error that is not the path's absence. Named
    /// apart from `Missing` so a reader is not told a directory does not
    /// exist when this process merely cannot look.
    Unreadable,
}

/// The machine a preview asks. A test supplies its own answers, so no check
/// reads the real file system or `PATH`.
pub(crate) trait Local {
    fn directory(&self, directory: &str) -> Located;
    fn agent(&self, agent: &str) -> bool;
}

/// This machine: its file system and this process's `PATH`.
pub(crate) struct Machine;

impl Machine {
    pub(crate) fn here() -> Self {
        Self
    }
}

impl Local for Machine {
    fn directory(&self, directory: &str) -> Located {
        match fs::metadata(directory) {
            Ok(meta) if meta.is_dir() => Located::Directory,
            Ok(_) => Located::File,
            Err(error) if error.kind() == ErrorKind::NotFound => Located::Missing,
            Err(_) => Located::Unreadable,
        }
    }

    /// An agent written as a path is that one executable; a bare name is found
    /// the way a shell finds it, one `PATH` entry at a time.
    fn agent(&self, agent: &str) -> bool {
        if agent.contains(MAIN_SEPARATOR) {
            return executable(Path::new(agent));
        }
        env::var_os("PATH").is_some_and(|path| on_path(agent, &path))
    }
}

/// Whether a name a shell would look up is an executable file in one of these
/// entries.
fn on_path(agent: &str, path: &OsStr) -> bool {
    env::split_paths(path).any(|entry| executable(&entry.join(agent)))
}

/// A file this process's user may run: regular, and executable by the class
/// the user falls in by owner or group id (owner, own group, or everyone
/// else). Never runs it. Supplementary groups go unconsulted: a file that is
/// executable only through one of them reads as not runnable here.
fn executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    let mode = meta.mode();
    if meta.uid() == nix::unistd::geteuid().as_raw() {
        return mode & 0o100 != 0;
    }
    if meta.gid() == nix::unistd::getegid().as_raw() {
        return mode & 0o010 != 0;
    }
    mode & 0o001 != 0
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "2026-12-18: a fixture whose permissions or file must exist fails the test"
)]
mod tests;
