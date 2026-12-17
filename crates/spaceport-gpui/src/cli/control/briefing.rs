//! `briefing`: one session the window's reading lists — its status, its
//! terminal, or the mark of what was read.
use super::{Args, BriefingOp, CliError, ControlCommand, unknown};
use spaceport_client::briefing_history::Marker;
use std::str::FromStr;

pub(super) const BRIEFING_USAGE: &str = "spaceport briefing status PANE\n    What this window's Briefing reading says about the session listed for\n    PANE: its label, how long ago the reading was taken, how much arrived\n    after its review marker, and which stretches of the interval are unknown.\n    It reports no prompt, terminal cell, path or draft, and marks nothing\n    reviewed. Exits 8 while Briefing is off (`agent_entry = existing`), 5 when\n    the window's reading lists no such session, and 1 when it lists one twice.\nspaceport briefing open PANE\n    Open the terminal of the session listed for that Herdr pane of the host\n    the window shows, by focusing that same pane. The host and daemon boot\n    come from the window's own reading, so the pane is the whole target and no\n    focused pane stands in for it. Nothing is spawned, and no input is sent.\n    Exits 5 when the window has not read the host yet, its reading lists no\n    such session, or that session is no longer where the reading named it, and\n    1 when the reading lists the pane twice or the window cannot ask its host.\nspaceport briefing mark PANE --through BOUNDARY\n    Mark that session reviewed through BOUNDARY, the `through` a status answer\n    printed, so exactly what that answer counted is read and a change that\n    arrived since stays unread. Nothing is sent or focused. Marking one\n    interval twice moves nothing. A BOUNDARY from another window, connection\n    or app run, or later than anything this window observed, is refused and\n    moves nothing.";

pub(super) fn briefing(args: &mut Args) -> Result<ControlCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::MissingArgument {
            command: "briefing",
            what: "status|open|mark",
        });
    };
    match verb.to_str() {
        Some("status") => Ok(ControlCommand::Briefing(BriefingOp::Status {
            pane_id: pane(args.required_text("PANE")?)?,
        })),
        Some("mark") => Ok(ControlCommand::Briefing(BriefingOp::Mark {
            pane_id: pane(args.required_text("PANE")?)?,
            through: boundary(args)?,
        })),
        Some("open") => Ok(ControlCommand::Briefing(BriefingOp::Open {
            pane_id: pane(args.required_text("PANE")?)?,
        })),
        _ => Err(unknown("briefing", verb)),
    }
}

/// `pane`, which must name something: an empty id names no session, and no row
/// of any reading is one.
fn pane(pane: String) -> Result<String, CliError> {
    if pane.is_empty() {
        return Err(CliError::InvalidValue("PANE"));
    }
    Ok(pane)
}

/// `--through`, the boundary a mark reaches. It is required, because the newest
/// fact the window holds is not what its caller read: a mark names the place it
/// was shown and never wherever the record has got to since.
///
/// The text must be a position this client writes, so text that names none is
/// refused here as an argument rather than sent for the app to refuse.
fn boundary(args: &mut Args) -> Result<String, CliError> {
    let Some(through) = args.text_option("--through")? else {
        return Err(CliError::MissingArgument {
            command: "briefing",
            what: "BOUNDARY (--through)",
        });
    };
    if Marker::from_str(&through).is_err() {
        return Err(CliError::InvalidValue("--through"));
    }
    Ok(through)
}
