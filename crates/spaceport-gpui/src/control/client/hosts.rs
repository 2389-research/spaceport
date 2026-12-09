//! `host`, `ports`, and `usage`.
mod text;

pub(super) use text::bytes;

#[cfg(test)]
mod tests;

use super::{Context, Output, unexpected};
use crate::control::protocol::{
    Request, Response,
    hosts::{HostOp, Reply},
};
use serde_json::json;

/// Prints what `spaceport host` answers.
pub(super) fn host(op: HostOp, context: &Context) -> crate::Result<Output> {
    match context.call(Request::Host, op)? {
        Response::Done { message } => Ok(Output::message(message)),
        Response::Host {
            reply: Reply::Hosts { hosts },
        } => Output::data(text::hosts(&hosts), &hosts),
        Response::Host {
            reply: Reply::Load { hosts, note },
        } => {
            // The wire reply omits an absent note; the JSON output follows it
            // rather than emitting a null the sibling commands never show.
            let mut data = serde_json::Map::new();
            data.insert("hosts".into(), json!(hosts));
            if let Some(note) = note.as_deref() {
                data.insert("note".into(), json!(note));
            }
            Output::data(text::loads(&hosts, note.as_deref()), &json!(data))
        }
        response => Err(unexpected(response)),
    }
}

/// Prints what `spaceport ports` answers. Its operations are the host
/// family's too, so the word the user typed picks the printing.
pub(super) fn ports(op: HostOp, context: &Context) -> crate::Result<Output> {
    match context.call(Request::Host, op)? {
        Response::Done { message } => Ok(Output::message(message)),
        Response::Host {
            reply: Reply::Ports(ports),
        } => {
            let empty = ports.listening.is_empty() && ports.forwards.is_empty();
            let output = Output::data(text::ports(&ports), &ports)?;
            Ok(if empty { output.nothing() } else { output })
        }
        response => Err(unexpected(response)),
    }
}
