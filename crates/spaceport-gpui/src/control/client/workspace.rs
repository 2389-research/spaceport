//! `workspace`: the row moves Herdr's own CLI has no command for.
use super::{Context, Output, unexpected};
use crate::control::protocol::{Request, Response, workspace::WorkspaceOp};

/// Prints what `spaceport workspace move` answers, which says whether the
/// reorder left the window.
pub(super) fn workspace(op: WorkspaceOp, context: &Context) -> crate::Result<Output> {
    match context.call(Request::Workspace, op)? {
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}
