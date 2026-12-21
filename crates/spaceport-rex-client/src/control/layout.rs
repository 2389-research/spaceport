// ABOUTME: End one Rex workspace on a verified connection without replaying a lost request.
// ABOUTME: Treat a lost, cut or not-found reply as unknown and leave the outcome to a fresh roster read.
use super::{Control, Error, Reply, Result};
use crate::device::Channel;
use serde_json::json;
use std::time::Duration;

impl Reply {
    /// A correlated response to `session.destroy` confirms the request however
    /// its body is shaped: a refusal arrives as an error, not a payload.
    pub(super) fn ended_session(&self) -> Result<()> {
        Ok(())
    }
}

/// Use a fresh stream on a blocking worker. Check cancellation after verifying
/// the peer. A lost or invalid reply leaves the outcome unknown. Never replay
/// the request.
pub fn end_session(
    stream: impl Into<Channel>,
    pin: &[u8],
    session_id: &str,
    cancelled: impl FnOnce() -> bool,
) -> Result<()> {
    if !crate::valid_id(session_id) {
        return Err(Error::Invalid.into());
    }
    let payload = json!({"session_id": session_id});
    let stream = stream.into();
    let timeout = Some(Duration::from_secs(4));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    let mut control = Control::open_at(stream, &super::Pin::decode(pin)?.endpoint)?;
    control.authenticate(pin)?;
    if cancelled() {
        return Err(Error::Cancelled.into());
    }
    submit(&mut control, payload)
}

pub(super) fn submit<S: std::io::Read + std::io::Write>(
    control: &mut Control<S>,
    payload: serde_json::Value,
) -> Result<()> {
    let reply = control
        .call("session.destroy", payload)
        .map_err(|error| match error {
            // A refusal says the end did not happen. A gone target is settled
            // from a fresh roster by the caller, like a lost reply, so the
            // direct reply and reconcile never disagree about the same state.
            crate::Error::Control(Error::Denied | Error::Refused(_)) => error,
            _ => Error::EndUnknown(Box::new(error)).into(),
        })?;
    // A close failure cannot undo a confirmed end.
    let _ = control.socket.close(None);
    reply.ended_session()
}
