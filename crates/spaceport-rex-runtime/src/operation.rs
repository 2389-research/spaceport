// ABOUTME: Keep one device's operation ledger: the request it follows and the receipt it reported.
// ABOUTME: Read a lost reply back from the fleet, and never replay a write whose outcome is unknown.
//!
//! One device asks Rex for one workspace at a time. [`Intent`] is what the
//! request asks for and the fleet it will be judged against, recorded from the
//! last verified observation before anything is sent. [`Ledger`] is what the
//! device holds: the one pending [`Ticket`] and the last [`Record`] it
//! reported.
//!
//! The pending operation dies with its epoch (contract §5: no operation record
//! survives one), while the last reported receipt stands: it reports what a
//! person read, and the CLI quotes it. A write whose outcome is unknown is
//! never replayed: [`reconcile`] reads the same verified device's own roster
//! and looks for the effect its intent recorded.

use crate::{
    epoch::Epoch,
    session::{Health, Session},
};
use spaceport_control_protocol::protocol::rex::{Effect, Operation, Receipt as Record};
use spaceport_rex_client::{Roster, control::Pin};
use std::{
    collections::BTreeSet,
    fmt,
    sync::{
        Arc, Weak,
        atomic::{AtomicU64, Ordering},
    },
};

mod error;
pub use error::Error;
mod receipt;

/// One workspace and its one terminal, as Rex names them.
pub use crate::terminal::SessionKey as Key;

/// What one Rex mutation asks of Rex, recorded before the request leaves: a
/// new workspace holding one default shell, an existing workspace ended, or a
/// tab moved into another workspace on the same device.
/// Creation is the only request whose loss could bring a second workspace
/// into being; taking ownership of an attached terminal, typing into it or
/// fitting it changes no running work.
///
/// It is also what a lost reply is settled against. The reservation the
/// request runs under is the only key the window has: Rex publishes no
/// idempotency token, so no key is stored or reused and no request is ever
/// replayed. A reply that never arrived is read back from the fleet instead.
///
/// The intent holds the exact verified target, the operation identity and the
/// intended effect, recorded before dispatch. A receipt quotes the identity
/// and effect, and the target only as an opaque fingerprint: the address,
/// account and label never reach a receipt reader.
#[derive(Clone)]
pub struct Intent {
    /// This run's own word for the request, minted when it is recorded.
    id: OperationId,
    /// The device address the connection was verified against.
    target: String,
    /// The saved identity that connection was verified against, so a read
    /// after a lost reply proves the same server answered it.
    pin: Arc<Pin>,
    /// What the request asked Rex to change.
    effect: Effect,
    /// The workspace an end or a move targets. Absent for a creation, which
    /// has no subject before Rex answers.
    subject: Option<Arc<str>>,
    /// What a move takes, and where. Absent for every other effect.
    transfer: Option<Transfer>,
    /// The sessions the fleet held before dispatch. A creation is only ever a
    /// session that is not in this set: a label, a count, or a plausible name
    /// proves nothing.
    baseline: BTreeSet<Arc<str>>,
}

/// One tab and the workspace asked to take it, as the request was recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    /// The tab's own Rex window ID inside the subject workspace.
    pub window: Arc<str>,
    /// The workspace asked to take the tab, on the same device.
    pub to: Arc<str>,
}

/// The identity of one request this app run recorded, minted before the
/// request is sent. Numbers are never reused while the run lasts, so a receipt
/// names the one request it answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OperationId(u64);

/// The next operation this process will mint. Relaxed ordering is enough: an
/// identity is only compared with the one it was recorded on, never read as a
/// clock.
static NEXT_OPERATION: AtomicU64 = AtomicU64::new(1);

impl OperationId {
    fn next() -> Self {
        Self(NEXT_OPERATION.fetch_add(1, Ordering::Relaxed))
    }
}

impl fmt::Display for OperationId {
    /// The identity as a control-socket reader receives it: opaque and
    /// run-local, never an address, a path or a label.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "op{}", self.0)
    }
}

/// What one authoritative roster, read after a lost reply, says about the
/// request.
pub enum Settled {
    /// Exactly one session appeared that the fleet did not hold before, and it
    /// holds one terminal to open.
    Created(Key),
    /// Exactly one session appeared, and what it holds does not prove it is
    /// this creation. The work is real and named, so a person reviews that
    /// workspace instead of asking Rex for a second one.
    Unconfirmed(Arc<str>),
    /// The workspace an end targeted is gone from the roster, so the end is
    /// confirmed.
    Ended(Arc<str>),
    /// The destination workspace holds the tab the move named, so the move is
    /// confirmed. Naming the workspace is enough: the tab keeps its ID.
    Moved(Arc<str>),
    /// The destination workspace left the roster, so nothing can be read
    /// about the move and a person reviews the list instead.
    DestinationGone,
    /// The roster cannot settle the question, so the window asks the user to
    /// look before asking Rex again.
    Unsettled,
}

/// What a confirmed request did to the fleet: a creation it named, an end
/// that removed the workspace it targeted, or a move whose destination now
/// holds the tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Applied {
    Created(Key),
    Ended(Arc<str>),
    Moved(Arc<str>),
}

impl Settled {
    /// What the roster read answers for the request: a confirmed effect, one
    /// workspace named for review, or an unknown outcome that needs a person
    /// to look before Rex is asked again.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    fn answer(self) -> Result<Applied, Receipt> {
        match self {
            Self::Created(key) => Ok(Applied::Created(key)),
            Self::Ended(subject) => Ok(Applied::Ended(subject)),
            Self::Moved(to) => Ok(Applied::Moved(to)),
            Self::DestinationGone => Err(Receipt::DestinationGone),
            Self::Unconfirmed(session) => Err(Receipt::Unconfirmed(session)),
            Self::Unsettled => Err(Receipt::NeedsReview),
        }
    }
}

impl Intent {
    /// Record the effect and the fleet it will be judged against, taken from
    /// the last verified observation before anything is sent.
    pub fn record(target: String, pin: Arc<Pin>, sessions: impl Iterator<Item = Arc<str>>) -> Self {
        Self {
            id: OperationId::next(),
            target,
            pin,
            // Creation is the effect this constructor records.
            effect: Effect::CreateWorkspace,
            subject: None,
            transfer: None,
            baseline: sessions.collect(),
        }
    }

    /// Record an end of `session_id`, and the fleet it will be judged against,
    /// taken from the last verified observation before anything is sent.
    pub fn record_end(
        target: String,
        pin: Arc<Pin>,
        session_id: Arc<str>,
        sessions: impl Iterator<Item = Arc<str>>,
    ) -> Self {
        Self {
            id: OperationId::next(),
            target,
            pin,
            effect: Effect::EndWorkspace,
            subject: Some(session_id),
            transfer: None,
            baseline: sessions.collect(),
        }
    }

    /// Record a move of `window_id` out of `session_id` into `to_session_id`,
    /// and the fleet it will be judged against, taken from the last verified
    /// observation before anything is sent.
    pub fn record_transfer(
        target: String,
        pin: Arc<Pin>,
        session_id: Arc<str>,
        window_id: Arc<str>,
        to_session_id: Arc<str>,
        sessions: impl Iterator<Item = Arc<str>>,
    ) -> Self {
        Self {
            id: OperationId::next(),
            target,
            pin,
            effect: Effect::TransferWindow,
            subject: Some(session_id),
            transfer: Some(Transfer {
                window: window_id,
                to: to_session_id,
            }),
            baseline: sessions.collect(),
        }
    }

    /// This run's identity for the request, so a receipt names the one
    /// operation it answers.
    pub fn operation_id(&self) -> OperationId {
        self.id
    }

    /// What the request asked Rex to change.
    pub fn effect(&self) -> Effect {
        self.effect
    }

    /// The workspace an end or a move targets, or none for a creation.
    pub fn subject(&self) -> Option<&str> {
        self.subject.as_deref()
    }

    /// The tab a move takes and the workspace asked to take it, or none for
    /// every other effect.
    pub fn transfer(&self) -> Option<&Transfer> {
        self.transfer.as_ref()
    }

    /// The device address the request was recorded against.
    pub fn target(&self) -> &str {
        &self.target
    }

    /// The saved identity the connection was verified against when the
    /// request was recorded.
    pub fn pin(&self) -> &Arc<Pin> {
        &self.pin
    }

    /// The verified target this request was recorded against, as an opaque
    /// fingerprint of the saved address and the identity that answered it.
    /// Never the address, account, path or label itself.
    pub fn target_fingerprint(&self) -> String {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        let fields = [
            self.target.as_str(),
            self.pin.account.as_str(),
            self.pin.host_id.as_str(),
            self.pin.endpoint.as_str(),
            self.pin.instance_id.as_str(),
            self.pin.rex_version.as_str(),
            self.pin.principal.kind.as_str(),
            self.pin.principal.transport.as_str(),
        ];
        for field in fields {
            feed(&mut hash, field.as_bytes());
        }
        for number in [self.pin.principal.uid, self.pin.principal.gid]
            .into_iter()
            .flatten()
        {
            feed(&mut hash, &number.to_le_bytes());
        }
        if let Some(user) = &self.pin.principal.user_id {
            feed(&mut hash, user.as_bytes());
        }
        format!("{hash:016x}")
    }

    /// The operation a receipt carries: its identity, verified target and
    /// intended effect, recorded before dispatch.
    pub(super) fn operation(&self) -> Operation {
        Operation {
            id: self.id.to_string(),
            target: self.target_fingerprint(),
            effect: self.effect,
        }
    }

    /// Settle a lost reply from one roster Rex's own catalog answered. The
    /// effect decides the rule: a creation needs exactly one new workspace by
    /// ID, an end needs its target workspace gone, and a move needs the
    /// destination to hold the tab it named. Anything absent or ambiguous
    /// settles nothing.
    pub fn settle(&self, roster: &Roster) -> Settled {
        match self.effect {
            Effect::CreateWorkspace => self.settle_creation(roster),
            Effect::EndWorkspace => self.settle_end(roster),
            Effect::TransferWindow => self.settle_transfer(roster),
        }
    }

    /// A creation is only ever one workspace that is not in the baseline.
    fn settle_creation(&self, roster: &Roster) -> Settled {
        let mut added = roster
            .sessions
            .iter()
            .filter(|session| !self.baseline.contains(session.session_id.as_str()));
        let Some(session) = added.next() else {
            return Settled::Unsettled;
        };
        // Two new workspaces cannot be told apart, so neither is named.
        if added.next().is_some() {
            return Settled::Unsettled;
        }
        let session_id: Arc<str> = session.session_id.as_str().into();
        let mut live = session
            .blocks
            .iter()
            .filter(|block| block.status.is_some() && block.window_id.is_some());
        let Some(block) = live.next() else {
            return Settled::Unconfirmed(session_id);
        };
        if live.next().is_some() {
            return Settled::Unconfirmed(session_id);
        }
        Settled::Created((session_id, block.block_id.as_str().into()))
    }

    /// A move is confirmed only by the destination workspace holding the tab
    /// it named. The tab keeps its Rex window ID, so finding that ID there is
    /// what proves the move; the tab still sitting in its old workspace, and a
    /// destination the roster no longer lists, prove nothing either way except
    /// that a person has to look.
    fn settle_transfer(&self, roster: &Roster) -> Settled {
        let Some(transfer) = self.transfer.as_ref() else {
            return Settled::Unsettled;
        };
        let Some(destination) = roster
            .sessions
            .iter()
            .find(|session| session.session_id == transfer.to.as_ref())
        else {
            return Settled::DestinationGone;
        };
        let holds_tab = destination
            .blocks
            .iter()
            .any(|block| block.window_id.as_deref() == Some(transfer.window.as_ref()));
        if holds_tab {
            return Settled::Moved(transfer.to.clone());
        }
        Settled::Unsettled
    }

    /// An end is confirmed only by its target workspace leaving the roster.
    fn settle_end(&self, roster: &Roster) -> Settled {
        let Some(subject) = self.subject.as_deref() else {
            return Settled::Unsettled;
        };
        if roster
            .sessions
            .iter()
            .any(|session| session.session_id == subject)
        {
            return Settled::Unsettled;
        }
        Settled::Ended(subject.into())
    }
}

/// Mix one field of the verified target into the fingerprint, ending it with a
/// zero byte so two neighbouring fields cannot spell the same bytes as one.
fn feed(hash: &mut u64, field: &[u8]) {
    for byte in field.iter().copied().chain(std::iter::once(0)) {
        *hash ^= u64::from(byte);
        *hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
}

/// What became of a mutation this device asked for. Refusing to ask at all is
/// [`Error`], and these are what follows: a request that never left, a request
/// Rex answered and refused, one whose answer was lost and could not be settled
/// from Rex's own list, and one where a workspace appeared that the list cannot
/// prove is this request's. Only a reply that names the workspace is a
/// creation, and a reservation is held through all of them, so nothing is
/// asked twice while any of this is open. Every one of them is kept as a
/// receipt, which is what the control socket reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Receipt {
    /// The request never left this window, so nothing was sent and asking
    /// again is safe.
    Undispatched,
    /// Rex answered and refused it.
    Rejected,
    /// Rex may have applied it. The reply was lost and one roster read could
    /// not settle it, so the user reviews the list before asking again.
    NeedsReview,
    /// The reply was lost and the workspace the move named is gone from the
    /// roster, so no read can name what it holds now.
    DestinationGone,
    /// One workspace the fleet did not hold appeared, and nothing proves it is
    /// this request's. The user opens that workspace before asking again.
    Unconfirmed(Arc<str>),
}

/// One request a device has out: the generation it was begun in, what it asks
/// Rex for, and the request's half of the cancellation ticket its job checks.
/// The owning half stays in the device's [`Ledger`], so releasing the pending
/// request cancels the job at its next check.
#[derive(Clone)]
pub struct Ticket {
    epoch: Option<Epoch>,
    intent: Intent,
    reservation: Weak<()>,
}

impl Ticket {
    /// What this request asked Rex for, and the fleet a lost reply is settled
    /// against.
    pub fn intent(&self) -> &Intent {
        &self.intent
    }

    /// The request's half of its cancellation ticket, which the client checks
    /// before any write. The owning half stays with the device's ledger, so a
    /// released request stops at its next check.
    pub fn reservation(&self) -> Weak<()> {
        self.reservation.clone()
    }

    /// Whether the device released this request, so a job still running stops
    /// at its next check.
    pub fn cancelled(&self) -> bool {
        self.reservation.strong_count() == 0
    }
}

/// Two tickets name the same request when they share one reservation: no two
/// requests on a device ever do.
impl PartialEq for Ticket {
    fn eq(&self, other: &Self) -> bool {
        Weak::ptr_eq(&self.reservation, &other.reservation)
    }
}

impl Eq for Ticket {}

/// One device's operation ledger: the one request it is waiting on and the
/// last receipt it reported. One pending operation per device. The pending
/// request dies with its epoch, while the last reported receipt stands: it
/// reports what a person read, and the CLI quotes it.
#[derive(Default)]
pub struct Ledger {
    pending: Option<Pending>,
    last: Option<Record>,
}

/// The request a device has out: the ticket its window follows and the owning
/// half of the cancellation ticket its job checks. Dropping it cancels a job
/// still running at its next check.
struct Pending {
    ticket: Ticket,
    /// The owning half of the cancellation ticket: held, never read, so
    /// dropping the pending request drops it and the job stops at its next
    /// check.
    _owner: Arc<()>,
}

impl Ledger {
    /// The ticket of the request this device is waiting on, if one is.
    pub fn ticket(&self) -> Option<&Ticket> {
        self.pending.as_ref().map(|pending| &pending.ticket)
    }

    /// The receipt this device reports: the request still out, else the last
    /// one that answered, else that this run asked for nothing. Only a
    /// confirmation or one named workspace carries an ID, so a reader never
    /// takes an older answer for a creation.
    pub fn report(&self) -> Record {
        if let Some(pending) = &self.pending {
            return receipt::in_flight(pending.ticket.intent());
        }
        self.last.clone().unwrap_or_else(receipt::none)
    }

    /// Drop the pending request without a record: its ticket dies, so a job
    /// still running stops at its next check, and the last report stands.
    pub(crate) fn release(&mut self) {
        self.pending = None;
    }

    /// Begin one request on the generation `epoch`: the device holds its
    /// ticket and mints the reservation its job checks.
    fn begin(&mut self, epoch: Option<Epoch>, intent: Intent) -> Ticket {
        let owner = Arc::new(());
        let ticket = Ticket {
            epoch,
            intent,
            reservation: Arc::downgrade(&owner),
        };
        self.pending = Some(Pending {
            ticket: ticket.clone(),
            _owner: owner,
        });
        ticket
    }
}

impl Session {
    /// This device's operation ledger: the request it is waiting on and the
    /// receipt it last reported.
    pub fn operation(&self) -> &Ledger {
        &self.ledger
    }

    /// Begin one request on this device. Refuses, giving the request no
    /// ticket, unless the connection is Live and no request is pending: one
    /// pending operation per device, held until it is released.
    ///
    /// The ticket carries the generation it was begun in, so a later answer
    /// is recorded only for the generation that asked.
    pub fn begin(&mut self, intent: Intent) -> Option<Ticket> {
        if self.health() != Health::Live || self.ledger.pending.is_some() {
            return None;
        }
        Some(self.ledger.begin(self.epoch().cloned(), intent))
    }

    /// The ticket of the request this device is waiting on, if one is.
    pub fn ticket(&self) -> Option<&Ticket> {
        self.ledger.ticket()
    }

    /// Record the answer `result` to `ticket`'s request as this device's
    /// report. Refuses, changing neither the pending request nor the report,
    /// unless `ticket` is the pending request of this device's current
    /// generation: a ticket from a replaced generation or one this device
    /// released writes nothing.
    ///
    /// The reservation stands until the device releases it, so nothing is
    /// asked twice while the answer is followed to its new terminal.
    pub fn settle(&mut self, ticket: &Ticket, result: &Result<Applied, Receipt>) -> bool {
        let Some(pending) = self.ledger.pending.as_ref() else {
            return false;
        };
        if ticket.epoch.as_ref() != self.epoch() || pending.ticket != *ticket {
            return false;
        }
        self.ledger.last = Some(receipt::of(pending.ticket.intent(), result));
        true
    }

    /// Release the request this device is waiting on, without writing a
    /// record. Its ticket dies, so a request still running stops at its next
    /// check, and the last report stands.
    pub fn release(&mut self) {
        self.ledger.release();
    }

    /// Record that this device refused to ask Rex for a workspace: any pending
    /// request is released, and the report says why nothing was sent. Only for
    /// a request that never left: never `Error::Pending` while one is out —
    /// that would release a genuinely out request and overwrite its report.
    pub fn refuse(&mut self, error: Error) {
        self.ledger.release();
        self.ledger.last = Some(receipt::refused(error));
    }

    /// The receipt this device reports, as the control socket quotes it.
    pub fn report(&self) -> Record {
        self.ledger.report()
    }
}

/// Ask Rex for the effect `intent` recorded, exactly once, under
/// `reservation`. A reply names what it created or refuses the request; a
/// reply lost after the request left is read back instead, never sent again.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn apply(intent: &Intent, reservation: &Weak<()>) -> Result<Applied, Receipt> {
    match intent.effect() {
        Effect::CreateWorkspace => create(intent, reservation).map(Applied::Created),
        Effect::EndWorkspace => end(intent, reservation).map(Applied::Ended),
        Effect::TransferWindow => transfer(intent, reservation).map(Applied::Moved),
    }
}

/// Ask Rex for a workspace exactly once, under `reservation`. A reply names
/// what it created or refuses the request; a reply lost after the request left
/// is read back instead, never sent again.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn create(intent: &Intent, reservation: &Weak<()>) -> Result<Key, Receipt> {
    // Leave the connection under its setup deadline, and give its streams back
    // before any read that follows: dropping the selection cancels them.
    let created = {
        let connection =
            spaceport_rex_client::device::connect_pending(&intent.target, reservation.clone())
                .map_err(|_| Receipt::Undispatched)?;
        if Pin::decode(&connection.pin).map_err(|_| Receipt::Undispatched)? != *intent.pin {
            return Err(Receipt::Undispatched);
        }
        spaceport_rex_client::control::create_session(
            connection.observer,
            &connection.pin,
            None,
            || reservation.strong_count() == 0,
        )
    };
    match created {
        Ok(created) => Ok((created.session_id.into(), created.block_id.into())),
        Err(spaceport_rex_client::Error::Control(
            spaceport_rex_client::control::Error::Denied
            | spaceport_rex_client::control::Error::Refused(_)
            | spaceport_rex_client::control::Error::Moving,
        )) => Err(Receipt::Rejected),
        Err(spaceport_rex_client::Error::Control(
            spaceport_rex_client::control::Error::CreationUnknown(_),
        )) => match reconcile(intent, reservation)? {
            Applied::Created(key) => Ok(key),
            Applied::Ended(_) | Applied::Moved(_) => Err(Receipt::NeedsReview),
        },
        Err(_) => Err(Receipt::Undispatched),
    }
}

/// End the workspace `intent` targets exactly once, under `reservation`. A lost
/// reply is read back from a fresh roster instead, never sent again.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn end(intent: &Intent, reservation: &Weak<()>) -> Result<Arc<str>, Receipt> {
    let Some(subject) = intent.subject.clone() else {
        return Err(Receipt::Undispatched);
    };
    let ended = {
        let connection =
            spaceport_rex_client::device::connect_pending(&intent.target, reservation.clone())
                .map_err(|_| Receipt::Undispatched)?;
        if Pin::decode(&connection.pin).map_err(|_| Receipt::Undispatched)? != *intent.pin {
            return Err(Receipt::Undispatched);
        }
        spaceport_rex_client::control::end_session(
            connection.observer,
            &connection.pin,
            &subject,
            || reservation.strong_count() == 0,
        )
    };
    match ended {
        Ok(()) => Ok(subject),
        Err(spaceport_rex_client::Error::Control(
            spaceport_rex_client::control::Error::Denied
            | spaceport_rex_client::control::Error::Refused(_)
            // `end_session` maps every reply except Denied and Refused,
            // including a gone target, to `EndUnknown`, so this arm stays only
            // as the conservative rejection if that mapping changes.
            | spaceport_rex_client::control::Error::Moving,
        )) => Err(Receipt::Rejected),
        Err(spaceport_rex_client::Error::Control(
            spaceport_rex_client::control::Error::EndUnknown(_),
        )) => match reconcile(intent, reservation)? {
            Applied::Ended(subject) => Ok(subject),
            Applied::Created(_) | Applied::Moved(_) => Err(Receipt::NeedsReview),
        },
        Err(_) => Err(Receipt::Undispatched),
    }
}

/// Move the tab `intent` names into the workspace it names, exactly once,
/// under `reservation`. A lost reply is read back from a fresh roster instead,
/// never sent again: the same tab moved twice would ask Rex for work it has
/// already done.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn transfer(intent: &Intent, reservation: &Weak<()>) -> Result<Arc<str>, Receipt> {
    let (Some(subject), Some(transfer)) = (intent.subject.clone(), intent.transfer()) else {
        return Err(Receipt::Undispatched);
    };
    let moved = {
        let connection =
            spaceport_rex_client::device::connect_pending(&intent.target, reservation.clone())
                .map_err(|_| Receipt::Undispatched)?;
        if Pin::decode(&connection.pin).map_err(|_| Receipt::Undispatched)? != *intent.pin {
            return Err(Receipt::Undispatched);
        }
        spaceport_rex_client::control::transfer_window(
            connection.observer,
            &connection.pin,
            &subject,
            &transfer.window,
            &transfer.to,
            || reservation.strong_count() == 0,
        )
    };
    match moved {
        Ok(()) => Ok(transfer.to.clone()),
        Err(spaceport_rex_client::Error::Control(
            spaceport_rex_client::control::Error::Denied
            | spaceport_rex_client::control::Error::Refused(_)
            // `transfer_window` maps every reply except Denied and Refused,
            // including a gone workspace or tab, to `TransferUnknown`, so this
            // arm stays only as the conservative rejection if that changes.
            | spaceport_rex_client::control::Error::Moving,
        )) => Err(Receipt::Rejected),
        Err(spaceport_rex_client::Error::Control(
            spaceport_rex_client::control::Error::TransferUnknown(_),
        )) => match reconcile(intent, reservation)? {
            Applied::Moved(to) => Ok(to),
            Applied::Created(_) | Applied::Ended(_) => Err(Receipt::NeedsReview),
        },
        Err(_) => Err(Receipt::Undispatched),
    }
}

/// Read the same verified device once more, on a fresh connection, because the
/// reply to a request that may have run never arrived. The read is Rex's own
/// roster, so a workspace it confirms is the one it changed.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn reconcile(intent: &Intent, reservation: &Weak<()>) -> Result<Applied, Receipt> {
    let connection =
        spaceport_rex_client::device::connect_pending(&intent.target, reservation.clone())
            .map_err(|_| Receipt::NeedsReview)?;
    if Pin::decode(&connection.pin).map_err(|_| Receipt::NeedsReview)? != *intent.pin {
        return Err(Receipt::NeedsReview);
    }
    let spaceport_rex_client::device::Connection {
        guard,
        observer,
        pin,
        screens,
    } = connection;
    let mut settled = Settled::Unsettled;
    let read = spaceport_rex_client::control::observe(observer, &pin, |observed| {
        let spaceport_rex_client::control::Observed::Settled(roster) = observed else {
            return Ok(true);
        };
        settled = intent.settle(roster);
        // One complete roster is all a reconcile asks for.
        Ok(false)
    });
    drop((guard, screens));
    match read {
        Ok(()) => settled.answer(),
        Err(_) => Err(Receipt::NeedsReview),
    }
}

#[cfg(test)]
mod tests;
