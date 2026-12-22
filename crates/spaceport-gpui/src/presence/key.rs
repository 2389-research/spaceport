//! The private state file that keeps this instance's signing key and the
//! newest sequence it signed, so a peer keeps accepting one instance across
//! launches and never sees its sequence stand still.
//!
//! The file is created under a private mode, refused unless it is a regular
//! file, and loaded bounded. Its bytes are never logged or put in an error.
//! Every write is staged in a private file and installed whole, and the
//! directory entry that names it is synced before a sequence is signed with,
//! so a failed or cut-short write never leaves a sequence a later launch can
//! reuse. The publisher holds the state directory's lock
//! ([`super::owner::Owner`]) whenever it reads or writes this file.
use super::Error;
use spaceport_control_protocol::presence::SigningKey;
use std::{
    fs,
    io::{self, Read as _, Write as _},
    path::Path,
};

/// The most one key state file may be. An Ed25519 PKCS#8 document is far
/// smaller; anything past this is not a file this build wrote.
pub(super) const KEY_LIMIT: u64 = 1024;
/// The newest sequence, big-endian, before the private key's bytes.
const SEQUENCE_BYTES: usize = 8;
/// What a staged write is named beside the key file. A file with this prefix
/// is never the key state, and one left behind by a crashed write is swept.
const STAGED_PREFIX: &str = ".presence-key-";

/// One instance's signing key and the last sequence it signed.
pub(super) struct State {
    pub(super) key: SigningKey,
    pub(super) sequence: u64,
}

impl State {
    /// The state file at `path`, or a freshly generated key saved there when
    /// no file exists yet. A file that exists is read and never replaced, so
    /// two launches keep one instance.
    pub(super) fn load_or_create(path: &Path) -> Result<Self, Error> {
        if let Ok(directory) = parent(path) {
            sweep_staged(directory);
        }
        match fs::symlink_metadata(path) {
            Ok(metadata) if !metadata.is_file() => Err(Error::NotFile {
                path: path.to_owned(),
            }),
            Ok(_) => Self::read(path),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::create(path),
            Err(source) => Err(Error::Read {
                path: path.to_owned(),
                source,
            }),
        }
    }

    /// The next sequence, greater than every one this instance signed before
    /// it, saved before the caller signs a record with it.
    pub(super) fn next_sequence(&mut self, path: &Path) -> Result<u64, Error> {
        let previous = self.sequence;
        self.sequence = previous.saturating_add(1);
        if let Err(error) = self.save(path) {
            self.sequence = previous;
            return Err(error);
        }
        Ok(self.sequence)
    }

    fn create(path: &Path) -> Result<Self, Error> {
        let directory = parent(path)?;
        fs::create_dir_all(directory).map_err(|source| Error::CreateDirectory {
            path: directory.to_owned(),
            source,
        })?;
        let key = SigningKey::generate().map_err(|source| Error::Key {
            path: path.to_owned(),
            source,
        })?;
        let state = Self { key, sequence: 0 };
        let bytes = state.bytes(path)?;
        // Written and synced in a private file first, then installed without
        // replacing anything, so a reader never meets a half-written key: a
        // launch that loses the install reads the winner's key instead.
        let staged = stage_private(directory, &bytes, path)?;
        match staged.persist_noclobber(path) {
            Ok(_) => {
                sync_directory(directory)?;
                Ok(state)
            }
            // Another launch installed the key first: its key is the
            // instance's key.
            Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => Self::read(path),
            Err(error) => Err(Error::Write {
                path: path.to_owned(),
                source: error.error,
            }),
        }
    }

    fn read(path: &Path) -> Result<Self, Error> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|source| {
                Error::Write {
                    path: path.to_owned(),
                    source,
                }
            })?;
        }
        let file = fs::File::open(path).map_err(|source| Error::Read {
            path: path.to_owned(),
            source,
        })?;
        let mut bytes = Vec::new();
        let mut limited = file.take(KEY_LIMIT.saturating_add(1));
        limited
            .read_to_end(&mut bytes)
            .map_err(|source| Error::Read {
                path: path.to_owned(),
                source,
            })?;
        if bytes.len() as u64 > KEY_LIMIT {
            return Err(Error::TooLong {
                path: path.to_owned(),
                len: bytes.len() as u64,
                limit: KEY_LIMIT,
            });
        }
        if bytes.len() <= SEQUENCE_BYTES {
            return Err(Error::EmptyKeyFile {
                path: path.to_owned(),
            });
        }
        let (sequence, key) = bytes.split_at(SEQUENCE_BYTES);
        let mut sequence_bytes = [0; SEQUENCE_BYTES];
        sequence_bytes.copy_from_slice(sequence);
        let key = SigningKey::from_private_bytes(key).map_err(|source| Error::Key {
            path: path.to_owned(),
            source,
        })?;
        Ok(Self {
            key,
            sequence: u64::from_be_bytes(sequence_bytes),
        })
    }

    fn save(&self, path: &Path) -> Result<(), Error> {
        let bytes = self.bytes(path)?;
        write_private(path, &bytes)
    }

    fn bytes(&self, path: &Path) -> Result<Vec<u8>, Error> {
        let private = self.key.private_bytes().map_err(|source| Error::Key {
            path: path.to_owned(),
            source,
        })?;
        let mut bytes = Vec::with_capacity(SEQUENCE_BYTES + private.len());
        bytes.extend_from_slice(&self.sequence.to_be_bytes());
        bytes.extend_from_slice(&private);
        Ok(bytes)
    }
}

fn parent(path: &Path) -> Result<&Path, Error> {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| Error::NoParent {
            path: path.to_owned(),
        })
}

/// Replaces `path` with `bytes` under a private mode, writing beside it and
/// renaming over it so a peer run reads one whole key state, never half of one.
fn write_private(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let directory = parent(path)?;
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
    let staged = stage_private(directory, bytes, path)?;
    staged.persist(path).map_err(|error| Error::Write {
        path: path.to_owned(),
        source: error.error,
    })?;
    sync_directory(directory)
}

/// `bytes` in a fresh private file beside `path`, synced to disk and ready to
/// be installed under its name. Dropping it removes it, so a failed install
/// leaves no file behind.
fn stage_private(
    directory: &Path,
    bytes: &[u8],
    path: &Path,
) -> Result<tempfile::NamedTempFile, Error> {
    let mut staged = tempfile::Builder::new()
        .prefix(STAGED_PREFIX)
        .tempfile_in(directory)
        .map_err(|source| Error::Write {
            path: path.to_owned(),
            source,
        })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        staged
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|source| Error::Write {
                path: path.to_owned(),
                source,
            })?;
    }
    staged
        .write_all(bytes)
        .and_then(|()| staged.as_file().sync_all())
        .map_err(|source| Error::Write {
            path: path.to_owned(),
            source,
        })?;
    Ok(staged)
}

/// Removes a staged write a crashed process left beside the key file. The
/// publisher lock is held while the key state loads, so any leftover is not a
/// write in flight and holds only an obsolete copy of the private key.
fn sweep_staged(directory: &Path) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name.starts_with(STAGED_PREFIX) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Makes a finished install of the key state file survive a crash: the file's
/// bytes are synced before the directory entry that names it is. Windows does
/// not expose a directory sync through `std::fs`, so a failure there is only
/// what the file's own sync reported.
#[cfg(unix)]
fn sync_directory(directory: &Path) -> Result<(), Error> {
    fs::File::open(directory)
        .and_then(|opened| opened.sync_all())
        .map_err(|source| Error::Write {
            path: directory.to_owned(),
            source,
        })
}

#[cfg(not(unix))]
fn sync_directory(_directory: &Path) -> Result<(), Error> {
    Ok(())
}
