// ABOUTME: Report the app's cached Rex roster and current selection without connecting.
// ABOUTME: Explain one device from that state, and read it again only for a bounded probe.
use super::*;
use crate::control::protocol::{Call, RexOp};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use gpui::AppContext as _;

pub(super) fn serve(
    call: Call<RexOp>,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    match call.op {
        RexOp::List {} => incoming.respond(list(cx)),
        RexOp::Agents {} => incoming.respond(agents(cx)),
        RexOp::Focus {
            session_id,
            block_id,
            target,
        } => incoming.respond(focus(&call.caller, session_id, block_id, target, cx)),
        RexOp::Doctor { device, probe } => explain(device.as_deref(), probe, incoming, watches, cx),
    }
}

/// Every connected device's agents in one answer, without any roster or
/// terminal contents. A window with no Rex surface at all has nothing to
/// supervise, and says Rex is off rather than answering an empty fleet.
fn agents(cx: &mut App) -> Response {
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    {
        if crate::rex::Monitor::all(cx).is_empty() {
            return Response::error(ErrorCode::Unsupported, "Rex observation is disabled");
        }
        Response::Rex {
            reply: crate::rex::fleet::report(cx),
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
    {
        let _ = cx;
        Response::error(ErrorCode::Unsupported, "Rex observation is disabled")
    }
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
            _cx.try_global::<crate::rex::Monitor>()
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
        // The preview's surfaces are the ones that can select a pane locally.
        let samples = match target.as_deref() {
            Some(target) => {
                crate::rex::Monitor::find(Some(target), _cx).is_some_and(|m| m.samples_screens())
            }
            None => _cx
                .try_global::<crate::rex::Monitor>()
                .is_some_and(|m| m.samples_screens()),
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
