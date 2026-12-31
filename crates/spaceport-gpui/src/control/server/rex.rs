// ABOUTME: Report the app's cached Rex roster, current selection and last receipt, without connecting.
// ABOUTME: Explain one device from that state, and read it again only for a bounded probe.
// ABOUTME: Park a watch reader until the fleet it names has changed.
use super::{Watches, socket, *};
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use crate::control::Cursor;
use crate::control::protocol::{Call, RexOp};
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use crate::rex::fleet::{Discontinuity, Document, Fleet};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use gpui::AppContext as _;
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use gpui::Global;

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod link;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod propose;

/// The destination a propose request names and the identity it expects it to
/// answer with.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) struct Proposed {
    pub(super) alias: String,
    pub(super) expected_account: String,
    pub(super) expected_host_id: String,
    pub(super) label: String,
}
#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
pub(in crate::control::server) use link::waiting_link;
#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
pub(in crate::control::server) use propose::{
    catalog_answer, check_outcome, check_with, waiting_standing, waiting_verifying,
};

pub(super) fn serve(
    call: Call<RexOp>,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    match call.op {
        RexOp::Watch {
            after,
            instance,
            wait_seconds,
        } => watch(after, instance, wait_seconds, incoming, watches, cx),
        RexOp::List {} => incoming.respond(list(cx)),
        RexOp::Agents {} => incoming.respond(agents(cx)),
        RexOp::Focus {
            session_id,
            block_id,
            target,
        } => incoming.respond(focus(&call.caller, session_id, block_id, target, cx)),
        RexOp::End { session_id, target } => {
            incoming.respond(end(&call.caller, session_id, target, cx))
        }
        RexOp::MoveTab {
            session_id,
            window_id,
            to_session_id,
            target,
        } => incoming.respond(move_tab(
            &call.caller,
            &session_id,
            &window_id,
            &to_session_id,
            target,
            cx,
        )),
        RexOp::LaunchPreset { device, name } => {
            incoming.respond(launch(&call.caller, &device, &name, cx))
        }
        RexOp::ProposeDevice {
            alias,
            label,
            expected_host_id,
            expected_account,
        } => {
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            propose(
                &call.caller,
                Proposed {
                    alias,
                    expected_account,
                    expected_host_id,
                    label,
                },
                incoming,
                watches,
                cx,
            );
            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            {
                let _ = (
                    alias,
                    label,
                    expected_host_id,
                    expected_account,
                    watches,
                    cx,
                );
                incoming.respond(Response::error(
                    ErrorCode::Unsupported,
                    "Rex observation is disabled",
                ));
            }
        }
        op @ (RexOp::ConnectDevice { .. } | RexOp::DetachDevice { .. }) => {
            device_op(&call.caller, op, incoming, watches, cx)
        }
        RexOp::Doctor { device, probe } => explain(device.as_deref(), probe, incoming, watches, cx),
        RexOp::Attention {
            query,
            target,
            unread,
            history,
            snoozed,
        } => incoming.respond(attention(query, target, unread, history, snoozed, cx)),
        RexOp::Acknowledge { id } => incoming.respond(acknowledge(&id, cx)),
        RexOp::Snooze { id, seconds } => incoming.respond(snooze(&id, seconds, cx)),
        RexOp::Receipt {} => incoming.respond(receipt(cx)),
    }
}

/// The attention inbox the app keeps on disk, so a finished, failed or blocked
/// agent is still found after a restart. No device is contacted, and a launch
/// without an inbox says Rex is off rather than answering an empty one.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn attention(
    query: Option<String>,
    target: Option<String>,
    unread: bool,
    history: bool,
    snoozed: bool,
    cx: &mut App,
) -> Response {
    if crate::rex::attention::Attention::of(cx).is_none() {
        return Response::error(
            ErrorCode::Unsupported,
            "The Rex attention inbox is disabled",
        );
    }
    let filter = crate::rex::attention::Filter {
        query,
        target,
        unread,
        history,
        snoozed,
    };
    let listing = crate::rex::attention::Attention::listing(cx, &filter);
    replied(listing, "The Rex attention inbox cannot be reported")
}

/// Settles one event as read. The answer names the event, and nothing about it
/// reaches the agent.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn acknowledge(id: &str, cx: &mut App) -> Response {
    let receipt = crate::rex::attention::Attention::acknowledge(cx, id);
    settled(receipt)
}

/// Holds one event out of the inbox for `seconds`.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn snooze(id: &str, seconds: u64, cx: &mut App) -> Response {
    let receipt = crate::rex::attention::Attention::snooze(cx, id, seconds);
    settled(receipt)
}

#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn settled(receipt: crate::rex::attention::Receipt) -> Response {
    if receipt.item.is_none() {
        return Response::error(ErrorCode::NotFound, "No Rex attention event has that ID");
    }
    replied(receipt, "The Rex attention event cannot be reported")
}

/// `reply` as a `rex` answer, or the failure that it could not be written.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn replied(reply: impl serde::Serialize, failed: &'static str) -> Response {
    match serde_json::to_value(reply) {
        Ok(reply) => Response::Rex { reply },
        Err(error) => {
            tracing::warn!(%error, "Rex attention reply");
            Response::error(ErrorCode::Failed, failed)
        }
    }
}

/// One connect or detach request for a saved device, on the platforms that
/// hold Rex at all; elsewhere it is refused like every other Rex operation.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn device_op(
    caller: &Caller,
    op: RexOp,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    link::op(caller, op, incoming, watches, cx);
}

/// Windows has no Rex device connection to open or end.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn device_op(
    _caller: &Caller,
    _op: RexOp,
    incoming: socket::Incoming,
    _watches: &mut Watches,
    _cx: &mut App,
) {
    incoming.respond(Response::error(
        ErrorCode::Unsupported,
        "Rex observation is disabled",
    ));
}

/// Windows has no Rex attention inbox, so there is nothing to list.
#[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
fn attention(
    _query: Option<String>,
    _target: Option<String>,
    _unread: bool,
    _history: bool,
    _snoozed: bool,
    _cx: &mut App,
) -> Response {
    Response::error(
        ErrorCode::Unsupported,
        "The Rex attention inbox is disabled",
    )
}

/// Windows has no Rex attention inbox, so no event can be settled.
#[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
fn acknowledge(_id: &str, _cx: &mut App) -> Response {
    Response::error(
        ErrorCode::Unsupported,
        "The Rex attention inbox is disabled",
    )
}

/// Windows has no Rex attention inbox, so no event can be held back.
#[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
fn snooze(_id: &str, _seconds: u64, _cx: &mut App) -> Response {
    Response::error(
        ErrorCode::Unsupported,
        "The Rex attention inbox is disabled",
    )
}

/// What became of the last Rex mutation this app asked a device for, and the
/// step that follows it. Nothing is sent to a device to answer, and a request
/// still out is reported as out rather than as the outcome before it.
/// `rex receipt` answers for the run, not for one window: a run that registered
/// no device has asked nothing of one, and its own ledger says so.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn receipt(cx: &mut App) -> Response {
    if let Some(monitor) = crate::rex::Monitor::try_current(cx) {
        return replied(
            monitor.workspace_receipt(),
            "The Rex receipt cannot be reported",
        );
    }
    if !crate::rex::informed(cx) {
        return Response::error(ErrorCode::Unsupported, "Rex observation is disabled");
    }
    // No device is registered, so the ledger this run asked nothing of answers
    // for it: the runtime's own receipt, never a document written here.
    replied(
        spaceport_rex_runtime::operation::Ledger::default().report(),
        "The Rex receipt cannot be reported",
    )
}

/// Windows has no Rex surface, so no workspace was ever asked for.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn receipt(_cx: &mut App) -> Response {
    Response::error(ErrorCode::Unsupported, "Rex observation is disabled")
}

/// Every connected device's agents in one answer, without any roster or
/// terminal contents. Rex off in this run has nothing to supervise and refuses;
/// Rex on with nothing connected answers the empty fleet, at exit 0.
fn agents(cx: &mut App) -> Response {
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    {
        if crate::rex::informed(cx) {
            return Response::Rex {
                reply: crate::rex::fleet::report(cx),
            };
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
    let _ = cx;
    Response::error(ErrorCode::Unsupported, "Rex observation is disabled")
}

fn focus(
    _caller: &Caller,
    session_id: String,
    block_id: String,
    target: Option<String>,
    _cx: &mut App,
) -> Response {
    let unavailable = || Response::error(ErrorCode::Unsupported, "No interactive Rex terminal");
    #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
    if _cx.has_global::<crate::rex::desktop::Fixture>() {
        // One device holds the preview's panes: a named one must be that device.
        let named_wrong = target.as_deref().is_some_and(|target| {
            crate::rex::Monitor::try_current(_cx)
                .is_none_or(|m| m.device.as_deref() != Some(target))
        });
        if named_wrong {
            return not_found("No Rex device has that target");
        }
        return in_free_window(_caller, _cx, move |host, window, cx| {
            let Some(panes) = &mut host.rex_terminal else {
                return Response::error(ErrorCode::Unsupported, "No interactive Rex terminal");
            };
            let key = (session_id.into(), block_id.into());
            if panes.find(&key).is_none() {
                return not_found("That Rex terminal is not open");
            }
            if !panes.focus(&key, window, cx) {
                return Response::error(ErrorCode::Failed, "That Rex terminal is not live");
            }
            Response::Done {
                message: "Focused Rex terminal".into(),
            }
        });
    }
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    {
        // A device named that the app does not hold is refused by name,
        // whether or not any other device could select a pane locally.
        if let Some(target) = target.as_deref()
            && crate::rex::Monitor::find(Some(target), _cx).is_none()
        {
            return not_found("No Rex device has that target");
        }
        // The preview's surfaces are the ones that can select a pane locally.
        let samples = match target.as_deref() {
            Some(target) => {
                crate::rex::Monitor::find(Some(target), _cx).is_some_and(|m| m.samples_screens())
            }
            None => crate::rex::Monitor::try_current(_cx).is_some_and(|m| m.samples_screens()),
        };
        if samples {
            return in_free_window(_caller, _cx, move |host, window, cx| {
                let key = (session_id.into(), block_id.into());
                let selected = match target.as_deref() {
                    Some(target) => host.preview_rex_device_pane(target, &key, window, cx),
                    None => host.preview_unique_rex_pane(&key, window, cx),
                };
                if !selected {
                    return not_found("No unique matching live Rex pane");
                }
                Response::Done {
                    message: "Selected Rex pane locally".into(),
                }
            });
        }
    }
    let _ = (session_id, block_id, target);
    unavailable()
}

/// End one Rex workspace on the device that owns it, after checking that the
/// device still holds it. A dispatch answers with the in-flight receipt that
/// names the operation it recorded.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn end(caller: &Caller, session_id: String, target: Option<String>, cx: &mut App) -> Response {
    let device = match end_device(target.as_deref(), &session_id, cx) {
        Ok(device) => device,
        Err(response) => return response,
    };
    in_free_window(caller, cx, move |host, window, cx| {
        match host.send_rex_end(device.as_deref(), &session_id, window, cx) {
            Ok(()) => receipt_of(device.as_deref(), cx, "The Rex receipt cannot be reported"),
            Err(error) => Response::error(
                ErrorCode::Failed,
                crate::rex::workspace::end_message(&error),
            ),
        }
    })
}

/// Move one Rex tab to another workspace on the same device, after checking
/// that the device still lists both the tab and the destination. A dispatch
/// answers with the in-flight receipt that names the operation it recorded.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn move_tab(
    caller: &Caller,
    session_id: &str,
    window_id: &str,
    to_session_id: &str,
    target: Option<String>,
    cx: &mut App,
) -> Response {
    let device = match end_device(target.as_deref(), session_id, cx) {
        Ok(device) => device,
        Err(response) => return response,
    };
    let destination = crate::rex::Monitor::find(device.as_deref(), cx)
        .is_some_and(|monitor| monitor.holds_session(to_session_id));
    if !destination {
        return not_found("No Rex workspace has that destination session");
    }
    let session_id = session_id.to_owned();
    let window_id = window_id.to_owned();
    let to_session_id = to_session_id.to_owned();
    in_free_window(caller, cx, move |host, window, cx| {
        match host.move_rex_tab(
            device.as_deref(),
            &session_id,
            &window_id,
            &to_session_id,
            window,
            cx,
        ) {
            Ok(()) => receipt_of(device.as_deref(), cx, "The Rex receipt cannot be reported"),
            // The refusal's own sentence names what the app could not find: a
            // command names IDs, so it has no tab label to put in it.
            Err(error) => Response::error(ErrorCode::Failed, error.to_string()),
        }
    })
}

/// Windows has no Rex surface, so no tab can be moved.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn move_tab(
    _caller: &Caller,
    _session_id: &str,
    _window_id: &str,
    _to_session_id: &str,
    _target: Option<String>,
    _cx: &mut App,
) -> Response {
    Response::error(ErrorCode::Unsupported, "Rex observation is disabled")
}

/// Launch the one workspace a saved preset describes on the device its binding
/// resolved to. The caller refused every preset this client cannot create
/// before asking, so nothing larger than one default shell is asked for here; a
/// device the app does not hold is refused before anything is sent, and a
/// dispatch answers with the in-flight receipt that names the operation.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn launch(caller: &Caller, device: &str, preset: &str, cx: &mut App) -> Response {
    if crate::rex::Monitor::find(Some(device), cx).is_none() {
        return not_found("No Rex device has that target");
    }
    let device = device.to_owned();
    let preset = preset.to_owned();
    in_free_window(caller, cx, move |host, window, cx| {
        match host.launch_rex_preset(Some(&device), &preset, window, cx) {
            Ok(()) => receipt_of(Some(&device), cx, "The Rex receipt cannot be reported"),
            Err(error) => Response::error(
                ErrorCode::Failed,
                crate::rex::presets::launch_message(&error),
            ),
        }
    })
}

/// The receipt the named device reports, or a refusal naming a device the app
/// no longer holds. Both mutations answer with it, so a caller reads the same
/// record either way.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn receipt_of(device: Option<&str>, cx: &App, failed: &'static str) -> Response {
    let Some(receipt) =
        crate::rex::Monitor::find(device, cx).map(crate::rex::Monitor::workspace_receipt)
    else {
        return not_found("No Rex device has that target");
    };
    match serde_json::to_value(receipt) {
        Ok(reply) => Response::Rex { reply },
        Err(error) => {
            tracing::warn!(%error, reason = failed, "Rex receipt");
            Response::error(ErrorCode::Failed, failed)
        }
    }
}

/// The device that owns `session_id`, refusing a named target or session that
/// is gone and an ID two devices share when no target names one.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn end_device(
    target: Option<&str>,
    session_id: &str,
    cx: &App,
) -> Result<Option<String>, Response> {
    if let Some(target) = target {
        let Some(monitor) = crate::rex::Monitor::find(Some(target), cx) else {
            return Err(not_found("No Rex device has that target"));
        };
        if !monitor.holds_session(session_id) {
            return Err(not_found("No Rex workspace has that session"));
        }
        return Ok(Some(target.to_owned()));
    }
    let monitors = crate::rex::Monitor::all(cx);
    let mut matching = monitors
        .iter()
        .filter(|monitor| monitor.holds_session(session_id));
    let Some(first) = matching.next() else {
        return Err(not_found("No Rex workspace has that session"));
    };
    if matching.next().is_some() {
        return Err(not_found("No unique matching Rex workspace"));
    }
    Ok(first
        .device
        .as_ref()
        .map(|device| device.as_str().to_owned()))
}

/// Windows has no Rex surface, so no workspace can be ended.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn end(_caller: &Caller, _session_id: String, _target: Option<String>, _cx: &mut App) -> Response {
    Response::error(ErrorCode::Unsupported, "Rex observation is disabled")
}

/// Windows has no Rex surface, so no preset can be launched.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn launch(_caller: &Caller, _device: &str, _preset: &str, _cx: &mut App) -> Response {
    Response::error(ErrorCode::Unsupported, "Rex observation is disabled")
}

/// Ask the window to show its Add Device confirmation for a verified SSH
/// target, then park until the person answers there or the wait runs out.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn propose(
    caller: &Caller,
    proposed: Proposed,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    propose::serve(caller, proposed, incoming, watches, cx);
}

fn list(_cx: &mut App) -> Response {
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    if let Some(reply) = crate::rex::report(_cx) {
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        if _cx.has_global::<crate::rex::desktop::Fixture>() {
            let mut reply = reply;
            // The private preview accepts exactly one main window.
            reply["selected"] = main_windows(_cx)
                .into_iter()
                .find_map(|handle| {
                    handle
                        .read_with(_cx, |host, cx| {
                            let pane = &host.rex_terminal.as_ref()?.active;
                            Some(serde_json::json!({
                                "session_id":pane.key.0.as_ref(),
                                "block_id":pane.key.1.as_ref(),
                                "state":pane.state(cx)
                            }))
                        })
                        .ok()
                        .flatten()
                })
                .unwrap_or_default();
            return Response::Rex { reply };
        }
        return Response::Rex { reply };
    }
    Response::error(ErrorCode::Unsupported, "Rex observation is disabled")
}

/// `rex doctor`: the report from state the app holds, plus one bounded read of
/// every device that is not connected now when the caller asks for one.
fn explain(
    device: Option<&str>,
    probe: bool,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        explain_here(device, probe, incoming, watches, cx);
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = (device, probe, watches, cx);
        incoming.respond(Response::error(
            ErrorCode::Unsupported,
            "Rex observation is disabled",
        ));
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn explain_here(
    device: Option<&str>,
    probe: bool,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    use crate::control::protocol::rex::DOCTOR_PROBE_WAIT_SECONDS;
    use crate::rex::doctor::{self, Answer};
    use std::{
        sync::{Arc, Mutex},
        time::{Duration, Instant},
    };

    if !crate::rex::informed(cx) {
        return incoming.respond(Response::error(
            ErrorCode::Unsupported,
            "Rex observation is disabled",
        ));
    }
    let doctor = match doctor::diagnose(device, cx) {
        Answer::Report(doctor) => doctor,
        Answer::Unknown => {
            return incoming.respond(not_found(
                "No saved Rex device matches that name; `spaceport rex doctor` lists them",
            ));
        }
    };
    if !probe || doctor.jobs().is_empty() {
        return incoming.respond(Response::RexDoctor {
            reply: doctor.finish(),
        });
    }
    let jobs = doctor.jobs().to_vec();
    let progress = Arc::new(Mutex::new(Progress::default()));
    // Dropping this owner cancels a setup still opening; the watchdog closes
    // both channels of one that already opened.
    let cancel = Arc::new(());
    let pending = Arc::downgrade(&cancel);
    let shared = progress.clone();
    cx.background_spawn(async move {
        for job in jobs {
            if pending.strong_count() == 0 {
                break;
            }
            let outcome = doctor::probe(&job, pending.clone());
            if let Ok(mut progress) = shared.lock() {
                progress.record(job.index, outcome);
            }
        }
        if let Ok(mut progress) = shared.lock() {
            progress.finished = true;
        }
    })
    .detach();
    let deadline = Instant::now() + Duration::from_secs(DOCTOR_PROBE_WAIT_SECONDS);
    let mut report = Some(doctor);
    watches.add(
        incoming,
        Duration::from_secs(DOCTOR_PROBE_WAIT_SECONDS + 5),
        move |_cx| {
            let _alive = &cancel;
            // A probe task holds this only long enough to push one finding.
            let reached = {
                let mut progress = progress.try_lock().ok()?;
                if !progress.finished && Instant::now() < deadline {
                    return None;
                }
                std::mem::take(&mut progress.results)
            };
            let mut doctor = report.take()?;
            for (index, outcome) in reached {
                doctor.record(index, outcome);
            }
            doctor.timeout();
            Some(Response::RexDoctor {
                reply: doctor.finish(),
            })
        },
        Response::error(
            ErrorCode::Timeout,
            "The Rex probe could not be answered in time",
        ),
        cx,
    );
}

/// The probe tasks write here; the parked request reads it on its own tick.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[derive(Default)]
struct Progress {
    finished: bool,
    results: Vec<(usize, crate::rex::doctor::ProbeOutcome)>,
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
impl Progress {
    fn record(&mut self, index: usize, outcome: crate::rex::doctor::ProbeOutcome) {
        self.results.push((index, outcome));
    }
}

/// The revision the app last handed a watch reader, and the fleet that
/// revision described. A reader that names an older one is behind, and one
/// that names a newer one or another run's number is told it cannot resume.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
#[derive(Default)]
struct Ticker {
    revision: u64,
    observed: Option<String>,
}

#[cfg(any(target_os = "macos", target_os = "linux", test))]
impl Global for Ticker {}

/// Parks a reader until the fleet differs from the revision it names, or
/// `wait_seconds` runs out. The answer carries the whole fleet and the
/// cursor to resume after, so a reader that fell behind misses no row. Only a
/// run with Rex off refuses: a fleet with no device still parses, and a reader
/// with no cursor is answered by the first wake.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn watch(
    after: Option<u64>,
    instance: Option<u64>,
    wait_seconds: u64,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    if !crate::rex::informed(cx) {
        incoming.respond(Response::error(
            ErrorCode::Unsupported,
            "Rex observation is disabled",
        ));
        return;
    }
    let discontinuity = resume(after, instance, cx);
    // A cursor this run cannot continue is answered at once: waiting for a
    // change would hide that the fleet the reader has is not this one.
    let (expired, _) = next_fleet(after, discontinuity, cx);
    watches.add(
        incoming,
        Duration::from_secs(wait_seconds),
        move |cx| {
            let (reply, due) = next_fleet(after, discontinuity, cx);
            due.then_some(reply)
        },
        expired,
        cx,
    );
}

/// Windows has no Rex observation, so there is nothing to watch.
#[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
fn watch(
    _after: Option<u64>,
    _instance: Option<u64>,
    _wait_seconds: u64,
    incoming: socket::Incoming,
    _watches: &mut Watches,
    _cx: &mut App,
) {
    incoming.respond(Response::error(
        ErrorCode::Unsupported,
        "Rex observation is disabled",
    ));
}

/// Why the cursor a reader named cannot be continued: another app run answers
/// now, or the revision is ahead of anything this run handed out.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn resume(after: Option<u64>, instance: Option<u64>, cx: &App) -> Option<Discontinuity> {
    let revision = cx
        .try_global::<Ticker>()
        .map_or(0, |ticker| ticker.revision);
    match (after, instance) {
        (None, _) => None,
        (Some(_), Some(theirs)) if theirs != super::instance() => Some(Discontinuity::AppRestarted),
        (Some(after), _) if after > revision => Some(Discontinuity::UnknownRevision),
        (Some(_), _) => None,
    }
}

/// The fleet as the app holds it, its revision, and whether a reader naming
/// `after` is due an answer now.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn next_fleet(
    after: Option<u64>,
    discontinuity: Option<Discontinuity>,
    cx: &mut App,
) -> (Response, bool) {
    let fleet = crate::rex::fleet::fleet(cx);
    let mut ticker = std::mem::take(cx.default_global::<Ticker>());
    let observed = serde_json::to_string(&fleet).unwrap_or_default();
    if ticker.observed.as_deref() != Some(observed.as_str()) {
        ticker.revision += 1;
        ticker.observed = Some(observed);
    }
    let revision = ticker.revision;
    *cx.global_mut::<Ticker>() = ticker;
    let due = discontinuity.is_some() || after.is_none_or(|after| revision > after);
    (reply(fleet, revision, discontinuity), due)
}

/// One fleet answer, resumed at `revision` of this run.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn reply(fleet: Fleet, revision: u64, discontinuity: Option<Discontinuity>) -> Response {
    let cursor = Cursor {
        instance: Some(instance()),
        seq: revision,
    };
    Response::Rex {
        reply: serde_json::to_value(Document::watch(fleet, cursor, discontinuity))
            .unwrap_or_default(),
    }
}
