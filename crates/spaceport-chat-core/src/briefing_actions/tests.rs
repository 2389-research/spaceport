//! The offers a detail shows, read one gate at a time: the turn a provider
//! reports, what its own capability report says, and the conversation the
//! person reviewed.

use super::*;
use spaceport_chat_protocol::{SessionInfo, Status, Transcript, Turn};

mod capabilities;
mod target;
mod turn;

/// A turn that started at `started_ms`, which is the whole of its identity.
fn running(started_ms: u64) -> Option<Turn> {
    Some(Turn { started_ms })
}

/// A transcript naming `session`, with `turn` running.
fn transcript(session: Option<&str>, turn: Option<Turn>) -> Transcript {
    Transcript {
        session: session.map(|id| SessionInfo {
            cwd: None,
            id: id.to_owned(),
            title: None,
        }),
        turn,
        ..Transcript::default()
    }
}

/// A provider that reports every action.
fn every_action() -> Capabilities {
    Capabilities {
        message: true,
        queue: true,
        steer: true,
        stop: true,
    }
}

fn current<'a>(transcript: &'a Transcript, epoch: Uuid, capabilities: Capabilities) -> Current<'a> {
    Current {
        capabilities,
        epoch,
        generation: ConnectionGeneration::new(1),
        transcript,
    }
}

/// The review of a detail that showed `transcript` read in `epoch`.
fn reviewed(epoch: Uuid, transcript: &Transcript) -> Reviewed {
    Reviewed {
        epoch,
        generation: ConnectionGeneration::new(1),
        session: transcript
            .session
            .as_ref()
            .map(|session| session.id.clone()),
        turn: transcript.turn,
    }
}

/// The offers for one transcript, reviewed as it stood when it was read.
fn offers(transcript: &Transcript, capabilities: Capabilities) -> Actions {
    let epoch = Uuid::from_u128(1);
    Actions::of(
        &reviewed(epoch, transcript),
        current(transcript, epoch, capabilities),
    )
}
