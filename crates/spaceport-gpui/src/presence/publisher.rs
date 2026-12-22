//! This instance's presence state machine: one signed claim published while
//! sharing is on, renewed before its window lapses and when the counts move,
//! and withdrawn when sharing turns off or the app quits.
//!
//! It reads no clock and opens no socket: a caller passes `now`, the share
//! directory and the key state file, so a test drives it with a fixed clock
//! and a temporary state directory. Every call does its file work on the
//! caller's thread, which the app keeps off the UI thread.
use super::{Error, key};
use spaceport_control_protocol::presence::{
    Counts, Directory, InstanceKey, Presence, PresenceRecord, RecordDirectory, Tier,
};
use std::path::PathBuf;

/// How long a record this instance signs stands for: 90 seconds, inside the
/// protocol's 120-second ceiling (D84).
pub(crate) const WINDOW_SECS: u64 = 90;
/// How old a record gets before a running publisher renews it, well inside
/// its window so a peer never sees a gap.
pub(crate) const REFRESH_SECS: u64 = 30;
/// The soonest changed counts may sign a new record, so a busy app's status
/// changes do not rewrite the directory on every tick.
pub(crate) const CHANGE_SECS: u64 = 5;

const _: () = assert!(WINDOW_SECS <= spaceport_control_protocol::presence::MAX_LIFETIME_SECS);
const _: () = assert!(REFRESH_SECS < WINDOW_SECS);

/// What one tick did, for a caller that logs or asserts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Sharing is off and nothing this run published stood, or the standing
    /// record is still current.
    Idle,
    Published,
    Refreshed,
    Withdrawn,
}

/// What this run last published: enough to know when to renew it and which
/// record to withdraw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Published {
    instance: InstanceKey,
    counts: Counts,
    issued_at: u64,
    expires_at: u64,
    sequence: u64,
}

impl Published {
    /// Whether this claim has lapsed, reached its renewal age, or the counts
    /// moved long enough ago to sign a new one.
    fn due(self, counts: Counts, now: u64) -> bool {
        now >= self.expires_at
            || now >= self.issued_at.saturating_add(REFRESH_SECS)
            || (counts != self.counts && now >= self.issued_at.saturating_add(CHANGE_SECS))
    }
}

/// The publisher one instance runs: it holds its signing state across ticks
/// and leaves one record in the share directory while sharing is on.
pub(crate) struct Publisher {
    directory: RecordDirectory,
    key_path: PathBuf,
    key: Option<key::State>,
    published: Option<Published>,
}

impl Publisher {
    pub(crate) fn new(root: impl Into<PathBuf>, key_path: impl Into<PathBuf>) -> Self {
        Self {
            directory: RecordDirectory::in_directory(root),
            key_path: key_path.into(),
            key: None,
            published: None,
        }
    }

    /// One step at `now`, the caller's Unix seconds: publishes while sharing
    /// is on and due, and withdraws the record this run published when sharing
    /// is off. With sharing off and nothing published, it touches no file.
    pub(crate) fn tick(
        &mut self,
        enabled: bool,
        counts: Counts,
        now: u64,
    ) -> Result<Action, Error> {
        if !enabled {
            return self.withdraw();
        }
        if let Some(published) = self.published
            && !published.due(counts, now)
        {
            return Ok(Action::Idle);
        }
        let expires_at = now.checked_add(WINDOW_SECS).ok_or(Error::Clock)?;
        let key_path = self.key_path.clone();
        let (instance, sequence, record) = {
            let state = self.state()?;
            let sequence = state.next_sequence(&key_path)?;
            let presence = Presence {
                instance: state.key.instance(),
                tier: Tier::Presence,
                counts,
                issued_at: now,
                expires_at,
                sequence,
            };
            let record = PresenceRecord::sign(presence, &state.key)?;
            (presence.instance, sequence, record)
        };
        self.directory
            .publish(&record)
            .map_err(|source| Error::Record {
                action: "publish",
                source,
            })?;
        let action = if self.published.is_some() {
            Action::Refreshed
        } else {
            Action::Published
        };
        self.published = Some(Published {
            instance,
            counts,
            issued_at: now,
            expires_at,
            sequence,
        });
        Ok(action)
    }

    /// Takes back the record this run published. Idempotent; a record left by
    /// an earlier run, or a run with sharing off, is not touched.
    pub(crate) fn withdraw(&mut self) -> Result<Action, Error> {
        let Some(published) = self.published else {
            return Ok(Action::Idle);
        };
        self.directory
            .withdraw(published.instance)
            .map_err(|source| Error::Record {
                action: "withdraw",
                source,
            })?;
        self.published = None;
        Ok(Action::Withdrawn)
    }

    fn state(&mut self) -> Result<&mut key::State, Error> {
        if self.key.is_none() {
            self.key = Some(key::State::load_or_create(&self.key_path)?);
        }
        let Some(state) = self.key.as_mut() else {
            unreachable!("the presence key was loaded just above")
        };
        Ok(state)
    }
}
