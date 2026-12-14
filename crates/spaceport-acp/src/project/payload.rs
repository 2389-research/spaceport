//! A tool call's structured input and output, made readable and bounded.
//!
//! An agent's payload is untrusted text: it is clipped and stripped of the
//! characters no client may draw here, and nothing downstream reads it as
//! anything but text. A path it names is not followed and a command it shows
//! is not run.

use serde_json::Value;
use spaceport_chat_protocol::ToolPayload;
use spaceport_client::text::unsafe_char;

/// The most bytes of one payload the transcript keeps. A longer one ends
/// where the room does and is marked as cut rather than dropped.
pub(crate) const MAX_PAYLOAD: usize = 8 * 1024;
/// The most characters kept of a command or a program's name.
const MAX_LABEL: usize = 200;

/// `value` as a payload a reader can inspect: a string as its own text,
/// anything else as indented JSON so its shape can be followed. `None` for a
/// value that says no text at all.
pub(crate) fn of(value: Option<&Value>) -> Option<ToolPayload> {
    let (text, cut) = match value? {
        Value::Null => return None,
        Value::String(text) => readable(text),
        value => json(value),
    };
    (!text.trim().is_empty()).then_some(ToolPayload { cut, text })
}

/// The command an input names, when it names one.
pub(crate) fn command(value: &Value) -> Option<String> {
    one_line(value.get("command")?.as_str()?)
}

/// `text` as one bounded line: any run of spaces, new lines, tabs or
/// characters no client draws reads as one space.
pub(crate) fn one_line(text: &str) -> Option<String> {
    let mut line = String::new();
    let mut space = false;
    for ch in text.chars().take(MAX_LABEL) {
        if ch.is_whitespace() || unsafe_char(ch) {
            space = !line.is_empty();
            continue;
        }
        if space {
            line.push(' ');
            space = false;
        }
        line.push(ch);
    }
    (!line.is_empty()).then_some(line)
}

/// A string's own text, without the characters no client may draw, keeping
/// at most [`MAX_PAYLOAD`] bytes of it.
fn readable(text: &str) -> (String, bool) {
    let mut out = String::with_capacity(text.len().min(MAX_PAYLOAD));
    for ch in text.chars() {
        let have = out.len();
        match ch {
            '\n' => out.push('\n'),
            '\t' => out.push_str("    "),
            ch if unsafe_char(ch) => {}
            ch => out.push(ch),
        }
        if out.len() > MAX_PAYLOAD {
            out.truncate(have);
            return (out, true);
        }
    }
    (out, false)
}

/// A value as indented JSON, at most [`MAX_PAYLOAD`] bytes of it.
fn json(value: &Value) -> (String, bool) {
    let mut room = Room { bytes: Vec::new() };
    let cut = serde_json::to_writer_pretty(&mut room, value).is_err();
    let text = match std::str::from_utf8(&room.bytes) {
        Ok(text) => text.to_owned(),
        Err(error) => String::from_utf8_lossy(&room.bytes[..error.valid_up_to()]).into_owned(),
    };
    (text, cut)
}

/// Room for one payload's JSON: it refuses what does not fit, so an
/// oversized payload is never copied whole.
struct Room {
    bytes: Vec<u8>,
}

impl std::io::Write for Room {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.bytes.len() + bytes.len() > MAX_PAYLOAD {
            return Err(std::io::ErrorKind::WriteZero.into());
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
