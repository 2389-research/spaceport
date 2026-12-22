//! The one live publisher for a state directory.
//!
//! Two Spaceport apps can run on one state directory: a second window launched
//! with `--socket` bypasses the single-instance handoff and starts beside the
//! first. An advisory lock on a file beside the key state keeps their
//! publishers apart, so one app owns the key, the sequence and the record at a
//! time and the other one writes nothing and withdraws nothing.
//!
//! The lock is a plain file the OS holds for as long as the publisher keeps it
//! open: a publisher that quits, or crashes, releases it, and the next app to
//! tick takes it over.
use super::Error;
use std::{
    fs::{self, TryLockError},
    io,
    path::Path,
};

/// An exclusive claim on a state directory's presence record. Dropping it
/// releases the lock, so the next publisher can take over on its next tick.
pub(super) struct Owner {
    pub(super) _lock: fs::File,
}

impl Drop for Owner {
    fn drop(&mut self) {
        // `flock` belongs to the open file description, not to the descriptor:
        // a duplicate of that description — a child forked by another thread
        // while the lock was open — keeps the lock held after this descriptor
        // is closed, and the next publisher would see its own state directory
        // still locked (one macOS CI run, 2026-12-22, failed `second.tick` for
        // exactly that). `unlock` releases the description's lock for every
        // descriptor at once, so the release never waits on another copy.
        let _ = self._lock.unlock();
    }
}

impl Owner {
    /// The lock file at `path`, or `None` while another publisher holds it.
    /// The file carries no bytes and is private like the key state it guards.
    pub(super) fn acquire(path: &Path) -> Result<Option<Self>, Error> {
        let directory = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .ok_or_else(|| Error::NoParent {
                path: path.to_owned(),
            })?;
        fs::create_dir_all(directory).map_err(|source| Error::CreateDirectory {
            path: directory.to_owned(),
            source,
        })?;
        match fs::symlink_metadata(path) {
            Ok(metadata) if !metadata.is_file() => {
                return Err(Error::NotFile {
                    path: path.to_owned(),
                });
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(Error::Read {
                    path: path.to_owned(),
                    source: error,
                });
            }
            _ => {}
        }
        let mut options = fs::OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let lock = options.open(path).map_err(|source| Error::Lock {
            path: path.to_owned(),
            source,
        })?;
        // The lock is empty, and keeping it private matches the key state it
        // guards: an existing loose file is narrowed like the key file is.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            lock.set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|source| Error::Write {
                    path: path.to_owned(),
                    source,
                })?;
        }
        match lock.try_lock() {
            Ok(()) => Ok(Some(Self { _lock: lock })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(source)) => Err(Error::Lock {
                path: path.to_owned(),
                source,
            }),
        }
    }
}
