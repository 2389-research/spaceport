//! `observe`: what this app has read of the sessions its hosts list, read-only.
use super::{Args, CliError, ControlCommand, ObserveOp, Target, unknown};
use spaceport_client::protocol::AgentStatus;
use spaceport_control_protocol::protocol::observe::{DEFAULT_PAGE, MAX_OFFSET, MAX_PAGE};

pub(super) const OBSERVE_USAGE: &str = "spaceport observe sessions [--status STATUS] [--limit N] [--offset N]\n    The sessions this app has read across every window and every connected\n    host: each one's opaque target, its host, its workspace and tab, the agent\n    the daemon reports in that pane, and that agent's status. One page holds at\n    most 64 rows; a host the app could not read, and a window showing no Herdr\n    1 host, say so instead of leaving it out. Nothing is connected, focused,\n    typed into or changed, and an empty page states which hosts it could not\n    read.\n    STATUS keeps only rows whose daemon reported it: idle, working, blocked,\n    done or unknown.\nspaceport observe agents [--status STATUS] [--limit N] [--offset N]\n    See the latest status or sequence change, group and idle evidence.\n    Includes folded groups. Omits host names, titles and pane IDs.\n    Use --json for timestamps, snapshot revisions and restored idle history.\nspaceport observe show TARGET\n    One session, by the target a page printed. A target is this app run's own\n    word for one row, so one from an earlier run, another window or before a\n    daemon restarted names no session and exits 5. Nothing is read from the\n    host again: the answer is the row the app already holds.";

pub(super) fn observe(args: &mut Args) -> Result<ControlCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::MissingArgument {
            command: "observe",
            what: "sessions|agents|show",
        });
    };
    match verb.to_str() {
        Some(command @ ("sessions" | "agents")) => {
            let offset = args.number("--offset", 0..=MAX_OFFSET)?.unwrap_or(0);
            let limit = args
                .number("--limit", 1..=MAX_PAGE)?
                .unwrap_or(DEFAULT_PAGE);
            let status = args
                .text_option("--status")?
                .map(|status| named(&status))
                .transpose()?;
            Ok(ControlCommand::Observe(if command == "agents" {
                ObserveOp::Agents {
                    offset,
                    limit,
                    status,
                }
            } else {
                ObserveOp::Sessions {
                    offset,
                    limit,
                    status,
                }
            }))
        }
        Some("show") => Ok(ControlCommand::Observe(ObserveOp::Show {
            target: target(&args.required_text("TARGET")?)?,
        })),
        _ => Err(unknown("observe", verb)),
    }
}

/// A status a person names on the command line, as the wire spells it.
fn named(text: &str) -> Result<AgentStatus, CliError> {
    match text {
        "idle" => Ok(AgentStatus::Idle),
        "working" => Ok(AgentStatus::Working),
        "blocked" => Ok(AgentStatus::Blocked),
        "done" => Ok(AgentStatus::Done),
        "unknown" => Ok(AgentStatus::Unknown),
        _ => Err(CliError::InvalidValue(
            "--status idle|working|blocked|done|unknown",
        )),
    }
}

/// A target as this app issues one, refused here when the text could name none:
/// sending it would walk every window for an answer that cannot exist.
fn target(text: &str) -> Result<Target, CliError> {
    Target::checked(text).map_err(|_| CliError::InvalidValue("TARGET"))
}
