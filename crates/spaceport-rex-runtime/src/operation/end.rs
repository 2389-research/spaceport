// ABOUTME: End one Rex workspace once, and keep the connection that can still undo it.
// ABOUTME: Follow that connection until a person decides, the time runs out, or the device is lost.
use super::{Applied, Intent, Pin, Receipt, Window, read_roster, reconcile};
use spaceport_rex_client::{
    Error as ClientError,
    control::{Error as ControlError, Held, end_undoable},
    device::connect_pending,
    ssh::Guard,
};
use std::{
    cell::OnceCell,
    sync::{
        Arc, Weak,
        mpsc::{Receiver, TryRecvError},
    },
};

/// A workspace Rex confirmed ended, and what still allows undoing that.
pub struct End {
    /// Absent when this build cannot hold an ended workspace, and when the
    /// reply that would have allowed an undo was lost.
    pub holding: Option<Holding>,
    pub subject: Arc<str>,
}

/// The one connection that can undo an end. Rex keeps the programs running
/// only while this lives, so dropping it ends them for good. It belongs to no
/// device's ledger: losing the observer or asking for something else on that
/// device leaves it alone.
pub struct Holding {
    /// Owns the transport, which for SSH is a process. Dropped after `held`.
    guard: Guard,
    held: Held,
    intent: Intent,
    window: Window,
}

/// What a person decided about an ended workspace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// End its programs now.
    End,
    Undo,
}

/// How an offer to undo an end finished. The connection is closed by then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undone {
    /// Rex brought the workspace back, or lists it again after a lost reply.
    Back,
    /// A person ended it early, or let go of the offer.
    Ended,
    /// Nobody asked in time.
    Expired,
    /// The undo's reply was lost, and Rex does not list the workspace.
    Gone,
    /// Rex had already let go of it when the undo arrived.
    Late,
    /// The connection was lost, and the undo with it.
    Lost,
    /// Rex refused the undo.
    Refused,
    /// The undo's reply was lost, and Rex's list could not be read.
    Unknown,
}

/// End the workspace `intent` targets exactly once, under `reservation`,
/// asking Rex to hold it where that build can. A lost reply is read back from
/// a fresh roster instead, never sent again.
pub fn end(intent: &Intent, reservation: &Weak<()>) -> Result<End, Receipt> {
    let subject = intent.subject.clone().ok_or(Receipt::Undispatched)?;
    let connection =
        connect_pending(&intent.target, reservation.clone()).map_err(|_| Receipt::Undispatched)?;
    if Pin::decode(&connection.pin).map_err(|_| Receipt::Undispatched)? != *intent.pin {
        return Err(Receipt::Undispatched);
    }
    // The client asks this just before it sends, so the time offered never
    // starts after the time Rex counts.
    let window = OnceCell::new();
    let ended = end_undoable(connection.observer, &connection.pin, &subject, || {
        window.get_or_init(|| Window::open(Held::OFFER));
        reservation.strong_count() == 0
    });
    match ended {
        Ok(held) => {
            // Until this, the guard cuts the connection at its setup deadline
            // and when the request is released, both before the offer ends.
            let held = held.filter(|_| connection.guard.activate().is_ok());
            let holding = held.zip(window.into_inner()).map(|(held, window)| Holding {
                guard: connection.guard,
                held,
                intent: intent.clone(),
                window,
            });
            Ok(End { holding, subject })
        }
        // `end_undoable` maps every reply except these two, a gone target
        // included, to `EndUnknown`. `Moving` stays here only as the
        // conservative rejection if that mapping changes.
        Err(ClientError::Control(
            ControlError::Denied | ControlError::Refused(_) | ControlError::Moving,
        )) => Err(Receipt::Rejected),
        Err(ClientError::Control(ControlError::EndUnknown(_))) => {
            drop((connection.guard, connection.screens));
            match reconcile(intent, reservation)? {
                Applied::Ended(subject) => Ok(End {
                    holding: None,
                    subject,
                }),
                Applied::Created(_) | Applied::Moved(_) => Err(Receipt::NeedsReview),
            }
        }
        Err(_) => Err(Receipt::Undispatched),
    }
}

/// Why following a held workspace stopped.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    Finish(Undone),
    Undo,
}

/// Tend the connection until something decides. An order is read before the
/// time, so an undo that was asked for is always sent. Dropping the sender is
/// an order to end.
fn follow(
    orders: &Receiver<Order>,
    mut tend: impl FnMut() -> bool,
    expired: impl Fn() -> bool,
) -> Next {
    loop {
        match orders.try_recv() {
            Ok(Order::Undo) => return Next::Undo,
            Ok(Order::End) | Err(TryRecvError::Disconnected) => {
                return Next::Finish(Undone::Ended);
            }
            Err(TryRecvError::Empty) => {}
        }
        if expired() {
            return Next::Finish(Undone::Expired);
        }
        if !tend() {
            return Next::Finish(Undone::Lost);
        }
    }
}

impl Holding {
    /// The time an undo may be offered, for a countdown.
    pub fn window(&self) -> Window {
        self.window
    }

    /// Hold the workspace until `orders` decides, the time runs out or the
    /// connection is lost. This blocks for up to that long, so give it a
    /// thread of its own. An undo is sent once and never again.
    pub fn follow(self, orders: &Receiver<Order>) -> Undone {
        let Self {
            guard,
            mut held,
            intent,
            window,
        } = self;
        let next = follow(orders, || held.tend().is_ok(), || window.left().is_zero());
        let undone = match next {
            Next::Finish(undone) => return undone,
            Next::Undo => held.undo(),
        };
        drop(guard);
        match undone {
            Ok(()) => Undone::Back,
            Err(ClientError::Control(ControlError::UndoExpired)) => Undone::Late,
            Err(ClientError::Control(ControlError::UndoUnknown(_))) => read_back(&intent),
            Err(_) => Undone::Refused,
        }
    }
}

/// Settle an undo whose reply was lost, from one fresh roster.
fn read_back(intent: &Intent) -> Undone {
    let owner = Arc::new(());
    let mut listed = false;
    let read = read_roster(intent, &Arc::downgrade(&owner), |roster| {
        listed = roster
            .sessions
            .iter()
            .any(|session| Some(session.session_id.as_str()) == intent.subject());
    });
    match read {
        Some(()) if listed => Undone::Back,
        Some(()) => Undone::Gone,
        None => Undone::Unknown,
    }
}

#[cfg(test)]
mod tests;
