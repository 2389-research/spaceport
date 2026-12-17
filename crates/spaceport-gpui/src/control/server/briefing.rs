// ABOUTME: Answers `briefing status` from the reading the window's host published.
// ABOUTME: Reports a label, an age, an unread count and gaps, and no private text.
//! `briefing status`: what this window's Briefing reading says about one pane.
//!
//! The reading is the endpoint of the host the window shows
//! ([`SpaceportWindow::selected_endpoint`]), so the answer is about the session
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
#[cfg(test)]
mod tests;

use super::{Watches, in_window, not_found, socket};
use crate::{
    SpaceportWindow,
    briefing::status::Refusal,
    config::AgentEntry,
    control::protocol::{
        Call, ErrorCode, Response,
        briefing::{BriefingOp, BriefingStatus, Reply},
    },
};
use gpui::App;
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
