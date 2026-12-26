// ABOUTME: Sample complete terminal screens on a verified read-only Rex connection.
// ABOUTME: Check session layout and terminal size across each independent export.
use super::{Control, Error, Reply, Result, projection::check_screen};
use crate::device::Channel;
use serde::Deserialize;
use serde_json::{Value, json};
use spaceport_backend::{FrameData, Size};
use spaceport_terminal::{Damage, Emulator};
use std::time::Duration;

#[cfg(test)]
mod tests;

/// A blocking, passive channel for the selected panes. Drop it on the worker.
pub struct Screens(Control<Channel>);

#[derive(Deserialize)]
struct Dimensions {
    columns: u16,
    rows: u16,
}

impl Dimensions {
    fn size(self) -> Result<Size> {
        // A wide glyph and its spacer must fit on the same row.
        if self.columns < 2 {
            return Err(Error::Invalid.into());
        }
        Size::new(self.columns, self.rows).map_err(|_| Error::Invalid.into())
    }
}

impl Screens {
    /// Supply a separate verified stream and the observer's independently obtained pin.
    pub fn open(stream: impl Into<Channel>, pin: &[u8]) -> Result<Self> {
        let stream = stream.into();
        let timeout = Some(Duration::from_secs(4));
        stream.set_read_timeout(timeout)?;
        stream.set_write_timeout(timeout)?;
        let mut control = Control::open_at(stream, &super::Pin::decode(pin)?.endpoint)?;
        control.authenticate(pin)?;
        // Session events authorize view reads without joining or claiming the terminal.
        control.inbox.discard_observations();
        control.call("session.attach_all", json!({"event_scope":"session"}))?;
        Ok(Self(control))
    }

    fn call(&mut self, method: &'static str, payload: Value) -> Result<Reply> {
        self.0.inbox.discard_observations();
        self.0.call(method, payload)
    }

    /// Consume queued events and reply to pings when no pane needs a sample.
    pub fn service(&mut self) -> Result<()> {
        // The next idle turn can finish a burst. No input depends on this channel.
        self.0.drain()
    }

    /// What Rex holds for one terminal's resume record, read on this
    /// read-only channel: it joins no session, takes no focus and sets no
    /// size. A server without the method answers `Unsupported`, which the
    /// caller shows as an unknown state rather than as a failure.
    pub fn resume(
        &mut self,
        session: &str,
        block: &str,
    ) -> Result<spaceport_backend::resume::Resume> {
        if !crate::valid_id(session) || !crate::valid_id(block) {
            return Err(crate::Error::Identity);
        }
        let reply = self.call(
            "program_resume_records",
            json!({"session_id":session, "block_id":block}),
        )?;
        super::resume::record(&reply)
    }

    /// Whether Rex said a terminal's resume record changed since the last
    /// call. Only the event's arrival is recorded: the read it calls for is
    /// the caller's.
    pub fn take_resume_changed(&mut self) -> bool {
        std::mem::take(&mut self.0.inbox.resume_changed)
    }

    fn size(&mut self, target: &Value) -> Result<Size> {
        self.call("com.superlogical.terminal.size", target.clone())?
            .decode::<Dimensions>()?
            .size()
    }

    /// On Moving, discard the sample and wait for the latest layout.
    /// Other failures end this channel. Never feed an export into a streaming terminal.
    pub fn read(&mut self, session: &str, block: &str, revision: u64) -> Result<FrameData> {
        if !crate::valid_id(session) || !crate::valid_id(block) {
            return Err(crate::Error::Identity);
        }
        let view = json!({"session_id":session});
        let target = json!({"session_id":session, "block_id":block, "args":{}});
        let before = self.call("session.view", view.clone())?;
        check_screen(&before, session, block, revision)?;
        let size = self.size(&target)?;
        let export = self.call(
            "com.superlogical.terminal.format",
            json!({
                "session_id":session, "block_id":block, "args":{
                    "format":"vt", "extra_cursor":true, "extra_modes":true, "extra_style":true,
                    "trim":false, "max_bytes":MAX_EXPORT
                }
            }),
        )?;
        if self.size(&target)? != size {
            return Err(Error::Moving.into());
        }
        let after = self.call("session.view", view)?;
        check_screen(&after, session, block, revision)?;
        decode_frame(size, &export)
    }
}

impl Drop for Screens {
    fn drop(&mut self) {
        let _ = self.0.socket.close(None);
    }
}

// Revision 31 caps a single format reply at 960 KiB of JSON-encoded content.
const MAX_EXPORT: usize = 960 * 1024;

#[derive(Deserialize)]
struct Export {
    content: String,
    eof: Option<bool>,
    id: Option<u64>,
    total: Option<usize>,
}

fn decode_frame(size: Size, reply: &Reply) -> Result<FrameData> {
    let export: Export = reply.decode()?;
    if export.id.is_some()
        || export.eof == Some(false)
        || export.total.is_some_and(|len| len != export.content.len())
    {
        return Err(crate::Error::Truncated);
    }
    if export.content.len() > MAX_EXPORT {
        return Err(crate::Error::TooLarge);
    }
    // Never forward terminal replies, clipboard events or history from a passive sample.
    let mut emulator = Emulator::new(size, 0);
    emulator.feed(export.content.as_bytes());
    emulator.end_sync();
    match emulator.take_damage() {
        Damage::Full(frame) => Ok(frame),
        Damage::Rows { .. } => Err(Error::Invalid.into()),
    }
}
