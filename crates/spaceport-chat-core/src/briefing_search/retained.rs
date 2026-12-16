//! The bounded copy a desktop retains of one conversation's wording, and the
//! record a search's range is answered over for it.

use super::Owner;
use spaceport_chat_protocol::{EntryId, Transcript};
use spaceport_client::briefing_ranges::{Kept, Origin, Range, Refusal, Retained, Window, window};
use std::sync::Arc;

/// How many passages one retained conversation keeps.
pub const MAX_PASSAGES: usize = 2_048;

/// The most bytes of wording one retained conversation keeps.
pub const MAX_RETAINED_BYTES: usize = 2 * 1024 * 1024;

/// One passage of a conversation this client retained: the entry it came from,
/// its wording, and the fact of the reading that kept it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Passage {
    pub(super) answered: bool,
    pub(super) entry: EntryId,
    pub(super) observed_at_ms: u64,
    pub(super) text: String,
}

/// The bounded copy one desktop keeps of one conversation's wording, with the
/// observed fact per passage that a [`Range`] is answered over.
///
/// A copy belongs to one conversation, read in one connection generation, and
/// never joins a daemon boot's wording to another boot's. The caller keys it by
/// the session key it revalidates, so a display name, a title or a focused pane
/// can never decide which copy a search reads.
#[derive(Debug)]
pub struct RetainedConversation<H, T, C> {
    boot: Option<String>,
    owner: Owner<H, T, C>,
    passages: Arc<[Passage]>,
    record: Retained,
}

impl<H, T, C> RetainedConversation<H, T, C> {
    /// The retained copy of `transcript` for the conversation `owner` names,
    /// read at `observed_at_ms` under the daemon boot `boot`.
    ///
    /// One passage is kept per entry whose kind carries wording
    /// ([`EntryKind::text`](spaceport_chat_protocol::EntryKind::text)),
    /// oldest first, with one observed fact beside it: `answered` is whether
    /// that reading had a fresh answer from the program. One copy is made from
    /// one reading, so every passage it keeps states that same observed time. The
    /// copy is bounded twice — [`MAX_PASSAGES`] passages and
    /// [`MAX_RETAINED_BYTES`] of wording — and it is counted newest first, so the
    /// newest wording, which a person is most likely to search for, is what
    /// stays. A passage that does not fit ends the copy rather than being skipped
    /// over: it and every older passage is left out, so the wording kept is one
    /// contiguous stretch of the conversation and no gap is ever bridged.
    ///
    /// `origin` states what this client read of the conversation before this
    /// copy. A copy that dropped passages of its own, or that began after the
    /// program itself dropped older entries ([`Transcript::truncated`]), states
    /// [`Origin::Evicted`] instead of the origin given, so a search over it never
    /// claims to cover wording nobody retained.
    ///
    /// The copy carries no session identity of its own: the conversation it
    /// belongs to is the one `owner` names, which every ask re-proves against the
    /// reading now, so no session id joins two copies the caller did not prove to
    /// be one conversation.
    ///
    /// `None` when nothing can be retained: an empty `boot` names no daemon, and
    /// is never guessed at.
    pub fn read(
        owner: Owner<H, T, C>,
        boot: Option<&str>,
        origin: Origin,
        transcript: &Transcript,
        observed_at_ms: u64,
        answered: bool,
    ) -> Option<Self> {
        // The copy is bounded before any wording is copied: the newest passage
        // is counted first, so the clone below reaches only wording that stays.
        let mut bytes = 0_usize;
        let mut evicted = false;
        let mut first_kept = transcript.entries.len();
        let mut kept = 0_usize;
        for (index, entry) in transcript.entries.iter().enumerate().rev() {
            let Some(text) = entry.kind.text().filter(|text| !text.is_empty()) else {
                continue;
            };
            if kept == MAX_PASSAGES || bytes.saturating_add(text.len()) > MAX_RETAINED_BYTES {
                // This passage does not fit, so it and every older passage is
                // left out: the copy keeps one contiguous suffix of the wording
                // and never bridges the gap a dropped passage would leave.
                evicted = true;
                break;
            }
            bytes += text.len();
            kept += 1;
            first_kept = index;
        }
        let passages: Arc<[Passage]> = transcript
            .entries
            .get(first_kept..)
            .unwrap_or_default()
            .iter()
            .filter_map(|entry| {
                let text = entry.kind.text().filter(|text| !text.is_empty())?;
                Some(Passage {
                    answered,
                    entry: entry.id,
                    observed_at_ms,
                    text: text.to_owned(),
                })
            })
            .collect::<Vec<Passage>>()
            .into();
        let origin = if evicted || transcript.truncated {
            Origin::Evicted
        } else {
            origin
        };
        let facts = passages
            .iter()
            .map(|passage| Kept::new(passage.observed_at_ms, passage.answered))
            .collect();
        let record = Retained::new(boot, origin, facts)?;
        Some(Self {
            boot: boot.map(str::to_owned),
            owner,
            passages,
            record,
        })
    }

    /// The daemon boot the retained wording was read under, or `None` when the
    /// conversation has no daemon boot of its own.
    pub fn boot(&self) -> Option<&str> {
        self.boot.as_deref()
    }

    /// The conversation and connection this copy was retained for.
    pub fn owner(&self) -> &Owner<H, T, C> {
        &self.owner
    }

    /// The passages of wording the copy keeps, shared with the worker that reads
    /// them so a search never copies the wording it was asked about.
    pub(super) fn passages(&self) -> Arc<[Passage]> {
        Arc::clone(&self.passages)
    }

    /// How many passages of wording the copy keeps.
    pub fn len(&self) -> usize {
        self.passages.len()
    }

    /// Whether the copy keeps no wording at all: a conversation whose entries
    /// carry none, such as one that only shows a picture.
    pub fn is_empty(&self) -> bool {
        self.passages.is_empty()
    }

    /// The wording this copy still keeps for `entry`, or `None` when it keeps
    /// none: the entry carried no wording, or the copy dropped it.
    ///
    /// The passages are kept in the order the program assigned its entries, so
    /// one is found by its own place rather than by reading the copy whole.
    pub(super) fn wording(&self, entry: EntryId) -> Option<&str> {
        let at = self
            .passages
            .binary_search_by_key(&entry, |passage| passage.entry)
            .ok()?;
        self.passages.get(at).map(|passage| passage.text.as_str())
    }
}

impl<H, T, C> RetainedConversation<H, T, C>
where
    H: PartialEq,
    T: PartialEq,
    C: PartialEq,
{
    /// The stretch of this copy `range` may be read over by a reading in `live`,
    /// or the ranges module's reason it may not be read at all.
    ///
    /// The indices name this copy's own passages, so a caller slices the record
    /// it already holds instead of a copy of it.
    pub(super) fn window(&self, live: &Owner<H, T, C>, range: Range) -> Result<Window, Refusal> {
        window(
            &self.owner.key,
            self.owner.read_in,
            &live.key,
            live.read_in,
            Some(&self.record),
            range,
        )
    }
}
