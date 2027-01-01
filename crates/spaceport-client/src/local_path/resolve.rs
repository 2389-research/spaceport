// ABOUTME: Resolves local filesystem paths one symlink step at a time while refusing network shares.
// ABOUTME: Opens checked local files without blocking on FIFOs or following trailing symlinks on Unix.
use std::{
    fs::File,
    path::{Component, Path, PathBuf, Prefix},
};

/// Symlinks followed while resolving one path, Linux's `MAXSYMLINKS`.
const MAX_SYMLINKS: usize = 40;

/// Why a path has no local resolved path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unresolved {
    /// A step of the path is not there.
    Missing,
    /// A step could not be read, or is not a file name at all.
    Unreadable,
    /// The path leads to another machine.
    Remote,
    /// More symlinks than a path may follow.
    Loop,
}

fn is_remote_with_prefix(path: &Path, prefix: Option<Prefix<'_>>) -> bool {
    match prefix {
        Some(prefix) => !matches!(prefix, Prefix::Disk(_) | Prefix::VerbatimDisk(_)),
        None => {
            let raw = path.as_os_str().to_string_lossy();
            raw.starts_with("//")
                || raw.starts_with("\\\\")
                || (cfg!(unix) && path.starts_with("/net"))
        }
    }
}

/// Whether `path` may name a share on another machine, which the system
/// would reach out to, credentials and all, merely to look at. On Windows
/// only a drive letter (`C:\…` or `\\?\C:\…`) is known to be local: a UNC
/// path, a device path, or a verbatim one such as
/// `\\?\GLOBALROOT\Device\Mup\…` can reach the network. Elsewhere it is the
/// automounter's `/net` host map or a share prefix (`//` or `\\`).
pub fn is_remote(path: &Path) -> bool {
    let prefix = match path.components().next() {
        Some(Component::Prefix(prefix)) => Some(prefix.kind()),
        _ => None,
    };
    is_remote_with_prefix(path, prefix)
}

/// `path` with every symlink resolved, one step at a time, so a link that
/// leads to another machine is refused before anything follows it, unlike
/// `canonicalize`.
pub fn real_path(path: &Path) -> Result<PathBuf, Unresolved> {
    let unread = |error: std::io::Error| match error.kind() {
        std::io::ErrorKind::NotFound => Unresolved::Missing,
        _ => Unresolved::Unreadable,
    };
    if is_remote(path) {
        return Err(Unresolved::Remote);
    }
    let start = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().map_err(unread)?.join(path)
    };
    if is_remote(&start) {
        return Err(Unresolved::Remote);
    }
    let mut resolved = PathBuf::new();
    let mut pending: Vec<_> = start
        .components()
        .map(|component| component.as_os_str().to_owned())
        .collect();
    pending.reverse();
    let mut followed = 0;
    while let Some(part) = pending.pop() {
        let component = Path::new(&part)
            .components()
            .next()
            .ok_or(Unresolved::Unreadable)?;
        match component {
            Component::CurDir => continue,
            Component::ParentDir => {
                resolved.pop();
                continue;
            }
            // A root or prefix, from the path or an absolute link target,
            // starts over from there.
            Component::RootDir | Component::Prefix(_) => resolved.push(&part),
            Component::Normal(name) => resolved.push(name),
        }
        if is_remote(&resolved) {
            return Err(Unresolved::Remote);
        }
        // A drive prefix needs its following root before filesystem lookup.
        if matches!(component, Component::Prefix(_)) && !pending.is_empty() {
            continue;
        }
        if !std::fs::symlink_metadata(&resolved)
            .map_err(unread)?
            .is_symlink()
        {
            continue;
        }
        followed += 1;
        if followed > MAX_SYMLINKS {
            return Err(Unresolved::Loop);
        }
        let target = std::fs::read_link(&resolved).map_err(unread)?;
        if is_remote(&target) {
            return Err(Unresolved::Remote);
        }
        resolved.pop();
        pending.extend(
            target
                .components()
                .rev()
                .map(|component| component.as_os_str().to_owned()),
        );
    }
    Ok(resolved)
}

/// Opens `path` read-only without blocking on a FIFO or following a final
/// symlink on Unix.
#[cfg(unix)]
pub fn open_without_blocking(path: &Path) -> std::io::Result<File> {
    use rustix::fs::{Mode, OFlags};
    let flags =
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NOFOLLOW;
    Ok(rustix::fs::open(path, flags, Mode::empty())?.into())
}

/// Opens `path` read-only on non-Unix platforms.
#[cfg(not(unix))]
pub fn open_without_blocking(path: &Path) -> std::io::Result<File> {
    File::open(path)
}

#[cfg(test)]
mod tests;
