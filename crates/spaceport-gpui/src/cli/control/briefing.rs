//! `briefing`: one session the window's reading lists, its status or its
//! terminal.
use super::{Args, BriefingOp, CliError, ControlCommand, unknown};

pub(super) const BRIEFING_USAGE: &str = "spaceport briefing status PANE\n    What this window's Briefing reading says about the session listed for\n    PANE: its label, how long ago the reading was taken, how much arrived\n    after its review marker, and which stretches of the interval are unknown.\n    It reports no prompt, terminal cell, path or draft, and marks nothing\n    reviewed. Exits 8 while Briefing is off (`agent_entry = existing`), 5 when\n    the window's reading lists no such session, and 1 when it lists one twice.\nspaceport briefing open PANE\n    Open the terminal of the session listed for that Herdr pane of the host\n    the window shows, by focusing that same pane. The host and daemon boot\n    come from the window's own reading, so the pane is the whole target and no\n    focused pane stands in for it. Nothing is spawned, and no input is sent.\n    Exits 5 when the window has not read the host yet, its reading lists no\n    such session, or that session is no longer where the reading named it, and\n    1 when the reading lists the pane twice or the window cannot ask its host.";

pub(super) fn briefing(args: &mut Args) -> Result<ControlCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::MissingArgument {
            command: "briefing",
            what: "status|open",
        });
    };
    match verb.to_str() {
        Some("status") => Ok(ControlCommand::Briefing(BriefingOp::Status {
            pane_id: pane(args.required_text("PANE")?)?,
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
