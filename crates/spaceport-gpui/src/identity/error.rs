// ABOUTME: Why a saved identity map could not be restored.
// ABOUTME: Scheme, slot, taken slot and duplicate owner: a record the allocator cannot honour as written.

//! Restoring saved records is the one fallible step in the identity model: a
//! map written by another scheme, naming a slot past the last bookkeeping
//! slot, holding one slot twice or listing one owner twice is a map the
//! allocator refuses rather than reshuffles. A live owner's accepted slot is
//! never rewritten to make a broken map fit (PRD H-06).

/// A saved identity record the allocator cannot restore.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Error {
    /// One owner appears twice in the saved records: mirror views of one
    /// terminal share one allocation, so one owner holds one record.
    #[error("owner {scope} {id} appears in two saved records")]
    Duplicate { id: String, scope: String },
    /// A record was saved by another scheme version.
    #[error("identity record is scheme {found}, not scheme {wanted}")]
    Scheme { found: u32, wanted: u32 },
    /// A record names a slot past the last bookkeeping slot.
    #[error("slot {slot} is not one of the {slots} bookkeeping slots")]
    Slot { slot: u16, slots: u16 },
    /// Two records name the same slot.
    #[error("slot {slot} is held by more than one saved owner")]
    Taken { slot: u16 },
}
