//! The one exchange a poll makes over a QUIC/TLS stream: one fixed request
//! from the poller, then the answering endpoint's records as canonical
//! fixed-width bytes.
//!
//! Both sides are bounded. A request is exactly [`REQUEST`], an answer is at
//! most [`MAX_RECORDS`] records, and a stream longer than that fails the read
//! instead of growing the answer.

use spaceport_control_protocol::presence::{MAX_BYTES, MAX_RECORDS, PresenceRecord};

/// The ALPN this endpoint accepts and dials: this protocol, version 1.
pub(crate) const ALPN: &[u8] = b"spaceport/constellation/presence/1";

/// What a peer writes, then finishes its side of the stream with, to ask for
/// the records an endpoint holds. A stream carrying anything else is refused.
pub(crate) const REQUEST: &[u8] = b"records";

/// The most bytes one answer can carry: one record per [`MAX_RECORDS`].
pub(crate) const MAX_RESPONSE_BYTES: usize = MAX_BYTES * MAX_RECORDS;

/// What one peer's answer held: whole records whose signature matches the
/// bytes it covers, and how many chunks were not one. Expiry and the
/// newest-sequence rule run on the caller's `now` after this.
pub(crate) struct Answer {
    pub(crate) records: Vec<PresenceRecord>,
    pub(crate) unreadable: usize,
}

/// Whether a request stream carried the one request this protocol answers.
pub(crate) fn accepts_request(request: &[u8]) -> bool {
    request == REQUEST
}

/// Reads one answer's bytes: each whole [`MAX_BYTES`] chunk that is a record
/// whose signature matches and whose claimed validity sits inside
/// `1..=MAX_LIFETIME_SECS`, one unreadable count per chunk that is not, and
/// one more for trailing bytes that are not a whole chunk.
pub(crate) fn read_answer(bytes: &[u8]) -> Answer {
    let mut records = Vec::new();
    let mut unreadable = 0;
    let (chunks, remainder) = bytes.as_chunks::<MAX_BYTES>();
    for chunk in chunks {
        match PresenceRecord::from_bytes(chunk) {
            Ok(record) if record.signature_matches() && record.lifetime_valid() => {
                records.push(record);
            }
            _ => unreadable += 1,
        }
    }
    if !remainder.is_empty() {
        unreadable += 1;
    }
    Answer {
        records,
        unreadable,
    }
}

#[cfg(test)]
mod tests;
