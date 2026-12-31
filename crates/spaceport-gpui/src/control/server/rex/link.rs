//! Connect or detach one saved Rex device for a local caller, and report what
//! the app requested and then observed.
//!
//! Nothing here dials an address, saves a record or stops a remote terminal:
//! the app's own connect funnel and disconnect path do the work, and the
//! states that keep a person in charge — a disabled device, a pending trust
//! prompt, a missing automatic opt-in and the person's own disconnect — answer
//! before anything is opened.
use super::*;
use crate::control::protocol::RexOp;
use crate::control::protocol::rex::{
    CONNECT_WAIT_SECONDS, DeviceOutcome, DeviceReport, DeviceRequest, Failure, State,
};
use crate::menu::devices::{RexDevices, RexLinkAnswer, RexLinkSlot};
use crate::rex::catalog;
use crate::rex::hosts::{self, Host};
use crate::rex::{Health, Monitor, informed};
use std::sync::{Arc, Mutex};

/// What the app cannot report: a report is a plain record of what it observed.
const FAILED: &str = "The Rex device answer cannot be reported";

/// One connect or detach request, whichever of the two operations the caller
/// sent, with its saved device and the identity it expects.
pub(super) fn op(
    caller: &Caller,
    op: RexOp,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    let (request, device, expected_host_id, expected_account) = match op {
        RexOp::ConnectDevice {
            device,
            expected_host_id,
            expected_account,
        } => (
            DeviceRequest::Connect,
            device,
            expected_host_id,
            expected_account,
        ),
        RexOp::DetachDevice {
            device,
            expected_host_id,
            expected_account,
        } => (
            DeviceRequest::Detach,
            device,
            expected_host_id,
            expected_account,
        ),
        other => {
            let _ = other;
            return incoming.respond(Response::error(
                ErrorCode::InvalidRequest,
                "Not a Rex device connection operation",
            ));
        }
    };
    match request {
        DeviceRequest::Connect => connect(
            caller,
            device,
            expected_host_id,
            expected_account,
            incoming,
            watches,
            cx,
        ),
        DeviceRequest::Detach => detach(
            caller,
            device,
            expected_host_id,
            expected_account,
            incoming,
            cx,
        ),
    }
}

pub(super) fn connect(
    caller: &Caller,
    device: String,
    expected_host_id: String,
    expected_account: String,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    if !observing(cx) {
        return incoming.respond(Response::error(
            ErrorCode::Unsupported,
            "Rex observation is disabled",
        ));
    }
    let request = DeviceRequest::Connect;
    let saved = match trusted(cx, &device, &expected_host_id, &expected_account, request) {
        Ok(saved) => saved,
        Err(response) => return incoming.respond(response),
    };
    if let Some((outcome, message)) = held(cx, &saved) {
        return incoming.respond(answer(cx, request, outcome, &saved, None, Some(message)));
    }
    // A live connection is left exactly as it is: nothing is opened again,
    // nothing is selected and no second stream starts.
    if live(cx, &saved.target) {
        return incoming.respond(answer(
            cx,
            request,
            DeviceOutcome::AlreadyConnected,
            &saved,
            None,
            None,
        ));
    }
    // One parked connect at a time: a second would take the slot the first
    // waits on and leave it answering `connecting` for a device that opened.
    if RexDevices::link_pending(cx) {
        let message = Some("Another connect request is already waiting on this app".into());
        return incoming.respond(answer(
            cx,
            request,
            DeviceOutcome::Unavailable,
            &saved,
            None,
            message,
        ));
    }
    let handle = match window_for_device(caller, cx, &saved.target) {
        Ok(handle) => handle,
        Err(response) => return incoming.respond(response),
    };
    let slot: RexLinkSlot = Arc::new(Mutex::new(None));
    RexDevices::begin_link(cx, slot.clone());
    let opened = handle
        .update(cx, |view, window, cx| {
            view.link_rex_connect(&saved.target, window, cx)
        })
        .unwrap_or(false);
    if !opened {
        RexDevices::end_link(cx, &slot);
        let message = "The app could not start opening that device now".to_owned();
        return incoming.respond(answer(
            cx,
            request,
            DeviceOutcome::Unavailable,
            &saved,
            None,
            Some(message),
        ));
    }
    let waiting = Waiting {
        deadline: Instant::now() + Duration::from_secs(CONNECT_WAIT_SECONDS),
        handle,
        request,
        saved,
        slot,
    };
    parked(incoming, waiting, watches, cx);
}

pub(super) fn detach(
    caller: &Caller,
    device: String,
    expected_host_id: String,
    expected_account: String,
    incoming: socket::Incoming,
    cx: &mut App,
) {
    if !observing(cx) {
        return incoming.respond(Response::error(
            ErrorCode::Unsupported,
            "Rex observation is disabled",
        ));
    }
    let request = DeviceRequest::Detach;
    let saved = match trusted(cx, &device, &expected_host_id, &expected_account, request) {
        Ok(saved) => saved,
        Err(response) => return incoming.respond(response),
    };
    let connected = Monitor::find(Some(&saved.target), cx).is_some();
    if !connected {
        // Nothing is open, and the device still counts as one the person ended:
        // a later attempt to open it is not taken for an automatic return.
        RexDevices::mark_detached(cx, &saved.target);
        return incoming.respond(answer(
            cx,
            request,
            DeviceOutcome::AlreadyDetached,
            &saved,
            None,
            None,
        ));
    }
    match window_for_device(caller, cx, &saved.target) {
        Ok(handle) => {
            let _ = handle.update(cx, |view, _, cx| view.link_rex_detach(&saved.target, cx));
        }
        Err(_) => {
            // No window to clear a pending input on: the record still leaves
            // the fleet and the device still counts as one the person ended.
            RexDevices::mark_detached(cx, &saved.target);
            Monitor::forget(Some(&saved.target), cx);
        }
    }
    incoming.respond(answer(
        cx,
        request,
        DeviceOutcome::Detached,
        &saved,
        None,
        None,
    ));
}

/// Whether the app can act on a device at all; a Rex-disabled app answers the
/// same refusal for every operation.
fn observing(cx: &App) -> bool {
    informed(cx) && cx.try_global::<RexDevices>().is_some()
}

/// The one saved device a caller named, when it is the server ID and account
/// the caller expects; otherwise the report that says why nothing happened.
fn trusted(
    cx: &App,
    device: &str,
    expected_host_id: &str,
    expected_account: &str,
    requested: DeviceRequest,
) -> Result<Host, Response> {
    match hosts::resolve_in(RexDevices::saved(cx), device) {
        Ok(saved) if saved.host_id() == expected_host_id && saved.account() == expected_account => {
            Ok(saved)
        }
        Ok(saved) => Err(answer(
            cx,
            requested,
            DeviceOutcome::ChangedIdentity,
            &saved,
            None,
            Some("The saved device answers as a different server or account than expected".into()),
        )),
        Err(hosts::Error::Ambiguous) => Err(bare(
            requested,
            DeviceOutcome::Ambiguous,
            Some("More than one saved Rex device answers to that name".into()),
        )),
        Err(_) => Err(bare(
            requested,
            DeviceOutcome::Unknown,
            Some("No saved Rex device answers to that name".into()),
        )),
    }
}

/// The states that keep a person in charge of a device: each answers before
/// anything is dialled and leaves the saved record as it was.
fn held(cx: &App, saved: &Host) -> Option<(DeviceOutcome, String)> {
    if !saved.enabled {
        return Some((
            DeviceOutcome::Disabled,
            "The saved device is disabled; enable it in the app to connect it".into(),
        ));
    }
    if saved.unconfirmed {
        return Some((
            DeviceOutcome::PendingConfirmation,
            "The device's next Connect has to be confirmed by a person in the app".into(),
        ));
    }
    if !saved.automatic {
        return Some((
            DeviceOutcome::NeedsOptIn,
            "The device has no automatic connection opt-in; automation does not open it".into(),
        ));
    }
    let detached = cx
        .try_global::<RexDevices>()
        .is_some_and(|devices| devices.is_detached(&saved.target));
    if detached {
        return Some((
            DeviceOutcome::ManualDisconnect,
            "The person ended this device's connection in this app run".into(),
        ));
    }
    None
}

/// Whether the device has a live, verified connection now.
fn live(cx: &App, target: &str) -> bool {
    Monitor::find(Some(target), cx).is_some_and(|monitor| monitor.session.health() == Health::Live)
}

/// The window a request acts in: the one drawing this device, so the attempt
/// lands where the device is and never claims another window's surface; else
/// the window the caller named, or the frontmost.
fn window_for_device(
    caller: &Caller,
    cx: &mut App,
    target: &str,
) -> Result<WindowHandle<SpaceportWindow>, Response> {
    let holder = Monitor::find(Some(target), cx).and_then(|monitor| {
        main_windows(cx)
            .into_iter()
            .find(|handle| monitor.holds(handle.window_id()))
    });
    match holder {
        Some(handle) => Ok(handle),
        None => window_for(caller, cx),
    }
}

/// The state and diagnosis the app holds for one device now, in the same
/// words `rex doctor` reports them.
fn observed(cx: &App, target: &str) -> (Option<State>, Option<Failure>) {
    let walk = catalog::walk(cx);
    let Some(candidate) = walk.iter().find(|candidate| candidate.target == target) else {
        return (None, None);
    };
    let failure = candidate
        .monitor
        .and_then(|monitor| monitor.session.failure());
    (Some(candidate.state()), failure)
}

/// A report for one named device: what was asked, what became of it, and what
/// the app observes about the device now.
fn answer(
    cx: &App,
    requested: DeviceRequest,
    outcome: DeviceOutcome,
    saved: &Host,
    failure: Option<Failure>,
    message: Option<String>,
) -> Response {
    let (state, seen) = observed(cx, &saved.target);
    replied(
        DeviceReport {
            requested,
            outcome,
            label: Some(saved.label.clone()),
            target: Some(saved.target.clone()),
            host_id: Some(saved.host_id().to_owned()),
            account: Some(saved.account().to_owned()),
            state,
            failure: failure.or(seen),
            message,
        },
        FAILED,
    )
}

/// A report for a request that named no device the app could read.
fn bare(requested: DeviceRequest, outcome: DeviceOutcome, message: Option<String>) -> Response {
    replied(
        DeviceReport {
            requested,
            outcome,
            label: None,
            target: None,
            host_id: None,
            account: None,
            state: None,
            failure: None,
            message,
        },
        FAILED,
    )
}

/// A parked connect request, checked on the app's tick until the attempt
/// answers or the wait runs out.
struct Waiting {
    deadline: Instant,
    handle: WindowHandle<SpaceportWindow>,
    request: DeviceRequest,
    saved: Host,
    slot: RexLinkSlot,
}

impl Waiting {
    fn check(&mut self, cx: &mut App) -> Option<Response> {
        let settled = self.slot.lock().ok().and_then(|mut slot| slot.take());
        if let Some(settled) = settled {
            RexDevices::end_link(cx, &self.slot);
            return Some(self.settled(cx, settled));
        }
        if self.handle.update(cx, |_, _, _| ()).is_err() {
            RexDevices::end_link(cx, &self.slot);
            let message = Some("The window closed while the device was opening".into());
            return Some(answer(
                cx,
                self.request,
                DeviceOutcome::Unavailable,
                &self.saved,
                None,
                message,
            ));
        }
        if Instant::now() < self.deadline {
            return None;
        }
        RexDevices::end_link(cx, &self.slot);
        let message = Some("The device is still opening; check it with rex doctor".into());
        Some(answer(
            cx,
            self.request,
            DeviceOutcome::Connecting,
            &self.saved,
            None,
            message,
        ))
    }

    /// What the attempt the request started became: a verified connection is
    /// reported as connected, and a refusal keeps its class so a changed
    /// identity reads as one. A device the person ended while the attempt ran
    /// is reported as the person's own disconnect, whatever the attempt said.
    fn settled(&self, cx: &App, settled: RexLinkAnswer) -> Response {
        let detached = cx
            .try_global::<RexDevices>()
            .is_some_and(|devices| devices.is_detached(&self.saved.target));
        if detached {
            let message =
                Some("The person ended this device's connection while it was opening".into());
            return answer(
                cx,
                self.request,
                DeviceOutcome::ManualDisconnect,
                &self.saved,
                None,
                message,
            );
        }
        match settled {
            RexLinkAnswer::Connected => answer(
                cx,
                self.request,
                DeviceOutcome::Connected,
                &self.saved,
                None,
                None,
            ),
            RexLinkAnswer::Failed { failure, message } => {
                let outcome = if failure == Failure::ChangedIdentity {
                    DeviceOutcome::ChangedIdentity
                } else {
                    DeviceOutcome::Unavailable
                };
                answer(
                    cx,
                    self.request,
                    outcome,
                    &self.saved,
                    Some(failure),
                    Some(message),
                )
            }
        }
    }
}

/// A parked connect request with the deadline and slot a test names, so a test
/// drives the wait and its expiry without dialling anything.
#[cfg(test)]
pub(in crate::control::server) fn waiting_link(
    handle: WindowHandle<SpaceportWindow>,
    saved: Host,
    slot: RexLinkSlot,
    deadline: Instant,
) -> impl FnMut(&mut App) -> Option<Response> {
    let mut waiting = Waiting {
        deadline,
        handle,
        request: DeviceRequest::Connect,
        saved,
        slot,
    };
    move |cx| waiting.check(cx)
}

/// Parks a connect request until its attempt answers or its wait runs out.
fn parked(incoming: socket::Incoming, mut waiting: Waiting, watches: &mut Watches, cx: &mut App) {
    let message = Some("The device is still opening; check it with rex doctor".into());
    let saved = waiting.saved.clone();
    let request = waiting.request;
    let expired = replied(
        DeviceReport {
            requested: request,
            outcome: DeviceOutcome::Connecting,
            label: Some(saved.label.clone()),
            target: Some(saved.target.clone()),
            host_id: Some(saved.host_id().to_owned()),
            account: Some(saved.account().to_owned()),
            state: None,
            failure: None,
            message,
        },
        FAILED,
    );
    watches.add(
        incoming,
        Duration::from_secs(CONNECT_WAIT_SECONDS + 5),
        move |cx| waiting.check(cx),
        expired,
        cx,
    );
}
