//! The environment of the SSH tools this crate starts. A GUI application on
//! macOS inherits launchd's environment: a `PATH` without Homebrew and the
//! system agent socket, so `ssh` would be the system build and would not see
//! the keys a user's shell configures, such as a security key in another
//! agent. The application supplies how its children get the user's login
//! environment, and every `ssh` and `ssh-keygen` started here uses it.
//!
//! A command carrying an environment of its own makes the standard library
//! fork this whole threaded process instead of `posix_spawn`, unless the
//! program is an absolute path needing no `PATH` search. So a program is
//! resolved here first, as `exec` would find it, and the child is started by
//! that path.
//!
//! On Windows the tools are OpenSSH for Windows: the copy Windows installs as
//! an optional feature, and only without it the first one on `PATH`.
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

static APPLY: OnceLock<fn(&mut Command)> = OnceLock::new();

/// Sets, once per process, how this crate's SSH children get the user's
/// environment. `apply` may block the first time it runs; it is only called
/// where the command is built, which is off the UI thread. Returns `false`
/// when one was already set, which is kept.
pub fn set_command_environment(apply: fn(&mut Command)) -> bool {
    APPLY.set(apply).is_ok()
}

/// `program`, an OpenSSH tool such as `ssh`, with the application's
/// environment applied. The program is resolved first, as [`resolve`] finds
/// it, so starting it needs no `PATH` search; on Windows it is found by
/// [`locate`].
pub(crate) fn command(program: &str) -> Command {
    let path = child_path();
    let mut command = crate::new_command(located(program, path.as_deref()));
    if let Some(apply) = APPLY.get() {
        apply(&mut command);
    }
    command
}

/// The `PATH` this crate's children run with: the one the application's hook
/// gives them, else this process's. The probe is built but never started, so
/// asking costs no login shell.
fn child_path() -> Option<OsString> {
    let mut probe = crate::new_command("");
    if let Some(apply) = APPLY.get() {
        apply(&mut probe);
    }
    probe
        .get_envs()
        .find(|(key, _)| *key == OsStr::new("PATH"))
        .and_then(|(_, value)| value)
        .map(OsStr::to_owned)
        .or_else(|| std::env::var_os("PATH"))
}

/// `program` as [`command`] starts it: the path `exec` would run, else the
/// bare name, which fails as not found when it starts, as it did before.
fn located(program: &str, path: Option<&OsStr>) -> OsString {
    // A relative program, and a relative `PATH` entry, resolve from a working
    // directory. No caller of [`command`] changes the one its child gets, so
    // this process's is that one.
    let cwd = std::env::current_dir().ok();
    #[cfg(windows)]
    let found = locate(
        program,
        path,
        std::env::var_os("SystemRoot").as_deref(),
        cwd.as_deref(),
        Path::is_file,
    );
    #[cfg(not(windows))]
    let found =
        resolve(program, path, cwd.as_deref(), runnable).unwrap_or_else(|| PathBuf::from(program));
    found.into_os_string()
}

/// `program` where `exec` would find it: a name with a path separator in it is
/// a path and is not searched for, and a bare name is the first `PATH` entry
/// that has it runnable. Entries are searched in order, and a relative entry,
/// or an empty one standing for the working directory, is searched from `cwd`
/// rather than skipped: skipping it would run a different binary than the
/// user's shell does. `cwd` is `None` when it cannot be read, which skips
/// those entries because nothing else can make them absolute.
fn resolve(
    program: &str,
    path: Option<&OsStr>,
    cwd: Option<&Path>,
    runnable: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    // Either spelling of a separator, as the standard library counts them.
    if program.contains(std::path::is_separator) {
        return absolute(Path::new(program), cwd);
    }
    path.into_iter()
        .flat_map(std::env::split_paths)
        .filter_map(|dir| absolute(&dir, cwd))
        .map(|dir| dir.join(program))
        .find(|candidate| runnable(candidate))
}

/// `path` made absolute, from `cwd` when it is relative.
fn absolute(path: &Path, cwd: Option<&Path>) -> Option<PathBuf> {
    if path.is_absolute() {
        Some(path.to_owned())
    } else {
        cwd.map(|cwd| cwd.join(path))
    }
}

/// A regular file with an execute bit on Unix; Windows has no execute bit.
#[cfg(unix)]
fn runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
}

/// Where `program` is on Windows: `program.exe` in `SystemRoot\System32\OpenSSH`,
/// else in the first `PATH` entry that has it, searched as [`resolve`] searches
/// them. The system copy comes first because `PATH` often leads with Git's
/// MSYS `ssh`, which keeps its own home and prints known hosts files as
/// `/c/...` paths, so neither the user's config nor their host keys would be
/// the ones Windows OpenSSH uses. With neither, the bare name is spawned and
/// fails as not found, which callers already report.
#[cfg(windows)]
fn locate(
    program: &str,
    path: Option<&OsStr>,
    system_root: Option<&OsStr>,
    cwd: Option<&Path>,
    exists: impl Fn(&Path) -> bool,
) -> PathBuf {
    let file = format!("{program}.exe");
    let system = system_root
        .map(|root| Path::new(root).join("System32").join("OpenSSH"))
        .map(|dir| dir.join(&file))
        .filter(|candidate| exists(candidate));
    system
        .or_else(|| resolve(&file, path, cwd, exists))
        .unwrap_or_else(|| PathBuf::from(file))
}

#[cfg(test)]
mod tests;
