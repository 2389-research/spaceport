//! Show the running app's Add Device confirmation for one verified SSH target
//! a local caller proposed, then report what the person did with it.
//!
//! Verification and the catalog read run on the background executor; the
//! request is parked and checks their answer on its own tick. The person is
//! asked in the window's existing Add Device dialog, and nothing is saved
//! unless they accept it there. One proposal belongs to the window whose form
//! holds it, and a second request for the same target joins it rather than
//! asking again.
use super::*;
use crate::control::protocol::rex::{PROPOSE_WAIT_SECONDS, ProposeOutcome, ProposeReport};
use crate::menu::Page;
use crate::menu::devices::{RexDevices, RexProposalAnswer, RexProposalCheck};
use crate::rex::hosts::{self, Host};
use gpui::{BorrowAppContext as _, WindowId};
use std::sync::{Arc, Mutex, Weak};

/// A dialog or menu holds the window, so a proposal has nothing to open into.
const BUSY: &str = "A dialog is open in the window; close it first";

/// A Core add still settling holds Add Device, so a proposal waits for it.
const CORE_WAIT: &str = "A Core add is still settling; try again once it finishes";

/// The proposed destination's wording when the app cannot report its answer.
const FAILED: &str = "The Rex device proposal cannot be reported";

pub(super) fn serve(
    caller: &Caller,
    proposed: Proposed,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    let Proposed {
        alias,
        expected_account,
        expected_host_id,
        label,
    } = proposed;
    if !crate::rex::informed(cx) || cx.try_global::<RexDevices>().is_none() {
        return incoming.respond(Response::error(
            ErrorCode::Unsupported,
            "Rex observation is disabled",
        ));
    }
    // The alias and label rules need no device, so a refusal costs no dial.
    let target = match hosts::address(&alias) {
        Ok(target) => target,
        Err(error) => return incoming.respond(failed(&error.to_string(), None, None)),
    };
    let label = match hosts::label(&label, &target) {
        Ok(label) => label,
        Err(error) => {
            return incoming.respond(failed(&error.to_string(), Some(&target), None));
        }
    };
    let handle = match proposal_window(caller, cx) {
        Ok(handle) => handle,
        Err(response) => return incoming.respond(response),
    };
    let window = handle.window_id();
    // An open proposal belongs to the window that asked for it: no other
    // window may replace its question. A window that closed since takes its
    // question with it, so its dead owner cannot keep the others out.
    if let Some(owner) = RexDevices::open_proposal_owner(cx)
        && owner != window
    {
        if window_exists(cx, owner) {
            return incoming.respond(Response::error(ErrorCode::WindowBusy, BUSY));
        }
        RexDevices::cancel_dead_owner(cx, owner);
    }
    let open = window_open(
        handle,
        window,
        &target,
        &label,
        &expected_account,
        &expected_host_id,
        cx,
    );
    let deadline = Instant::now() + Duration::from_secs(PROPOSE_WAIT_SECONDS);
    match open {
        Open::Closed => incoming.respond(Response::error(ErrorCode::NoWindow, "The window closed")),
        Open::Busy => incoming.respond(Response::error(ErrorCode::WindowBusy, BUSY)),
        Open::Proposal => {
            // A repeated request joins the same dialog and waits for the same
            // person's answer: nothing is verified or opened a second time.
            let focused = handle
                .update(cx, |view, window, cx| {
                    view.propose_rex_device(
                        &target,
                        &label,
                        &expected_account,
                        &expected_host_id,
                        window,
                        cx,
                    )
                })
                .unwrap_or(false);
            if !focused {
                return incoming.respond(Response::error(ErrorCode::WindowBusy, BUSY));
            }
            let waiting = Waiting::standing(
                handle,
                target,
                label,
                expected_account,
                expected_host_id,
                deadline,
                RexDevices::proposal_round(cx),
            );

            park(incoming, waiting, watches, cx);
        }
        Open::Free => {
            let round = RexDevices::proposal_round(cx);
            let (done, ticket) =
                start_check(cx, &target, &label, &expected_account, &expected_host_id);
            let waiting = Waiting::verifying(
                handle,
                target,
                label,
                expected_account,
                expected_host_id,
                done,
                deadline,
                (round, ticket),
            );
            park(incoming, waiting, watches, cx);
        }
    }
}

/// The window a proposal acts in, or the response that refuses it: a Core add
/// still settling holds Add Device, and without a window nothing is shown.
fn proposal_window(
    caller: &Caller,
    cx: &mut App,
) -> Result<WindowHandle<SpaceportWindow>, Response> {
    if RexDevices::proposal_blocked(cx) {
        return Err(Response::error(ErrorCode::WindowBusy, CORE_WAIT));
    }
    window_for(caller, cx)
}

/// Whether a window with this id is still open in the app.
fn window_exists(cx: &App, window: WindowId) -> bool {
    cx.windows()
        .iter()
        .any(|handle| handle.window_id() == window)
}

/// Starts the catalog and address check for a fresh proposal on the background
/// executor, and returns the slot its answer lands in. A fresh request for a
/// destination the person already answered asks again: the old answer belongs
/// to the question that settled it, not to this one.
fn start_check(
    cx: &mut App,
    target: &str,
    label: &str,
    account: &str,
    host_id: &str,
) -> (Arc<Mutex<Option<RexProposalCheck>>>, Arc<()>) {
    let done = Arc::new(Mutex::new(None));
    let ticket = Arc::new(());
    let job = {
        let target = target.to_owned();
        let label = label.to_owned();
        let expected_host_id = host_id.to_owned();
        let expected_account = account.to_owned();
        let pending = Arc::downgrade(&ticket);
        async move { check(target, label, expected_host_id, expected_account, pending) }
    };
    cx.update_global::<RexDevices, _>(|devices, cx| {
        devices.start_propose_job(job, done.clone(), cx)
    })
    .detach();
    (done, ticket)
}

/// What the window holds now for a proposal: free, this same proposal
/// already open, another dialog, or a window that is gone.
enum Open {
    Free,
    Proposal,
    Busy,
    Closed,
}

#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-31: the window, the filed destination and the parked list"
)]
fn window_open(
    handle: WindowHandle<SpaceportWindow>,
    owner: WindowId,
    target: &str,
    label: &str,
    account: &str,
    host_id: &str,
    cx: &mut App,
) -> Open {
    handle
        .read_with(cx, |view, cx| {
            if view.menu.page.is_none() {
                return Open::Free;
            }
            if view.menu.page == Some(Page::AddDevice)
                && RexDevices::proposal_is_open(cx, owner, target, label, account, host_id)
            {
                return Open::Proposal;
            }
            Open::Busy
        })
        .unwrap_or(Open::Closed)
}

/// Parks a propose request until the person answers or its wait runs out.
fn park(incoming: socket::Incoming, mut waiting: Waiting, watches: &mut Watches, cx: &mut App) {
    let expired = {
        let report = waiting.report(
            ProposeOutcome::PendingConfirmation,
            Some("The confirmation is still open in Spaceport".into()),
        );
        replied(report, FAILED)
    };
    watches.add(
        incoming,
        Duration::from_secs(PROPOSE_WAIT_SECONDS + 5),
        move |cx| waiting.check(cx),
        expired,
        cx,
    );
}

/// A parked propose request. It opens the Add Device dialog once the
/// background check verified the target, then waits for the person's answer
/// in that dialog, bounded by `deadline`.
struct Waiting {
    account: String,
    deadline: Instant,
    handle: WindowHandle<SpaceportWindow>,
    host_id: String,
    label: String,
    /// The background check's answer, read once.
    checked: Option<Arc<Mutex<Option<RexProposalCheck>>>>,
    /// Whether the dialog is this request's to open, or already open.
    opening: bool,
    /// Whether the dialog is showing, so what remains is the person's answer.
    opened: bool,
    /// The proposal round this request started in: a record settled earlier is
    /// not taken for a sibling's answer.
    round: u64,
    /// The round of the proposal this request is bound to, once it is showing:
    /// its answers are read from that round only.
    bound: u64,
    target: String,
    /// Keeps this request's check alive: the request that owns it is dropped
    /// when the caller hangs up or the wait ends, and the check stops.
    _ticket: Arc<()>,
    /// The window that asked, which owns the proposal it opens.
    window: WindowId,
}

impl Waiting {
    /// A request that has to verify the target before the dialog opens.
    #[allow(
        clippy::too_many_arguments,
        reason = "2026-12-31: the window, the filed destination, its check slot, its round and its ticket"
    )]
    fn verifying(
        handle: WindowHandle<SpaceportWindow>,
        target: String,
        label: String,
        account: String,
        host_id: String,
        checked: Arc<Mutex<Option<RexProposalCheck>>>,
        deadline: Instant,
        (round, ticket): (u64, Arc<()>),
    ) -> Self {
        Self {
            account,
            deadline,
            handle,
            host_id,
            label,
            checked: Some(checked),
            opening: true,
            opened: false,
            round,
            bound: 0,
            target,
            _ticket: ticket,
            window: handle.window_id(),
        }
    }

    /// A repeated request that joins the proposal dialog already open.
    fn standing(
        handle: WindowHandle<SpaceportWindow>,
        target: String,
        label: String,
        account: String,
        host_id: String,
        deadline: Instant,
        round: u64,
    ) -> Self {
        Self {
            account,
            deadline,
            handle,
            host_id,
            label,
            checked: None,
            opening: false,
            opened: true,
            round,
            bound: round,
            target,
            _ticket: Arc::new(()),
            window: handle.window_id(),
        }
    }

    fn check(&mut self, cx: &mut App) -> Option<Response> {
        if self.opening && !self.opened {
            let checked = self
                .checked
                .as_ref()
                .and_then(|slot| slot.lock().ok())
                .and_then(|mut slot| slot.take());
            if let Some(checked) = checked {
                match checked {
                    RexProposalCheck::AlreadyVerified(host) => {
                        return Some(self.verified(ProposeOutcome::AlreadyVerified, &host, None));
                    }
                    RexProposalCheck::Conflict(message) => {
                        return Some(self.report(ProposeOutcome::Conflict, Some(message)));
                    }
                    RexProposalCheck::Unavailable(message) => {
                        return Some(self.report(ProposeOutcome::Unavailable, Some(message)));
                    }
                    RexProposalCheck::Verified(host) => {
                        if let Some(response) = self.sibling(cx) {
                            return Some(response);
                        }
                        if let Some(response) = self.show(&host, cx) {
                            return Some(response);
                        }
                    }
                }
            }
        }
        if self.opened
            && let Some(answer) =
                RexDevices::proposal_answer(cx, self.window, &self.target, self.bound)
        {
            return Some(self.settled(answer));
        }
        if self.handle.update(cx, |_, _, _| ()).is_err() {
            // A window that closed before the device was confirmed, or while
            // it was still verifying, ends the request: the ticket drops and
            // the check's dial stops with it.
            RexDevices::cancel_proposal_for(cx, self.window, &self.target);
            return Some(self.answer(
                ProposeOutcome::Cancelled,
                Some("The window closed before the device was confirmed".into()),
            ));
        }
        if Instant::now() >= self.deadline {
            return Some(if self.opened {
                self.answer(
                    ProposeOutcome::PendingConfirmation,
                    Some("The confirmation is still open in Spaceport".into()),
                )
            } else {
                self.report(
                    ProposeOutcome::Unavailable,
                    Some("The device could not be verified in time".into()),
                )
            });
        }
        // A request that joined a dialog whose proposal is gone waited on a
        // question nobody holds any more: it answers cancelled rather than
        // wait out its deadline for a form that closed long ago.
        if self.opened && !RexDevices::proposal_held(cx, self.window, &self.target, self.bound) {
            return Some(self.answer(
                ProposeOutcome::Cancelled,
                Some("The proposal ended before the person answered it".into()),
            ));
        }
        None
    }

    /// Answers from a sibling request that already settled this proposal,
    /// before opening the dialog again. A slower identical verification must
    /// never reopen the form the person already answered.
    fn sibling(&self, cx: &mut App) -> Option<Response> {
        if RexDevices::open_proposal_owner(cx).is_some_and(|owner| owner != self.window) {
            return Some(Response::error(ErrorCode::WindowBusy, BUSY));
        }
        // Only an answer another request reached after this one began is this
        // question's: a record settled before it is not.
        if RexDevices::proposal_round(cx) > self.round
            && let Some(answer) = RexDevices::matching_answer(
                cx,
                self.window,
                &self.target,
                &self.label,
                &self.account,
                &self.host_id,
            )
        {
            return Some(self.settled(answer));
        }
        if matches!(
            RexDevices::answered_target(cx, self.window, &self.target),
            Some(RexProposalAnswer::Enrolled(_))
        ) && RexDevices::proposal_round(cx) > self.round
        {
            // Only an enrollment another request reached after this one began
            // blocks it: a record settled earlier is not this question's answer.
            return Some(self.report(
                ProposeOutcome::Conflict,
                Some("That target is already saved as a different device".into()),
            ));
        }
        None
    }

    /// Opens the Add Device dialog for a verified host, or answers why the
    /// window could not show it.
    fn show(&mut self, host: &Host, cx: &mut App) -> Option<Response> {
        let opened = self.handle.update(cx, |view, window, cx| {
            view.propose_rex_device(
                &host.target,
                &host.label,
                host.account(),
                host.host_id(),
                window,
                cx,
            )
        });
        match opened {
            Ok(true) => {
                self.opened = true;
                self.bound = RexDevices::proposal_round(cx);
                None
            }
            Ok(false) => {
                let busy = self
                    .handle
                    .read_with(cx, |view, _| view.menu.page.is_some())
                    .unwrap_or(false);
                Some(if busy {
                    Response::error(ErrorCode::WindowBusy, BUSY)
                } else {
                    self.report(
                        ProposeOutcome::Unavailable,
                        Some("The window cannot open Add Device now".into()),
                    )
                })
            }
            Err(_) => {
                RexDevices::cancel_proposal_for(cx, self.window, &self.target);
                Some(self.verified(
                    ProposeOutcome::Cancelled,
                    host,
                    Some("The window closed before the device was confirmed".into()),
                ))
            }
        }
    }

    /// The answer a proposal gave, in the record its answer left.
    fn settled(&self, answer: RexProposalAnswer) -> Response {
        match answer {
            RexProposalAnswer::Enrolled(host) => {
                self.verified(ProposeOutcome::Enrolled, &host, None)
            }
            RexProposalAnswer::Cancelled => self.answer(ProposeOutcome::Cancelled, None),
        }
    }

    /// The report for a target the app verified: its confirmed destination
    /// and identity.
    fn verified(&self, outcome: ProposeOutcome, host: &Host, message: Option<String>) -> Response {
        replied(
            ProposeReport {
                outcome,
                label: Some(host.label.clone()),
                target: Some(host.target.clone()),
                host_id: Some(host.host_id().to_owned()),
                account: Some(host.account().to_owned()),
                message,
            },
            FAILED,
        )
    }

    /// The report for a target the app verified in this request's own terms.
    fn answer(&self, outcome: ProposeOutcome, message: Option<String>) -> Response {
        replied(
            ProposeReport {
                outcome,
                label: Some(self.label.clone()),
                target: Some(self.target.clone()),
                host_id: Some(self.host_id.clone()),
                account: Some(self.account.clone()),
                message,
            },
            FAILED,
        )
    }

    /// The report for a request that verified nothing: the destination asked
    /// for and why it stopped there.
    fn report(&self, outcome: ProposeOutcome, message: Option<String>) -> Response {
        replied(
            ProposeReport {
                outcome,
                label: Some(self.label.clone()),
                target: Some(self.target.clone()),
                host_id: None,
                account: None,
                message,
            },
            FAILED,
        )
    }
}

/// One refusal before anything was verified, as a conflict report, with the
/// parsed destination when there is one.
fn failed(message: &str, target: Option<&str>, label: Option<&str>) -> Response {
    replied(
        ProposeReport {
            outcome: ProposeOutcome::Conflict,
            label: label.map(str::to_owned),
            target: target.map(str::to_owned),
            host_id: None,
            account: None,
            message: Some(message.to_owned()),
        },
        FAILED,
    )
}

/// Run on the background executor. Reads the catalog, then verifies the
/// address over both SSH channels; nothing is saved or installed here.
fn check(
    target: String,
    label: String,
    expected_host_id: String,
    expected_account: String,
    pending: Weak<()>,
) -> RexProposalCheck {
    let saved = match hosts::load() {
        Ok(saved) => saved,
        Err(error) => return RexProposalCheck::Unavailable(error.to_string()),
    };
    check_from(
        &saved,
        &target,
        &label,
        &expected_host_id,
        &expected_account,
        |target, label, host_id, account| hosts::proposed(target, label, host_id, account, pending),
    )
}

/// The one composition of the catalog check and the address verification,
/// kept apart from the dial so a test checks the order and arguments.
fn check_from(
    saved: &[Host],
    target: &str,
    label: &str,
    expected_host_id: &str,
    expected_account: &str,
    verify: impl FnOnce(&str, &str, &str, &str) -> Result<Host, hosts::Error>,
) -> RexProposalCheck {
    match in_catalog(saved, target, label, expected_host_id, expected_account) {
        Some(checked) => checked,
        None => match verify(target, label, expected_host_id, expected_account) {
            Ok(host) => RexProposalCheck::Verified(host),
            Err(error) => match outcome_of(&error) {
                ProposeOutcome::Conflict => RexProposalCheck::Conflict(error.to_string()),
                _ => RexProposalCheck::Unavailable(error.to_string()),
            },
        },
    }
}

/// What the catalog settles before any address is dialed: a record at the
/// target with the requested label and expected identity is already
/// verified; anything else at the target or label is a conflict. `None`
/// leaves the address to verify.
fn in_catalog(
    saved: &[Host],
    target: &str,
    label: &str,
    expected_host_id: &str,
    expected_account: &str,
) -> Option<RexProposalCheck> {
    if let Some(host) = saved.iter().find(|host| host.target == target) {
        if host.label == label
            && host.account() == expected_account
            && host.host_id() == expected_host_id
        {
            return Some(RexProposalCheck::AlreadyVerified(host.clone()));
        }
        return Some(RexProposalCheck::Conflict(
            "That target is already saved as a different device".into(),
        ));
    }
    saved.iter().any(|host| host.label == label).then(|| {
        RexProposalCheck::Conflict("Another saved Rex device already has that label".into())
    })
}

/// Which outcome a failed check is: a catalog or identity refusal is a
/// conflict, while a transport or state failure leaves the address
/// unavailable. The one place this mapping is written.
fn outcome_of(error: &hosts::Error) -> ProposeOutcome {
    match error {
        hosts::Error::Conflict
        | hosts::Error::Identity
        | hosts::Error::Label(_)
        | hosts::Error::Invalid
        | hosts::Error::Limit
        | hosts::Error::Unconfirmed
        | hosts::Error::Decision
        | hosts::Error::Ambiguous
        | hosts::Error::Missing => ProposeOutcome::Conflict,
        hosts::Error::Probe(_)
        | hosts::Error::Io(_)
        | hosts::Error::State(_)
        | hosts::Error::Json(_)
        | hosts::Error::UnsafePath => ProposeOutcome::Unavailable,
    }
}

/// The catalog's answer for a proposal, for tests that keep the catalog off
/// this machine's state directory.
#[cfg(test)]
pub(in crate::control::server) fn catalog_answer(
    saved: &[Host],
    target: &str,
    label: &str,
    expected_host_id: &str,
    expected_account: &str,
) -> Option<RexProposalCheck> {
    in_catalog(saved, target, label, expected_host_id, expected_account)
}

/// The catalog and verification composition for tests that never dial.
#[cfg(test)]
pub(in crate::control::server) fn check_with(
    saved: &[Host],
    target: &str,
    label: &str,
    expected_host_id: &str,
    expected_account: &str,
    verify: impl FnOnce(&str, &str, &str, &str) -> Result<Host, hosts::Error>,
) -> RexProposalCheck {
    check_from(
        saved,
        target,
        label,
        expected_host_id,
        expected_account,
        verify,
    )
}

/// Which outcome a failed check maps to, for tests that never dial.
#[cfg(test)]
pub(in crate::control::server) fn check_outcome(error: &hosts::Error) -> ProposeOutcome {
    outcome_of(error)
}

/// What a parked request with a deadline a test places in the past runs, so
/// the expiry paths are checked without waiting on the clock.
#[cfg(test)]
pub(in crate::control::server) fn waiting_standing(
    handle: WindowHandle<SpaceportWindow>,
    target: String,
    label: String,
    account: String,
    host_id: String,
    deadline: Instant,
) -> impl FnMut(&mut App) -> Option<Response> {
    let mut waiting = Waiting::standing(handle, target, label, account, host_id, deadline, 0);
    move |cx| waiting.check(cx)
}

#[cfg(test)]
pub(in crate::control::server) fn waiting_verifying(
    handle: WindowHandle<SpaceportWindow>,
    target: String,
    label: String,
    account: String,
    host_id: String,
    done: Arc<Mutex<Option<RexProposalCheck>>>,
    deadline: Instant,
) -> impl FnMut(&mut App) -> Option<Response> {
    let mut waiting = Waiting::verifying(
        handle,
        target,
        label,
        account,
        host_id,
        done,
        deadline,
        (0, Arc::new(())),
    );
    move |cx| waiting.check(cx)
}
