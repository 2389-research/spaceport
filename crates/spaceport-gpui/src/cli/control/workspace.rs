//! `workspace`: the row moves Herdr's own CLI has no command for.
use super::{Args, CliError, WorkspaceOp, unknown};

pub(super) const WORKSPACE_USAGE: &str = "spaceport workspace move up|down\n    Move the selected workspace one row up or down its sidebar list, as\n    dragging its row does. A row already at that end stays where it is.\n    Herdr's CLI has no reorder: the daemon owns the order and the sidebar\n    follows it. `spaceport run move_workspace_up` asks the same.";

pub(super) fn workspace(args: &mut Args) -> Result<WorkspaceOp, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::InvalidValue("move"));
    };
    if verb != "move" {
        return Err(unknown("workspace", verb));
    }
    let Some(direction) = args.verb() else {
        return Err(CliError::InvalidValue("up|down"));
    };
    Ok(match direction.to_str() {
        Some("up") => WorkspaceOp::MoveUp,
        Some("down") => WorkspaceOp::MoveDown,
        _ => return Err(CliError::InvalidValue("up|down")),
    })
}
