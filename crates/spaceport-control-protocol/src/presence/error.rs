//! Why a presence record was not believed, and why a key was not read. Each
//! refusal is its own variant; callers match the variant and never the text.
use super::InstanceKey;
use aws_lc_rs::error::{KeyRejected, Unspecified};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The bytes are longer than one record is. Nothing is read from them: a
    /// build that guessed at a longer shape would be reading a version whose
    /// fields it cannot check.
    #[error("A presence record is at most {limit} bytes, and this is {len}")]
    TooLong { len: usize, limit: usize },
    /// The bytes stop before the record does.
    #[error("A presence record is exactly {expected} bytes, and this is {len}")]
    Truncated { len: usize, expected: usize },
    /// A version this build does not know: every field after it may mean
    /// something else, so none of them is read.
    #[error(
        "A presence record of version {found} cannot be read; this build reads version {supported}"
    )]
    UnsupportedVersion { found: u8, supported: u8 },
    /// A tier this build does not offer. A record asking for a wider one is
    /// not read as the narrower tier it contains.
    #[error("A presence record names tier {found}, and this build offers presence alone")]
    UnsupportedTier { found: u8 },
    /// The signature does not match the record's own bytes: a forged or an
    /// edited record refuses here, whether or not its key is known.
    #[error("A presence record's signature does not match its own bytes")]
    Tampered,
    /// The key that signed the record is not the instance the record names,
    /// so no peer could ever open it.
    #[error("A presence record names instance {named} and was signed by {signing}")]
    WrongKey {
        named: InstanceKey,
        signing: InstanceKey,
    },
    /// Signed by a key this Spaceport has not accepted. Not a forgery: a
    /// stranger's claim, which says nothing here and is remembered nowhere.
    #[error(
        "The presence record from {instance} is signed by a key this Spaceport has not accepted"
    )]
    UnknownInstance { instance: InstanceKey },
    /// The claim's own validity is empty or reaches past the seconds one
    /// record may stand for.
    #[error("A presence record claiming {seconds} seconds is outside 1..={limit}")]
    Lifetime { seconds: u64, limit: u64 },
    /// The claim's `issued_at` is further ahead of the reader's clock than
    /// allowed, so a peer cannot post-date a record to stretch its window.
    #[error("A presence record issued at {issued_at} is more than {limit} seconds ahead of {now}")]
    FutureIssued {
        issued_at: u64,
        now: u64,
        limit: u64,
    },
    /// The record's window was real and has passed. Silence at expiry is
    /// revocation, so an expired record is refused rather than held as stale.
    #[error("A presence record expired at {expired_at}, and now is {now}")]
    Expired { expired_at: u64, now: u64 },
    /// A sequence no newer than one already heard from this instance: the same
    /// record arriving twice, or an older one replayed.
    #[error("A presence record's sequence {sequence} is not newer than {newest}")]
    Replayed { sequence: u64, newest: u64 },
    /// The system's own cryptography refused: it made no key, or signed with
    /// none. This is a fault here, never a peer's, so it is not a refusal of
    /// the peer.
    #[error("Ed25519 key generation or signing failed: {source}")]
    Crypto {
        #[source]
        source: Unspecified,
    },
    /// These bytes are not an Ed25519 private key.
    #[error("Those bytes are not an Ed25519 private key: {source}")]
    PrivateKey {
        #[source]
        source: KeyRejected,
    },
}
