// ABOUTME: Reads bounded state files and writes atomic snapshots on a worker.
// ABOUTME: Preserves rejected source bytes in a private sibling file.
//! Small app-owned JSON state files. Reads are bounded, writes replace the
//! file atomically, and the latest value is saved on a worker so a change made
//! on the UI thread never waits for the disk. A value the disk refused is kept
//! and tried again, so nothing on the UI thread has to notice or retry it.

mod error;
mod localize;

pub use error::{Error, Result};

use serde::Serialize;
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle},
};

/// The file's bytes, or `None` when it does not exist yet.
pub fn read(path: &Path, limit: u64) -> Result<Option<Vec<u8>>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(Error::Size {
            path: path.to_owned(),
            limit,
        });
    }
    Ok(Some(bytes))
}

/// Keeps the bytes a caller rejected before it allows replacement writes to `path`.
pub fn preserve_rejected(path: &Path, bytes: &[u8]) -> Result<PathBuf> {
    let mut backup = backup_of(path)?;
    backup.file.write_all(bytes)?;
    keep_backup(backup)
}

/// Keeps a rejected file whole without holding it in memory. Above `limit`
/// bytes no backup is kept and the caller must not replace the original.
pub fn preserve_rejected_file(path: &Path, limit: u64) -> Result<PathBuf> {
    let mut source = fs::File::open(path)?;
    let too_large = || Error::Size {
        path: path.to_owned(),
        limit,
    };
    if source.metadata()?.len() > limit {
        return Err(too_large());
    }
    let mut backup = backup_of(path)?;
    // The source may grow after the metadata check. Bound the copy itself
    // and probe for another byte before keeping the backup.
    io::copy(&mut (&mut source).take(limit), &mut backup.file)?;
    if source.read(&mut [0])? != 0 {
        return Err(too_large());
    }
    keep_backup(backup)
}

/// A rejected file's copy, and the folder it sits in.
struct Backup {
    file: tempfile::NamedTempFile,
    #[cfg(unix)]
    parent: PathBuf,
}

/// A private file beside `path`, named for it, to copy rejected bytes into.
fn backup_of(path: &Path) -> Result<Backup> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::MissingRoot(path.to_owned()))?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    let mut prefix = path
        .file_name()
        .ok_or_else(|| Error::MissingRoot(path.to_owned()))?
        .to_owned();
    prefix.push(".rejected-");
    let file = tempfile::Builder::new()
        .prefix(&prefix)
        .tempfile_in(parent)?;
    Ok(Backup {
        file,
        #[cfg(unix)]
        parent: parent.to_owned(),
    })
}

/// Puts a written backup on the disk under its own name.
fn keep_backup(backup: Backup) -> Result<PathBuf> {
    backup.file.as_file().sync_all()?;
    #[cfg(unix)]
    fs::File::open(&backup.parent)?.sync_all()?;
    let (_, saved) = backup.file.keep().map_err(|error| error.error)?;
    tracing::warn!(path = %saved.display(), "Preserved rejected state file");
    Ok(saved)
}

pub fn write<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::MissingRoot(path.to_owned()))?;
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    // Buffered: the serializer writes each escape and punctuation mark on its
    // own, which unbuffered is a system call apiece.
    let mut buffer = io::BufWriter::new(&mut file);
    serde_json::to_writer(&mut buffer, value)?;
    buffer.write_all(b"\n")?;
    buffer.flush()?;
    drop(buffer);
    // No fsync: on macOS it is F_FULLFSYNC, which can outlast GPUI's 100 ms
    // quit budget. The rename still replaces the file atomically, and a file
    // torn by power loss is rejected on load in favor of the defaults.
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

/// How long the worker waits before it tries a value it could not write
/// again. A file that cannot be written is not rewritten on every save, and
/// the value is never dropped: what the last attempt could not write, the next
/// one does.
const RETRY: std::time::Duration = std::time::Duration::from_secs(1);

/// Saves the most recent value handed to it. Values replaced before the
/// worker reads them are never written, and one the disk refused stays until a
/// newer value replaces it or the writer stops.
pub struct Writer<T> {
    pending: Arc<Mutex<Option<T>>>,
    wake: Option<mpsc::SyncSender<()>>,
    worker: JoinHandle<()>,
}

impl<T: Serialize + Send + 'static> Writer<T> {
    pub fn start(name: &str, path: PathBuf) -> io::Result<Self> {
        Self::start_with_initialization(name, path, |_| ())
    }

    /// Runs `initialize` on the worker before any write, and keeps what it
    /// returns until the worker exits, so a guard outlives the last write.
    pub fn start_with_initialization<G: Send + 'static>(
        name: &str,
        path: PathBuf,
        initialize: impl FnOnce(&Path) -> G + Send + 'static,
    ) -> io::Result<Self> {
        let pending = Arc::new(Mutex::new(None::<T>));
        let mailbox = pending.clone();
        let (wake, receiver) = mpsc::sync_channel(1);
        let label = name.to_owned();
        let worker = thread::Builder::new().name(name.into()).spawn(move || {
            let _lifetime = initialize(&path);
            // The value this worker holds because it could not write it, kept
            // for the next attempt.
            let mut unwritten: Option<T> = None;
            loop {
                // Waits for the next value, or for the retry when the last one
                // could not be written. Nothing is retried in a tight loop:
                // each attempt follows a wake or one passed interval.
                let stopped = match unwritten.is_some() {
                    true => matches!(
                        receiver.recv_timeout(RETRY),
                        Err(mpsc::RecvTimeoutError::Disconnected)
                    ),
                    false => receiver.recv().is_err(),
                };
                // A newer value is the one worth writing: it replaces one that
                // could not be, and the older one is never written.
                if let Ok(mut pending) = mailbox.lock()
                    && let Some(latest) = pending.take()
                {
                    unwritten = Some(latest);
                }
                if let Some(snapshot) = unwritten.take()
                    && let Err(error) = write(&path, &snapshot)
                {
                    tracing::warn!(%error, file = label, "Cannot save state");
                    unwritten = Some(snapshot);
                }
                if stopped {
                    break;
                }
            }
        })?;
        Ok(Self {
            pending,
            wake: Some(wake),
            worker,
        })
    }

    /// Replaces the pending value. Does nothing once the writer is stopped.
    pub fn save(&self, value: T) {
        let Some(wake) = &self.wake else {
            return;
        };
        if let Ok(mut pending) = self.pending.lock() {
            *pending = Some(value);
        }
        // A full wake queue already guarantees that the latest value is read.
        let _ = wake.try_send(());
    }

    /// Closes the wake sender without waiting. The worker still writes the
    /// value already pending, then exits.
    pub fn stop(&mut self) {
        drop(self.wake.take());
    }

    /// Writes whatever is still pending, then stops the worker. Blocks, so
    /// callers run it off the UI thread.
    pub fn finish(mut self) {
        self.stop();
        if self.worker.join().is_err() {
            tracing::warn!("State writer panicked");
        }
    }
}

#[cfg(test)]
mod tests;
