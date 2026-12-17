// ABOUTME: Write the receipt a New Workspace leaves, for the window and the CLI.
// ABOUTME: Tell a local refusal, a lost dispatch, a refusal, a creation, partial work and an unknown answer apart.

use super::{Error, Key, Receipt};
use spaceport_control_protocol::protocol::rex::{Outcome, RECEIPT_SCHEMA, Receipt as Record};

/// The receipt of a request that answered. The window keeps it after its
/// flash, so the control socket reports the outcome a person read and the step
/// that follows it.
pub(super) fn of(result: &Result<Key, Receipt>) -> Record {
    match result {
        Ok(key) => record(
            Outcome::Created,
            Some(key),
            "Open it in the sidebar, or select it with `spaceport rex focus`.".into(),
        ),
        Err(Receipt::Undispatched) => record(
            Outcome::Undispatched,
            None,
            "Nothing was created. Reconnect the device in Devices, then ask again.".into(),
        ),
        Err(Receipt::Rejected) => record(
            Outcome::Rejected,
            None,
            "Rex answered and refused it. Fix what it refused, then ask again.".into(),
        ),
        Err(Receipt::NeedsReview) => record(
            Outcome::NeedsReview,
            None,
            "Read `spaceport rex list` before asking again; the request may still be running."
                .into(),
        ),
        // One workspace appeared, so it is named: a person opens that one
        // before asking Rex for another.
        Err(Receipt::Unconfirmed(session)) => Record {
            schema: RECEIPT_SCHEMA,
            outcome: Outcome::Partial,
            session_id: Some(session.as_ref().into()),
            block_id: None,
            next: "Open that workspace in `spaceport rex list` before asking again.".into(),
        },
    }
}

/// The receipt of a New Workspace this window refused to ask for. Nothing left
/// the window, so the record says why and what to do instead.
pub(super) fn refused(error: Error) -> Record {
    let next = match error {
        Error::Busy => "Close the open dialog, then ask again.",
        // A request that is already out keeps its own receipt, so this reading
        // is what a caller of `refused` would otherwise have to guess.
        Error::Pending => "A request is already out; its own receipt settles when Rex answers.",
        Error::Unverified => "Connect a Rex device in Devices, then ask again.",
    };
    record(Outcome::Refused, None, next.into())
}

/// The receipt of a request the window has sent and not settled yet. The
/// reservation says it is out; nothing here claims what it made.
pub(super) fn in_flight() -> Record {
    record(
        Outcome::InFlight,
        None,
        "Wait for Rex to answer; `spaceport rex list` names the workspace once it makes one."
            .into(),
    )
}

/// The receipt of an app run that has asked for no workspace yet.
pub(super) fn none() -> Record {
    record(
        Outcome::None,
        None,
        "Ask for a New Workspace in the Rex window; this receipt says what became of it.".into(),
    )
}

fn record(outcome: Outcome, key: Option<&Key>, next: String) -> Record {
    let Some((session, block)) = key else {
        return Record {
            schema: RECEIPT_SCHEMA,
            outcome,
            session_id: None,
            block_id: None,
            next,
        };
    };
    Record {
        schema: RECEIPT_SCHEMA,
        outcome,
        session_id: Some(session.as_ref().into()),
        block_id: Some(block.as_ref().into()),
        next,
    }
}
