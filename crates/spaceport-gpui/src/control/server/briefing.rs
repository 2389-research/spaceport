// ABOUTME: Answers a Briefing row from the reading the window's host published.
// ABOUTME: Reports its status, or focuses its exact pane, and never a substitute.
//! `briefing status` and `briefing open`: what this window's Briefing reading
//! says about one pane, and the one terminal that pane may open.
//!
//! The reading is the endpoint of the host the window shows
//! ([`SpaceportWindow::selected_endpoint`]), so an answer is about the session
//! that host lists for the pane the caller named, never about another tab's
//! session of the same pane id. The status itself is the window's own
//! ([`Endpoint::briefing_status`](crate::endpoint::Endpoint::briefing_status)),
//! so what a caller is told and what the roster draws cannot disagree about one
//! session.
//!
//! An answer carries a label, an age, an unread count and the reasons a stretch
//! of the interval is unknown. It never carries a prompt, a terminal cell, a
//! path, a draft or a key: the status has nowhere to put them, and this module
//! adds only the pane the caller itself named. Nothing here sends, focuses,
//! attaches to a terminal, marks anything reviewed or replays a command.
//!
//! # Opening a pane
//!
//! A pane id names a session only inside one daemon boot on one host, so the
//! window's reading supplies the host and the boot, and the client's resolver
//! decides the row against the snapshot the window shows
//! ([`Endpoint::briefing_pane_to_open`](crate::endpoint::Endpoint::briefing_pane_to_open)).
//! An accepted pane then goes through the navigation the window already uses for
//! a sidebar row ([`SpaceportWindow::navigate_endpoint`]): Herdr's own CLI has no
//! command for this because only this client knows which session its Briefing
//! list showed. Nothing here spawns a pane, starts a session, creates a second
//! terminal, attaches to one or sends input, and a refusal sends no focus
//! request at all, so a pane the reading lost and a pane two readings of it name
//! leave the window exactly as it was.
//!
//! # The refusals
//!
//! - Briefing off in this window's own setting ([`Refusal::Disabled`]) exits 8
//!   as `unsupported`, because there is no reading to report and none is
//!   inferred from a list the window is not using.
//! - No reading yet, records kept from another connection, and a reading that
//!   does not list the pane ([`Refusal::Absent`], [`Refusal::Detached`],
//!   [`Refusal::Stale`]) exit 5 as `not_found`: the window answers for the
//!   reading it holds and never for a substitute row.
//! - A reading that lists the pane twice ([`Refusal::Ambiguous`]) exits 1 as
//!   `ambiguous`: two readings of one session identify no single one of them,
//!   and this command chooses neither.
//! - Opening refuses in the same terms: no reading yet, no live snapshot of the
//!   host to verify the row against, a reading that does not list the pane, and
//!   a row whose daemon boot or place the snapshot no longer holds
//!   ([`OpenRefusal::Unread`], [`OpenRefusal::Unverified`],
//!   [`OpenRefusal::Unlisted`], [`OpenRefusal::Elsewhere`],
//!   [`OpenRefusal::Missing`]) exit 5, a reading that lists the pane twice
//!   ([`OpenRefusal::Ambiguous`]) exits 1 as `ambiguous`, and a snapshot that
//!   contradicts itself ([`OpenRefusal::Context`]) exits 1 as `failed`. A window
//!   with no connection to ask exits 1 as `failed` and says so.
#[cfg(test)]
mod tests;

use super::{Watches, in_free_window, in_window, not_found, socket};
use crate::{
    SpaceportWindow,
    briefing::{open::Refusal as OpenRefusal, status::Refusal},
    config::AgentEntry,
    control::protocol::{
        Call, ErrorCode, Response,
        briefing::{BriefingOp, BriefingStatus, Reply},
    },
    navigation::NavigationTarget,
};
use gpui::{App, Context};
use spaceport_client::{
    agent_idle::now_ms,
    briefing_attention::Attention,
    briefing_catchup::Unknown,
    briefing_status::{Age, Status},
};

pub(super) fn serve(
    call: Call<BriefingOp>,
    incoming: socket::Incoming,
    _: &mut Watches,
    cx: &mut App,
) {
    let Call { caller, op } = call;
    let response = match op {
        BriefingOp::Status { pane_id } => {
            in_window(&caller, cx, |view, _, _| answer(view, &pane_id))
        }
        BriefingOp::Open { pane_id } => {
            in_free_window(&caller, cx, |view, _, cx| open(view, &pane_id, cx))
        }
    };
    incoming.respond(response);
}

/// The status of `pane` in this window's reading, or why it reports none.
fn answer(view: &SpaceportWindow, pane: &str) -> Response {
    let Some(endpoint) = view.endpoints.get(view.selected_endpoint) else {
        return not_found("This window shows no host");
    };
    let enabled = view.config.agent_entry == AgentEntry::Briefing;
    match endpoint.briefing_status(enabled, pane, now_ms()) {
        Ok(status) => Response::Briefing {
            reply: Reply::Status {
                pane_id: pane.to_owned(),
                status: reported(&status),
            },
        },
        Err(refusal) => refused(pane, refusal),
    }
}

/// Focuses `pane` in this window's reading, or says why no request was sent.
fn open(view: &mut SpaceportWindow, pane: &str, cx: &mut Context<SpaceportWindow>) -> Response {
    let Some(endpoint) = view.endpoints.get(view.selected_endpoint) else {
        return not_found("This window shows no host");
    };
    let target = match endpoint.briefing_pane_to_open(pane) {
        Ok(target) => target,
        Err(refusal) => return open_refused(pane, refusal),
    };
    if endpoint.connection.handle.is_none() {
        return Response::error(
            ErrorCode::Failed,
            format!("This window has no connected host to focus pane {target} on"),
        );
    }
    let endpoint_id = endpoint.id.clone();
    // The window's own navigation, as a sidebar row uses it: it selects the
    // host, leaves a Core group showing another one, and queues exactly one
    // pane focus, or holds it until the window stops activating a terminal.
    if !view.navigate_endpoint(&endpoint_id, NavigationTarget::Pane(&target), cx) {
        return Response::error(
            ErrorCode::Failed,
            format!("This window could not ask the host to focus pane {target}"),
        );
    }
    Response::Briefing {
        reply: Reply::Open { pane_id: target },
    }
}

/// `status` as a caller outside this window reads it.
fn reported(status: &Status) -> BriefingStatus {
    BriefingStatus {
        label: label(status.label()).to_owned(),
        unread: status.unread(),
        age_ms: match status.age() {
            Age::Elapsed { ms } => Some(ms),
            Age::Unstated => None,
        },
        gaps: status
            .gaps()
            .iter()
            .map(|gap| named(*gap).to_owned())
            .collect(),
    }
}

/// Why this window reports no status for `pane`, as the caller is told.
fn refused(pane: &str, refusal: Refusal) -> Response {
    match refusal {
        Refusal::Disabled => Response::error(
            ErrorCode::Unsupported,
            "Briefing is off in this window; `spaceport config set agent_entry briefing` asks for it",
        ),
        Refusal::Absent => {
            not_found("This window has not read the Briefing of the host it shows yet")
        }
        Refusal::Detached => not_found(
            "This window's Briefing reading is another connection's; ask again once it has read this one",
        ),
        Refusal::Stale => not_found(format!(
            "This window's Briefing reading does not list pane {pane}"
        )),
        Refusal::Ambiguous => Response::error(
            ErrorCode::Ambiguous,
            format!("This window's Briefing reading lists pane {pane} more than once"),
        ),
    }
}

/// Why this window asked its host for no pane, as the caller is told.
fn open_refused(pane: &str, refusal: OpenRefusal) -> Response {
    match refusal {
        OpenRefusal::Unread => {
            not_found("This window has not read the Briefing of the host it shows yet")
        }
        OpenRefusal::Unverified => not_found(format!(
            "This window shows no live reading of that host, so nothing verifies pane {pane}"
        )),
        OpenRefusal::Elsewhere => not_found(format!(
            "Pane {pane} is no longer where this window's reading named it: the daemon may have restarted, so ask again once it has read this one"
        )),
        OpenRefusal::Missing(_) => not_found(format!(
            "This window's reading of the host it shows no longer holds pane {pane}"
        )),
        OpenRefusal::Unlisted => not_found(format!(
            "This window's Briefing reading does not list pane {pane}"
        )),
        OpenRefusal::Ambiguous => Response::error(
            ErrorCode::Ambiguous,
            format!("This window's Briefing reading lists pane {pane} more than once"),
        ),
        OpenRefusal::Context => Response::error(
            ErrorCode::Failed,
            format!("This window's reading of the host it shows does not place pane {pane} once"),
        ),
    }
}

/// What `attention` is called on the wire.
fn label(attention: Attention) -> &'static str {
    match attention {
        Attention::Working => "working",
        Attention::Waiting => "waiting",
        Attention::Finished => "finished",
        Attention::Idle => "idle",
        Attention::Failed => "failed",
        Attention::Unknown => "unknown",
        Attention::Offline => "offline",
        Attention::Absent => "absent",
    }
}

/// What `gap` is called on the wire.
fn named(gap: Unknown) -> &'static str {
    match gap {
        Unknown::NoRecord => "no_record",
        Unknown::Replaced => "replaced",
        Unknown::Lost => "lost",
        Unknown::NoAnswer => "no_answer",
        Unknown::Unrecorded => "unrecorded",
    }
}
