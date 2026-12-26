// ABOUTME: End one Rex workspace so it can be undone, and keep the only connection that can undo it.
// ABOUTME: Send the undo once. Letting go of the connection ends the held programs for good.
use super::{Control, Error, Result, layout};
use crate::device::Channel;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

/// The field each build takes to hold an ended session, and its value. Every
/// build refuses a field it does not know, and both of these report the same
/// API revision, so only builds that passed the live test are asked. Run
/// `an_ended_workspace_comes_back_while_its_connection_is_held` in
/// `tests/rex_fixture.rs` before adding one.
pub(super) fn request(version: &str) -> Option<(&'static str, Value)> {
    match version {
        // Holds for about a minute, which the caller cannot choose.
        "1.0.1" => Some(("undoable", json!(true))),
        "1.1.0-preview.4" => Some(("undoable_for_secs", json!(60))),
        _ => None,
    }
}

/// How often [`Held::tend`] returns to its caller when nothing arrives.
const TEND: Duration = Duration::from_millis(250);
const REPLY: Duration = Duration::from_secs(4);

/// A workspace Rex ended and still holds, hidden, with its programs running.
/// Rex lets only the connection that ended it undo that, so this owns it.
/// Dropping this ends the programs.
pub struct Held {
    control: Control<Channel>,
    session_id: String,
}

#[derive(Deserialize)]
struct Restored {
    session_id: Option<String>,
}

/// [`end_session`](super::end_session), asking Rex to hold the session so it
/// can be undone. `None` when this build is not known to hold one: the session
/// has ended for good, as a plain end leaves it.
pub fn end_undoable(
    stream: impl Into<Channel>,
    pin: &[u8],
    session_id: &str,
    cancelled: impl Fn() -> bool,
) -> Result<Option<Held>> {
    let hold = request(&super::Pin::decode(pin)?.rex_version);
    let holds = hold.is_some();
    let mut control = layout::end_on(stream.into(), pin, session_id, hold, cancelled)?;
    if !holds {
        let _ = control.socket.close(None);
        return Ok(None);
    }
    Ok(Some(Held {
        control,
        session_id: session_id.to_owned(),
    }))
}

impl Held {
    /// How long to offer the undo, counted from before the end was sent. Rex
    /// 1.0.1 holds for "about a minute" and reports no time, so stop early.
    pub const OFFER: Duration = Duration::from_secs(50);

    /// Answer the server for up to a quarter second. Call it until the offer
    /// ends: an error means the connection is gone, and the undo with it.
    pub fn tend(&mut self) -> Result<()> {
        let stream = self.control.socket.get_ref();
        stream.set_read_timeout(Some(TEND))?;
        let arrived = self.control.next();
        self.control
            .socket
            .get_ref()
            .set_read_timeout(Some(REPLY))?;
        if let Some(text) = arrived? {
            self.control.inbox.receive(&text, "")?;
            // Only the order of events matters here, not how many pass.
            self.control.inbox.discard_observations();
        }
        Ok(())
    }

    /// Bring the workspace back, with the same IDs and the same programs. A
    /// lost or mismatched reply leaves the outcome unknown, which a fresh
    /// roster settles. Never send it again: Rex would reopen an older close.
    pub fn undo(mut self) -> Result<()> {
        let reply = self.control.call("client.undo_close", json!({}));
        let unanswered = self.control.inbox.pending;
        let restored = reply.and_then(|reply| reply.decode::<Restored>());
        let _ = self.control.socket.close(None);
        match restored {
            Ok(back) if back.session_id.as_deref() == Some(self.session_id.as_str()) => Ok(()),
            Ok(_) => Err(Error::UndoUnknown(Box::new(crate::Error::Identity)).into()),
            Err(crate::Error::Control(Error::Moving)) if !unanswered => {
                Err(Error::UndoExpired.into())
            }
            Err(error @ crate::Error::Control(Error::Denied | Error::Refused(_)))
                if !unanswered =>
            {
                Err(error)
            }
            Err(error) => Err(Error::UndoUnknown(Box::new(error)).into()),
        }
    }
}
