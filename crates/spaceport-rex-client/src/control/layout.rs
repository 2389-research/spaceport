// ABOUTME: Attach to one Rex workspace on a verified connection, then end it without replaying a lost request.
// ABOUTME: Move one tab to another workspace the same way, and treat a lost, cut or not-found reply as unknown.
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

    /// A correlated response to `session.transfer_window` confirms the move
    /// for the same reason: Rex answers it with the destination's view, and a
    /// refusal arrives as an error, not a payload.
    pub(super) fn moved_window(&self) -> Result<()> {
        Ok(())
    }
}

/// Use a fresh stream on a blocking worker. Rex ends a session only for a
/// client attached to it, so join it first. Other clients see that client, so
/// check cancellation before joining and again before ending. A failed attach
/// ends nothing. A lost or invalid reply to the end leaves the outcome unknown.
/// Never replay the request.
pub fn end_session(
    stream: impl Into<Channel>,
    pin: &[u8],
    session_id: &str,
    cancelled: impl Fn() -> bool,
) -> Result<()> {
    let mut control = end_on(stream.into(), pin, session_id, None, cancelled)?;
    // A close failure cannot undo a confirmed end.
    let _ = control.socket.close(None);
    Ok(())
}

/// End `session_id` and give back the connection that ended it, asking Rex to
/// `hold` the session when a field for that is named. A failure closes it.
pub(super) fn end_on(
    stream: Channel,
    pin: &[u8],
    session_id: &str,
    hold: Option<(&'static str, serde_json::Value)>,
    cancelled: impl Fn() -> bool,
) -> Result<Control<Channel>> {
    if !crate::valid_id(session_id) {
        return Err(Error::Invalid.into());
    }
    let timeout = Some(Duration::from_secs(4));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    let mut control = Control::open_at(stream, &super::Pin::decode(pin)?.endpoint)?;
    control.authenticate(pin)?;
    if cancelled() {
        return Err(Error::Cancelled.into());
    }
    let target = json!({"session_id": session_id});
    let ended = attach(&mut control, session_id, &target).and_then(|()| {
        if cancelled() {
            return Err(Error::Cancelled.into());
        }
        let mut payload = target.clone();
        if let Some((field, value)) = hold {
            payload[field] = value;
        }
        submit(&mut control, payload)
    });
    if let Err(error) = ended {
        // A dropped SSH pipe can leave a lost client in the session, and an
        // attach with an invalid reply may still have joined it. Nothing is
        // sent after a lost reply: the pending request refuses the call.
        let _ = control.call("session.detach", target);
        let _ = control.socket.close(None);
        return Err(error);
    }
    Ok(control)
}

fn attach<S: std::io::Read + std::io::Write>(
    control: &mut Control<S>,
    session_id: &str,
    target: &serde_json::Value,
) -> Result<()> {
    let reply = control
        .call("session.attach", target.clone())
        .map_err(|error| match error {
            // The target may already be gone, which a fresh roster settles.
            crate::Error::Control(Error::Moving) => Error::EndUnknown(Box::new(error)).into(),
            _ => error,
        })?;
    let attached: serde_json::Value = reply.decode()?;
    if attached["view"]["session_id"] != session_id {
        return Err(crate::Error::Identity);
    }
    // The end needs only event order, not what the session reports meanwhile.
    control.inbox.discard_observations();
    Ok(())
}

fn submit<S: std::io::Read + std::io::Write>(
    control: &mut Control<S>,
    payload: serde_json::Value,
) -> Result<()> {
    let reply = control.call("session.destroy", payload);
    // A request still pending has no answer, whatever closed the connection.
    let unanswered = control.inbox.pending;
    let reply = reply.map_err(|error| match error {
        // A refusal says the end did not happen. A gone target is settled
        // from a fresh roster by the caller, like a lost reply, so the
        // direct reply and reconcile never disagree about the same state.
        crate::Error::Control(Error::Denied | Error::Refused(_)) if !unanswered => error,
        _ => Error::EndUnknown(Box::new(error)).into(),
    })?;
    reply.ended_session()
}

/// Move one tab to another workspace on the same device, on a fresh stream on
/// a blocking worker. The probe calls `session.transfer_window` on a control
/// connection that never attached, so nothing is joined first: only the two
/// workspaces and the tab are sent, and nobody else sees this connection. A
/// lost or invalid reply leaves the outcome unknown, and the request is never
/// sent again.
pub fn transfer_window(
    stream: impl Into<Channel>,
    pin: &[u8],
    session_id: &str,
    window_id: &str,
    to_session_id: &str,
    cancelled: impl Fn() -> bool,
) -> Result<()> {
    if !crate::valid_id(session_id)
        || !crate::valid_id(window_id)
        || !crate::valid_id(to_session_id)
    {
        return Err(Error::Invalid.into());
    }
    let stream = stream.into();
    let timeout = Some(Duration::from_secs(4));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    let mut control = Control::open_at(stream, &super::Pin::decode(pin)?.endpoint)?;
    control.authenticate(pin)?;
    if cancelled() {
        return Err(Error::Cancelled.into());
    }
    let payload = json!({
        "session_id": session_id,
        "to_session_id": to_session_id,
        "window_id": window_id,
    });
    let moved = submit_move(&mut control, payload);
    // A close failure cannot undo a confirmed move.
    let _ = control.socket.close(None);
    moved
}

fn submit_move<S: std::io::Read + std::io::Write>(
    control: &mut Control<S>,
    payload: serde_json::Value,
) -> Result<()> {
    let reply = control.call("session.transfer_window", payload);
    // A request still pending has no answer, whatever closed the connection.
    let unanswered = control.inbox.pending;
    let reply = reply.map_err(|error| match error {
        // Rex answered and refused the move: the destination is full, or it
        // will not take this tab, and the tab has not left its workspace. A
        // destination or tab the server no longer has is settled from a
        // fresh roster, like a lost reply, so a direct answer and the read
        // that follows it never disagree.
        crate::Error::Control(Error::Denied | Error::Refused(_)) if !unanswered => error,
        _ => Error::TransferUnknown(Box::new(error)).into(),
    })?;
    reply.moved_window()
}
