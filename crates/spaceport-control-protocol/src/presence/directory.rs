//! Where peers' records sit, and the one place this build keeps them: one
//! directory on this machine.
//!
//! [`Directory`] is the seam discovery sits behind later. This build has one
//! implementation, [`RecordDirectory`], which reads and writes signed records
//! as one file per instance in a directory a caller names: no socket, no
//! listener, no second process and no path outside that directory.
//!
//! A poll reads bytes and checks each record against its own signature. It
//! never decides whether the key is one to believe: that is [`super::PresenceRecord::open`],
//! and the caller keeps the [`super::KnownInstances`] it accepts.
mod error;

pub use error::Error;

use super::{InstanceKey, MAX_BYTES, MAX_CLOCK_SKEW_SECS, PresenceRecord};
use std::{
    collections::BTreeMap,
    fs, io,
    io::Read as _,
    path::{Path, PathBuf},
};

/// The entries one poll reads. A directory holding more is read up to this
/// limit and [`Poll::skipped`] says how many were left, so a crowded directory
/// never grows the answer without a bound.
pub const MAX_RECORDS: usize = 64;

/// What every record file is named after its instance's hex key.
const SUFFIX: &str = ".presence";

/// What one [`Directory::poll`] found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Poll {
    records: Vec<PresenceRecord>,
    unreadable: usize,
    expired: usize,
    skipped: usize,
}

impl Poll {
    /// A poll answered from another directory, such as a peer transport:
    /// `records` are the records it found, one per instance at its newest
    /// sequence, and the counts are what it could not list — read, stood when
    /// written and past their window at `now`, or left past [`MAX_RECORDS`].
    /// The caller keeps those invariants; the records are read, not believed.
    pub fn new(
        records: Vec<PresenceRecord>,
        unreadable: usize,
        expired: usize,
        skipped: usize,
    ) -> Self {
        Self {
            records,
            unreadable,
            expired,
            skipped,
        }
    }

    /// One record per instance, its newest sequence, by instance key. These are
    /// read, not believed: a record from a key the caller has not accepted is
    /// still here.
    pub fn records(&self) -> &[PresenceRecord] {
        &self.records
    }

    /// How many files held no record this build can read: a length that is not
    /// one record's, a version or tier it does not know, or a signature that
    /// does not match the bytes it covers.
    pub fn unreadable(&self) -> usize {
        self.unreadable
    }

    /// How many records stood when they were written and had passed their
    /// window at the moment this poll was given: silence at expiry is
    /// revocation, so an expired record is counted and not listed.
    pub fn expired(&self) -> usize {
        self.expired
    }

    /// How many entries past [`MAX_RECORDS`] this poll did not read.
    pub fn skipped(&self) -> usize {
        self.skipped
    }
}

/// Where an instance leaves its own claim and finds its peers'.
///
/// Three calls are all a caller needs, so discovery arriving later is another
/// implementation of them and no change to the record, the flag or the surface.
pub trait Directory {
    /// Leaves `record` for a peer to find, replacing what this instance left
    /// before.
    fn publish(&self, record: &PresenceRecord) -> Result<(), Error>;

    /// Takes this instance's record back, so its row leaves the next poll. An
    /// instance that left nothing is already withdrawn.
    fn withdraw(&self, instance: InstanceKey) -> Result<(), Error>;

    /// Every record a peer left here that stands at `now`: the moment is the
    /// caller's, so no directory reads a clock of its own. Nothing is
    /// remembered between polls: a record withdrawn is gone from the next one,
    /// and one whose window has passed is counted in [`Poll::expired`] rather
    /// than listed.
    fn poll(&self, now: u64) -> Result<Poll, Error>;
}

/// A [`Directory`] in one local directory: one file per instance, named for the
/// key that signed it.
///
/// The directory is the caller's choice, so a test passes a temporary one and
/// the app passes a directory under this instance's own state.
pub struct RecordDirectory {
    root: PathBuf,
}

impl RecordDirectory {
    pub fn in_directory(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The file one instance's record lives in.
    fn entry(&self, instance: InstanceKey) -> PathBuf {
        self.root.join(format!("{instance}{SUFFIX}"))
    }

    fn failed(&self, action: &'static str, path: PathBuf, source: io::Error) -> Error {
        Error::Io {
            action,
            path,
            source,
        }
    }

    /// One record from one file, or `None` for a file this build cannot read as
    /// one. `None` is not a forged record: a signature that does not match its
    /// bytes, a file of another length and a version this build does not know
    /// are all just files that are not a record here.
    fn read(&self, name: &str) -> Result<Option<PresenceRecord>, Error> {
        let path = self.root.join(name);
        let file =
            fs::File::open(&path).map_err(|source| self.failed("open", path.clone(), source))?;
        // One record is `MAX_BYTES`; reading one byte more tells a longer file
        // apart without reading all of it.
        let mut bytes = Vec::with_capacity(MAX_BYTES);
        file.take(MAX_BYTES.saturating_add(1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|source| self.failed("read", path, source))?;
        Ok(PresenceRecord::from_bytes(&bytes)
            .ok()
            .filter(|record| record.signature_matches() && record.lifetime_valid()))
    }
}

impl Directory for RecordDirectory {
    fn publish(&self, record: &PresenceRecord) -> Result<(), Error> {
        let instance = record.presence().instance;
        fs::create_dir_all(&self.root)
            .map_err(|source| self.failed("create", self.root.clone(), source))?;
        // Written beside its name and renamed over it, so a peer polling at the
        // same moment sees the record it had or this one, never half of either.
        let staging = self.root.join(format!(".{instance}{SUFFIX}"));
        fs::write(&staging, record.to_bytes())
            .map_err(|source| self.failed("write", staging.clone(), source))?;
        let placed = self.entry(instance);
        fs::rename(&staging, &placed).map_err(|source| {
            // The half-written file is this call's, and a poll would skip it.
            let _ = fs::remove_file(&staging);
            self.failed("replace", placed.clone(), source)
        })
    }

    fn withdraw(&self, instance: InstanceKey) -> Result<(), Error> {
        let path = self.entry(instance);
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            // Nothing left is the state withdraw asks for.
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(source) => Err(self.failed("remove", path, source)),
        }
    }

    fn poll(&self, now: u64) -> Result<Poll, Error> {
        let entries = match fs::read_dir(&self.root) {
            Ok(entries) => entries,
            // A directory nothing has published to holds no peers, which is not
            // a failure to read it.
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Poll::default()),
            Err(source) => return Err(self.failed("read", self.root.clone(), source)),
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|source| self.failed("read", self.root.clone(), source))?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            // A dot file is a publish in flight, never a record.
            if name.starts_with('.') || !name.ends_with(SUFFIX) {
                continue;
            }
            names.push(name.to_owned());
        }
        // A directory lists in no order of its own, and two polls of the same
        // directory answer alike.
        names.sort();
        let mut poll = Poll {
            skipped: names.len().saturating_sub(MAX_RECORDS),
            ..Poll::default()
        };
        let mut newest: BTreeMap<InstanceKey, PresenceRecord> = BTreeMap::new();
        for name in names.iter().take(MAX_RECORDS) {
            let record = match self.read(name) {
                Ok(Some(record)) => record,
                Ok(None) => {
                    // A file this build cannot read is not a peer, and one of
                    // them does not hide the rest.
                    poll.unreadable += 1;
                    continue;
                }
                // A record withdrawn between listing the directory and opening
                // its file is gone, not unreadable.
                Err(Error::Io { source, .. }) if source.kind() == io::ErrorKind::NotFound => {
                    continue;
                }
                Err(_) => {
                    poll.unreadable += 1;
                    continue;
                }
            };
            if !record.issued_within_skew(now) {
                let presence = record.presence();
                tracing::warn!(
                    instance = %presence.instance,
                    file = name,
                    issued_at = presence.issued_at,
                    now,
                    max_clock_skew_secs = MAX_CLOCK_SKEW_SECS,
                    "rejected presence record issued too far ahead of local clock"
                );
                poll.unreadable += 1;
                continue;
            }
            if record.presence().expires_at <= now {
                poll.expired += 1;
                continue;
            }
            let instance = record.presence().instance;
            // One file per instance is what a publish writes; two files naming
            // one instance leave the newest sequence standing.
            match newest.get(&instance) {
                Some(held) if held.presence().sequence >= record.presence().sequence => {}
                _ => {
                    newest.insert(instance, record);
                }
            }
        }
        poll.records = newest.into_values().collect();
        Ok(poll)
    }
}

#[cfg(test)]
mod tests;
