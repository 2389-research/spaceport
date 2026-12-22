//! The private state file that keeps this instance's signing key and the
//! newest sequence it signed, so a peer keeps accepting one instance across
//! launches and never sees its sequence stand still.
//!
//! The file is created under a private mode, refused unless it is a regular
//! file, and loaded bounded. Its bytes are never logged or put in an error.
use super::Error;
use spaceport_control_protocol::presence::SigningKey;
use std::{
    fs,
    io::{self, Read as _, Write as _},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

/// The most one key state file may be. An Ed25519 PKCS#8 document is far
/// smaller; anything past this is not a file this build wrote.
pub(super) const KEY_LIMIT: u64 = 1024;
/// The newest sequence, big-endian, before the private key's bytes.
const SEQUENCE_BYTES: usize = 8;

static NEXT: AtomicU64 = AtomicU64::new(1);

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
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        match options.open(path) {
            Ok(mut file) => {
                let written = file
                    .write_all(&bytes)
                    .and_then(|()| file.sync_all())
                    .map_err(|source| Error::Write {
                        path: path.to_owned(),
                        source,
                    });
                if let Err(error) = written {
                    // This call created the file, so a half-written key does
                    // not survive to be mistaken for a real one.
                    let _ = fs::remove_file(path);
                    return Err(error);
                }
                Ok(state)
            }
            // Another launch created the key between the check and this open:
            // its key is the instance's key.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Self::read(path),
            Err(source) => Err(Error::Write {
                path: path.to_owned(),
                source,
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
    let temp = directory.join(format!(
        ".presence-key-{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&temp).map_err(|source| Error::Write {
        path: temp.clone(),
        source,
    })?;
    let written: Result<(), Error> = (|| {
        file.write_all(bytes).map_err(|source| Error::Write {
            path: temp.clone(),
            source,
        })?;
        file.sync_all().map_err(|source| Error::Write {
            path: temp.clone(),
            source,
        })
    })();
    drop(file);
    if let Err(error) = written {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    if let Err(source) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(Error::Write {
            path: path.to_owned(),
            source,
        });
    }
    #[cfg(unix)]
    if let Ok(directory) = fs::File::open(directory) {
        let _ = directory.sync_all();
    }
    Ok(())
}
