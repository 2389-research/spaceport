// ABOUTME: Create a workspace with one default shell on a verified Rex device.
// ABOUTME: Return only the native IDs needed to select it in the live roster.
use super::{Control, Error, Object, Reply, Result};
use crate::device::Channel;
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;

pub struct CreatedSession {
    pub block_id: String,
    pub session_id: String,
}

#[derive(Deserialize)]
struct Receipt {
    initial_windows: [Object<Window>; 1],
    session_id: String,
}

#[derive(Deserialize)]
struct Window {
    block_ids: [String; 1],
}

impl Reply {
    pub(super) fn created_session(&self) -> Result<CreatedSession> {
        let receipt: Receipt = self.decode()?;
        let session_id = receipt.session_id;
        let [Object(window)] = receipt.initial_windows;
        let [block_id] = window.block_ids;
        if !crate::valid_id(&session_id) || !crate::valid_id(&block_id) {
            return Err(crate::Error::Identity);
        }
        Ok(CreatedSession {
            block_id,
            session_id,
        })
    }
}

/// Use a fresh stream on a blocking worker. Check cancellation after verifying the peer.
/// A lost or invalid receipt leaves the outcome unknown. Rex answers a repeat of the same
/// `key` and payload with the first receipt, so only the owner of the key may ask again.
pub fn create_session(
    stream: impl Into<Channel>,
    pin: &[u8],
    label: Option<&str>,
    key: &str,
    cancelled: impl FnOnce() -> bool,
) -> Result<CreatedSession> {
    let mut payload = json!({
        "idempotency_key": key,
        "initial_windows": [{"layout": {"block": {"flavor": "com.superlogical.terminal.shell"}}}]
    });
    if let Some(label) = label {
        if label.chars().count() > 128 || label.chars().any(char::is_control) {
            return Err(Error::Invalid.into());
        }
        payload["label"] = json!(label);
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
    submit(&mut control, payload)
}

pub(super) fn submit<S: std::io::Read + std::io::Write>(
    control: &mut Control<S>,
    payload: serde_json::Value,
) -> Result<CreatedSession> {
    let reply = control.call("session.create", payload);
    // A request still pending has no answer, whatever closed the connection.
    let unanswered = control.inbox.pending;
    let reply = reply.map_err(|error| match error {
        crate::Error::Control(Error::Denied | Error::Refused(_) | Error::Moving) if !unanswered => {
            error
        }
        _ => Error::CreationUnknown(Box::new(error)).into(),
    })?;
    // A close failure cannot undo a confirmed creation.
    let _ = control.socket.close(None);
    reply
        .created_session()
        .map_err(|error| Error::CreationUnknown(Box::new(error)).into())
}
