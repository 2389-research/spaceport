//! What one Spaceport instance publishes about itself, and how a peer decides
//! whether to believe it.
//!
//! A [`Presence`] is a claim: which instance is talking, how much of itself it
//! offers ([`Tier::Presence`], counts only), how many sessions and agents it is
//! running by status, and the window the claim stands for. A [`PresenceRecord`]
//! is that claim with the Ed25519 signature that binds it to the instance's
//! key, written as one fixed-width body of bytes.
//!
//! # The bytes
//!
//! The body is canonical: version byte, the 32-byte public key, the tier byte,
//! six four-byte counts, then `issued_at`, `expires_at` and `sequence` as six
//! eight-byte fields, all big-endian, and nothing else. The signature's 64
//! bytes follow the body. [`MAX_BYTES`] is both the whole record and the only
//! length this build reads, so one claim has one encoding and a signature
//! covers every byte of it.
//!
//! # Reading is not believing
//!
//! [`PresenceRecord::from_bytes`] only reads. [`PresenceRecord::open`] is the
//! one place a record is believed, and it refuses a forged record, one from a
//! key this Spaceport has not accepted, a validity outside the seconds a
//! record may claim, one whose window has passed, and a sequence no newer than
//! the one already heard from that instance. Each refusal is its own [`Error`]
//! variant, matched rather than read.
//!
//! Nothing in the record listens, connects, reads a file or asks the clock: a
//! caller passes `now`, keeps the [`KnownInstances`] it can save, and writes
//! [`SigningKey::private_bytes`] to a private state file.
//!
//! [`Directory`] is where those records sit. This build has one implementation,
//! a local directory, and it does read and write files, so a caller runs it off
//! the UI thread.
mod directory;
mod error;
mod key;

#[cfg(test)]
mod tests;

pub use directory::{Directory, Error as DirectoryError, MAX_RECORDS, Poll, RecordDirectory};
pub use error::Error;
pub use key::SigningKey;

use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use spaceport_client::protocol::AgentStatus;
use std::{collections::BTreeMap, fmt};

/// The record version this build writes, and the only one it reads.
pub const VERSION: u8 = 1;

/// The bytes of an instance's public key.
pub const INSTANCE_BYTES: usize = 32;

/// The bytes of one signature.
const SIGNATURE_BYTES: usize = 64;

/// The longest validity a record may claim, in seconds. Silence at expiry is
/// revocation, so a claim reaching further than this is refused rather than
/// believed until a date one instance chose.
pub const MAX_LIFETIME_SECS: u64 = 120;

/// The farthest ahead of the reader's clock a record may claim to have been
/// issued, in seconds. Bounding future clock skew stops a peer from
/// post-dating `issued_at` to keep a record alive past [`MAX_LIFETIME_SECS`].
pub const MAX_CLOCK_SKEW_SECS: u64 = 60;

const VERSION_AT: usize = 0;
const INSTANCE_AT: usize = VERSION_AT + 1;
const TIER_AT: usize = INSTANCE_AT + INSTANCE_BYTES;
const COUNTS_AT: usize = TIER_AT + 1;
const TIMES_AT: usize = COUNTS_AT + 4 * 6;
/// The signed body: every field above, and no byte of the signature.
const BODY_BYTES: usize = TIMES_AT + 8 * 3;
/// The most bytes one record is, and the only length this build reads.
pub const MAX_BYTES: usize = BODY_BYTES + SIGNATURE_BYTES;

/// One instance's public key: the identity every record of it is checked
/// against. A peer accepts an instance by remembering this key once.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstanceKey([u8; INSTANCE_BYTES]);

impl InstanceKey {
    pub const fn from_bytes(bytes: [u8; INSTANCE_BYTES]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; INSTANCE_BYTES] {
        &self.0
    }
}

impl fmt::Debug for InstanceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for InstanceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// How much of itself an instance offers a peer. The ladder starts at
/// presence, which is counts and never a name; every wider level is its own
/// grant and its own record shape, so this version signs presence alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// The instance exists, and how much it is running.
    Presence,
}

impl Tier {
    const fn byte(self) -> u8 {
        match self {
            Self::Presence => 1,
        }
    }

    const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::Presence),
            _ => None,
        }
    }
}

/// What an instance is running, as counts: its sessions, and its agents by the
/// status the daemon reports for each. No session name, pane, path or command
/// is here, so a record lists nothing a person typed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub working: u32,
    pub blocked: u32,
    pub done: u32,
    pub idle: u32,
    pub unknown: u32,
    pub sessions: u32,
}

impl Counts {
    /// Counts one agent the daemon reported with `status`, so a record is the
    /// daemon's own tally rather than a word this crate invents.
    pub fn agent(&mut self, status: AgentStatus) {
        let count = match status {
            AgentStatus::Working => &mut self.working,
            AgentStatus::Blocked => &mut self.blocked,
            AgentStatus::Done => &mut self.done,
            AgentStatus::Idle => &mut self.idle,
            AgentStatus::Unknown => &mut self.unknown,
        };
        *count = count.saturating_add(1);
    }

    /// Total agents across every status, widened to `u64` so untrusted `u32`
    /// counts from a peer cannot overflow.
    pub fn total_agents(self) -> u64 {
        u64::from(self.working)
            + u64::from(self.blocked)
            + u64::from(self.done)
            + u64::from(self.idle)
            + u64::from(self.unknown)
    }
}

/// What one instance claims about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Presence {
    /// The key this claim is signed with, and the instance a peer names it by.
    pub instance: InstanceKey,
    /// How much of itself the instance offers.
    pub tier: Tier,
    pub counts: Counts,
    /// Unix seconds this claim was issued at.
    pub issued_at: u64,
    /// Unix seconds from which the claim no longer stands.
    pub expires_at: u64,
    /// Greater than the sequence of every claim this instance signed before
    /// it, so a peer that heard a later one refuses this one.
    pub sequence: u64,
}

impl Presence {
    /// The signed body: this claim as the canonical bytes a signature covers.
    fn body(self) -> [u8; BODY_BYTES] {
        let mut body = [0; BODY_BYTES];
        body[VERSION_AT] = VERSION;
        body[INSTANCE_AT..TIER_AT].copy_from_slice(self.instance.as_bytes());
        body[TIER_AT] = self.tier.byte();
        let counts = [
            self.counts.working,
            self.counts.blocked,
            self.counts.done,
            self.counts.idle,
            self.counts.unknown,
            self.counts.sessions,
        ];
        for (index, count) in counts.iter().enumerate() {
            let at = COUNTS_AT + index * 4;
            body[at..at + 4].copy_from_slice(&count.to_be_bytes());
        }
        body[TIMES_AT..TIMES_AT + 8].copy_from_slice(&self.issued_at.to_be_bytes());
        body[TIMES_AT + 8..TIMES_AT + 16].copy_from_slice(&self.expires_at.to_be_bytes());
        body[TIMES_AT + 16..TIMES_AT + 24].copy_from_slice(&self.sequence.to_be_bytes());
        body
    }

    /// The claim a body states, and the reason this build cannot read it. The
    /// lengths are already checked, so every field here is inside `body`.
    fn read(body: &[u8; BODY_BYTES]) -> Result<Self, Error> {
        let version = body[VERSION_AT];
        if version != VERSION {
            return Err(Error::UnsupportedVersion {
                found: version,
                supported: VERSION,
            });
        }
        let tier_byte = body[TIER_AT];
        let Some(tier) = Tier::from_byte(tier_byte) else {
            return Err(Error::UnsupportedTier { found: tier_byte });
        };
        let mut instance = [0; INSTANCE_BYTES];
        instance.copy_from_slice(&body[INSTANCE_AT..TIER_AT]);
        Ok(Self {
            instance: InstanceKey::from_bytes(instance),
            tier,
            counts: Counts {
                working: read_u32(body, COUNTS_AT),
                blocked: read_u32(body, COUNTS_AT + 4),
                done: read_u32(body, COUNTS_AT + 8),
                idle: read_u32(body, COUNTS_AT + 12),
                unknown: read_u32(body, COUNTS_AT + 16),
                sessions: read_u32(body, COUNTS_AT + 20),
            },
            issued_at: read_u64(body, TIMES_AT),
            expires_at: read_u64(body, TIMES_AT + 8),
            sequence: read_u64(body, TIMES_AT + 16),
        })
    }
}

fn read_u32(body: &[u8; BODY_BYTES], at: usize) -> u32 {
    let mut field = [0; 4];
    field.copy_from_slice(&body[at..at + 4]);
    u32::from_be_bytes(field)
}

fn read_u64(body: &[u8; BODY_BYTES], at: usize) -> u64 {
    let mut field = [0; 8];
    field.copy_from_slice(&body[at..at + 8]);
    u64::from_be_bytes(field)
}

/// A presence claim and the signature binding it to its instance's key: what
/// one instance hands a peer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresenceRecord {
    presence: Presence,
    signature: [u8; SIGNATURE_BYTES],
}

impl PresenceRecord {
    /// Signs `presence` with `key`, which must be the key the claim names.
    pub fn sign(presence: Presence, key: &SigningKey) -> Result<Self, Error> {
        if key.instance() != presence.instance {
            return Err(Error::WrongKey {
                named: presence.instance,
                signing: key.instance(),
            });
        }
        Ok(Self {
            presence,
            signature: key.sign(&presence.body())?,
        })
    }

    /// Reads one record's bytes without believing any of it. A record this
    /// build can read is not a record it accepts: [`Self::open`] decides that.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_BYTES {
            return Err(Error::TooLong {
                len: bytes.len(),
                limit: MAX_BYTES,
            });
        }
        if bytes.len() < MAX_BYTES {
            return Err(Error::Truncated {
                len: bytes.len(),
                expected: MAX_BYTES,
            });
        }
        let (body, signature) = bytes.split_at(BODY_BYTES);
        let mut body_bytes = [0; BODY_BYTES];
        body_bytes.copy_from_slice(body);
        let mut signature_bytes = [0; SIGNATURE_BYTES];
        signature_bytes.copy_from_slice(signature);
        Ok(Self {
            presence: Presence::read(&body_bytes)?,
            signature: signature_bytes,
        })
    }

    /// The canonical bytes: the signed body, then the signature.
    pub fn to_bytes(&self) -> [u8; MAX_BYTES] {
        let mut bytes = [0; MAX_BYTES];
        bytes[..BODY_BYTES].copy_from_slice(&self.presence.body());
        bytes[BODY_BYTES..].copy_from_slice(&self.signature);
        bytes
    }

    pub const fn presence(&self) -> &Presence {
        &self.presence
    }

    /// Believes this record, or says which check refused it. The order is the
    /// one the refusals are read in: the signature, the instance, the window
    /// the claim names, future clock skew, the claim's own moment, then the
    /// sequence. Only a record that passes every check is remembered.
    pub fn open(&self, known: &mut KnownInstances, now: u64) -> Result<&Presence, Error> {
        self.verify()?;
        let presence = &self.presence;
        let Some(newest) = known.newest(presence.instance) else {
            return Err(Error::UnknownInstance {
                instance: presence.instance,
            });
        };
        let seconds = presence.expires_at.saturating_sub(presence.issued_at);
        if !self.lifetime_valid() {
            return Err(Error::Lifetime {
                seconds,
                limit: MAX_LIFETIME_SECS,
            });
        }
        if !self.issued_within_skew(now) {
            return Err(Error::FutureIssued {
                issued_at: presence.issued_at,
                now,
                limit: MAX_CLOCK_SKEW_SECS,
            });
        }
        if now >= presence.expires_at {
            return Err(Error::Expired {
                expired_at: presence.expires_at,
                now,
            });
        }
        if presence.sequence <= newest {
            return Err(Error::Replayed {
                sequence: presence.sequence,
                newest,
            });
        }
        known.accept(presence.instance, presence.sequence);
        Ok(presence)
    }

    /// Whether the record's own claimed validity window sits inside
    /// `1..=MAX_LIFETIME_SECS`. Checked without needing a clock so directory
    /// and wire readers refuse impossible lifetimes (including
    /// `expires_at = u64::MAX`) before listing a record.
    pub fn lifetime_valid(&self) -> bool {
        let presence = &self.presence;
        presence.expires_at > presence.issued_at
            && presence.expires_at - presence.issued_at <= MAX_LIFETIME_SECS
    }

    /// Whether `issued_at` is no more than [`MAX_CLOCK_SKEW_SECS`] ahead of
    /// `now`.
    pub fn issued_within_skew(&self, now: u64) -> bool {
        self.presence.issued_at <= now.saturating_add(MAX_CLOCK_SKEW_SECS)
    }

    /// Whether the signature matches the record's own bytes: what a peer checks
    /// without deciding anything about the key. A forged or edited record
    /// refuses here, and [`Self::open`] is what still decides whether the key
    /// is one to believe.
    pub fn signature_matches(&self) -> bool {
        self.verify().is_ok()
    }

    /// The signature over the record's own bytes, checked against the key the
    /// record carries. A valid signature says which key made the record; it
    /// says nothing about whether that key is one this Spaceport accepts.
    fn verify(&self) -> Result<(), Error> {
        UnparsedPublicKey::new(&ED25519, self.presence.instance.as_bytes())
            .verify(&self.presence.body(), &self.signature)
            .map_err(|_| Error::Tampered)
    }
}

/// The instances this Spaceport has accepted, and the newest sequence it has
/// heard from each. A signature says which key made a record; this is what
/// says the key is one to believe, so a stranger's valid record is
/// [`Error::UnknownInstance`] rather than a forgery.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnownInstances {
    newest: BTreeMap<InstanceKey, u64>,
}

impl KnownInstances {
    pub const fn new() -> Self {
        Self {
            newest: BTreeMap::new(),
        }
    }

    /// Accepts records signed by `instance` from now on, with nothing heard
    /// from it yet.
    pub fn remember(&mut self, instance: InstanceKey) {
        self.newest.entry(instance).or_insert(0);
    }

    /// Stops remembering `instance` and its sequence floor.
    pub fn forget(&mut self, instance: InstanceKey) -> bool {
        self.newest.remove(&instance).is_some()
    }

    /// Keeps only instances matching `predicate`, so callers can bound the
    /// remembered set alongside their active peer tables.
    pub fn retain(&mut self, mut predicate: impl FnMut(InstanceKey, u64) -> bool) {
        self.newest
            .retain(|instance, sequence| predicate(*instance, *sequence));
    }

    /// How many instances are currently remembered.
    pub fn len(&self) -> usize {
        self.newest.len()
    }

    /// Whether no instances are remembered.
    pub fn is_empty(&self) -> bool {
        self.newest.is_empty()
    }

    /// The newest sequence heard from `instance`, or `None` when that instance
    /// has not been accepted. Sequences a record may carry start at 1, so 0 is
    /// "accepted, nothing heard".
    pub fn newest(&self, instance: InstanceKey) -> Option<u64> {
        self.newest.get(&instance).copied()
    }

    fn accept(&mut self, instance: InstanceKey, sequence: u64) {
        self.newest.insert(instance, sequence);
    }
}
