//! The one status a chat shows: what needs the user first, then what runs.
//!
//! A program can report a turn running while it waits on a decision, so no
//! view derives a status of its own from [`Status`]: the precedence below is
//! computed once, here, and every surface draws it. Whether what it shows is
//! live is a separate axis — a lost connection keeps the last execution state
//! it was told, and says elsewhere that it is not live.

use spaceport_chat_protocol::{QueueHold, Status, Transcript};

/// What a chat shows first, by precedence: an answer the agent waits on, then
/// this client's stop, then a running turn, then whatever else the program
/// reported.
///
/// A permission request and a structured question are both an answer the
/// agent waits on, so the header says so before anything else. A program that
/// stopped a turn holds what queued behind it while the turn settles, which
/// reads as stopping.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Primary {
    /// The agent waits on the user: a permission request or a structured
    /// question its transcript carries, or the daemon reporting an observed
    /// agent blocked in its own terminal.
    NeedsAnswer,
    /// This client asked the program to end the turn, which it has not said it
    /// heard yet, or the program has ended it and holds what queued behind it
    /// while the turn settles.
    Stopping,
    /// A turn runs.
    Working,
    /// Nothing runs. The program's own status says how it settled.
    Settled(Status),
}

impl Primary {
    /// The one status the chat shows, from the daemon's transcript and the two
    /// things this client knows beside it.
    ///
    /// `blocked` is the daemon's own report that an observed agent waits in
    /// the original terminal its mirrored transcript cannot carry; screen text
    /// is never read for it. `stopping` is this client's request to end the
    /// turn, which the program has not acknowledged.
    pub fn of(transcript: &Transcript, blocked: bool, stopping: bool) -> Self {
        if blocked || !transcript.permissions.is_empty() || !transcript.questions.is_empty() {
            return Self::NeedsAnswer;
        }
        // A stop asked of a turn already over has nothing left to say, and the
        // program's status is the authority again.
        if stopping && transcript.status == Status::Working {
            return Self::Stopping;
        }
        // A program that stopped the turn holds the queue it left behind, and
        // the turn it is ending reads as stopping until it settles.
        if transcript.hold == Some(QueueHold::Stopped) && transcript.status == Status::Working {
            return Self::Stopping;
        }
        match &transcript.status {
            Status::Working => Self::Working,
            settled => Self::Settled(settled.clone()),
        }
    }

    /// Whether a turn runs with nothing needing the user before it: the one
    /// case a working or thinking presentation shows.
    pub fn is_working(&self) -> bool {
        matches!(self, Self::Working)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests;
