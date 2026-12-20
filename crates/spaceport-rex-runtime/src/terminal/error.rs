// ABOUTME: Classify why no terminal stream was opened for an attachment.
// ABOUTME: Keep the client's refusal as the source, never as text.

use crate::epoch::Epoch;

/// Why an attachment opened no terminal stream. Matched on variants, never on
/// the words in them.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The device holds another connection generation, or none: the attachment
    /// belongs to a connection the device has left, so nothing was dialled.
    #[error("the device left the generation this attachment was requested under")]
    Stale {
        /// The generation the attachment was requested under.
        expected: Epoch,
        /// The generation the device held when the attachment asked, if any.
        current: Option<Epoch>,
    },
    /// The client refused the attachment: the wrong role or block, a block
    /// that left its window, a cancelled ticket or a failed dial.
    #[error(transparent)]
    Client(#[from] spaceport_rex_client::Error),
}
