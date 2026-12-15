use spaceport_client::briefing_ranges::Refusal;

/// Why a search takes no term, or no stretch of the record, from this caller.
///
/// Each variant is a decision rather than a fault: the caller asks again with a
/// term or a source that can be searched, and no answer about other wording is
/// ever substituted.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    /// The term names no wording at all.
    #[error("the search term names no wording")]
    EmptyTerm,
    /// The term holds more than [`MAX_TERM_CHARS`](super::MAX_TERM_CHARS)
    /// characters.
    #[error("the search term holds {chars} characters")]
    LongTerm {
        /// The characters the term held.
        chars: usize,
    },
    /// The copy cannot be read for the reading now, for the ranges module's own
    /// reason. That reason is a decision and not a `std` error, so it is kept as
    /// the field it is rather than a source.
    #[error("the retained copy cannot be read for this reading: {0:?}")]
    Range(Refusal),
    // keep-sorted end
}
