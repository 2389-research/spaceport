// ABOUTME: Write the receipt one Rex mutation leaves, for the device and the CLI.
// ABOUTME: Tell a local refusal, a lost dispatch, a refusal, a confirmed effect, partial work and an unknown answer apart.

use super::{Applied, Error, Intent, Key, Receipt};
use spaceport_control_protocol::protocol::rex::{
    Effect, Operation, Outcome, RECEIPT_SCHEMA, Receipt as Record,
};

/// The receipt of a request that answered. The device keeps it after its
/// flash, so the control socket reports the outcome a person read, the
/// operation it answers and the step that follows it.
pub(super) fn of(intent: &Intent, result: &Result<Applied, Receipt>) -> Record {
    let operation = Some(intent.operation());
    let subject = intent.subject().map(str::to_owned);
    match result {
        Ok(Applied::Created(key)) => record(
            Outcome::Created,
            Some(key),
            None,
            "Open it in the sidebar, or select it with `spaceport rex focus`.".into(),
            operation,
        ),
        Ok(Applied::Ended(subject)) => record(
            Outcome::Applied,
            None,
            Some(subject.as_ref().to_owned()),
            "The workspace ended on Rex; `spaceport rex list` no longer lists it.".into(),
            operation,
        ),
        Ok(Applied::Moved(to)) => record(
            Outcome::Applied,
            None,
            subject,
            format!("The tab is in {to} on Rex; `spaceport rex list` names it there."),
            operation,
        ),
        Err(Receipt::Undispatched) => record(
            Outcome::Undispatched,
            None,
            subject,
            match intent.effect() {
                Effect::CreateWorkspace => {
                    "Nothing was created. Reconnect the device in Devices, then ask again."
                }
                Effect::EndWorkspace => {
                    "Nothing was ended. Reconnect the device in Devices, then ask again."
                }
                Effect::TransferWindow => {
                    "Nothing moved. Reconnect the device in Devices, then ask again."
                }
            }
            .into(),
            operation,
        ),
        Err(Receipt::Rejected) => record(
            Outcome::Rejected,
            None,
            subject,
            "Rex answered and refused it. Fix what it refused, then ask again.".into(),
            operation,
        ),
        Err(Receipt::NeedsReview) => record(
            Outcome::NeedsReview,
            None,
            subject,
            "Read `spaceport rex list` before asking again; the request may still be running."
                .into(),
            operation,
        ),
        Err(Receipt::DestinationGone) => record(
            Outcome::NeedsReview,
            None,
            subject,
            "The destination workspace left the list; read `spaceport rex list` before asking again."
                .into(),
            operation,
        ),
        // One workspace appeared, so it is named: a person opens that one
        // before asking Rex for another.
        Err(Receipt::Unconfirmed(session)) => Record {
            schema: RECEIPT_SCHEMA,
            outcome: Outcome::Partial,
            session_id: Some(session.as_ref().into()),
            block_id: None,
            subject: None,
            next: "Open that workspace in `spaceport rex list` before asking again.".into(),
            operation,
        },
    }
}

/// The receipt of a mutation this device refused to ask for. Nothing left the
/// device, so the record says why and what to do instead. No operation was
/// dispatched, so the record names none.
pub(super) fn refused(error: Error) -> Record {
    let next = match error {
        Error::Busy => "Close the open dialog, then ask again.",
        // A request that is already out keeps its own receipt, so this reading
        // is what a caller of `refused` would otherwise have to guess.
        Error::Pending => "A request is already out; its own receipt settles when Rex answers.",
        Error::Gone => {
            "The workspace is no longer listed; `spaceport rex list` shows what remains."
        }
        Error::NoDestination => {
            "The destination workspace is no longer listed; `spaceport rex list` shows what remains."
        }
        Error::TabGone => "The tab is no longer there; `spaceport rex list` shows where it is now.",
        Error::Unverified => "Connect a Rex device in Devices, then ask again.",
    };
    record(Outcome::Refused, None, None, next.into(), None)
}

/// The receipt of a request the device has sent and not settled yet. The
/// reservation says it is out; nothing here claims what it changed, but the
/// operation recorded before dispatch is named.
pub(super) fn in_flight(intent: &Intent) -> Record {
    let next = match intent.effect() {
        Effect::CreateWorkspace => {
            "Wait for Rex to answer; `spaceport rex list` names the workspace once it makes one."
        }
        Effect::EndWorkspace => {
            "Wait for Rex to answer; `spaceport rex list` stops naming the workspace once it ends."
        }
        Effect::TransferWindow => {
            "Wait for Rex to answer; `spaceport rex list` names the tab in its new workspace once it moves."
        }
    };
    record(
        Outcome::InFlight,
        None,
        intent.subject().map(str::to_owned),
        next.into(),
        Some(intent.operation()),
    )
}

/// The receipt of an app run that has asked for no mutation yet.
pub(super) fn none() -> Record {
    record(
        Outcome::None,
        None,
        None,
        "Ask for a New Workspace, end a workspace or move a tab in the Rex window; this receipt says what became of it."
            .into(),
        None,
    )
}

fn record(
    outcome: Outcome,
    key: Option<&Key>,
    subject: Option<String>,
    next: String,
    operation: Option<Operation>,
) -> Record {
    let (session_id, block_id) = match key {
        Some((session, block)) => (Some(session.as_ref().into()), Some(block.as_ref().into())),
        None => (None, None),
    };
    Record {
        schema: RECEIPT_SCHEMA,
        outcome,
        session_id,
        block_id,
        subject,
        next,
        operation,
    }
}
