//! The size of what one ACP update may put in the transcript.
//!
//! The program sends a change and a snapshot as one frame each, so what one
//! update projects has to fit one frame whatever the agent sent. These are
//! the bounds that projection enforces; what many updates add up to is the
//! transcript's own budget, [`crate::session::keep_from`].

use spaceport_chat_protocol::{MAX_ACTIVITY_TEXT, MAX_TOOL_TEXT, Tool, ToolContent};

use super::TRUNCATED;
use crate::session::{MAX_TRANSCRIPT_MEDIA, content_size};

/// Content items one tool call keeps.
pub(crate) const MAX_TOOL_CONTENT: usize = 32;
/// Locations one tool call keeps.
pub(crate) const MAX_LOCATIONS: usize = 32;
/// Bytes of one location kept: a path and the line in it.
pub(crate) const MAX_LOCATION_TEXT: usize = 4096;
/// The most bytes a tool card's files add: what a card cut to [`MAX_LOCATIONS`]
/// files of [`MAX_LOCATION_TEXT`] bytes weighs, counted with its text.
pub(crate) const MAX_LOCATIONS_TEXT: usize = MAX_LOCATIONS * MAX_LOCATION_TEXT;
/// Modes a session offers.
pub(crate) const MAX_MODES: usize = 32;
/// Commands an agent offers.
pub(crate) const MAX_COMMANDS: usize = 256;

/// `text` cut to `limit` bytes on a character boundary.
pub(crate) fn limited(text: &str, limit: usize) -> String {
    let end = text.floor_char_boundary(limit.min(text.len()));
    text[..end].to_owned()
}

/// What an agent offers or says it will do, on one line: a plan step, a
/// mode, a command, or a setting, as long as an activity's label.
pub(crate) fn label(text: String) -> String {
    limited(&text, MAX_ACTIVITY_TEXT)
}

/// Keeps `tool` inside one entry's budget: at most [`MAX_TOOL_CONTENT`]
/// items, [`MAX_TOOL_TEXT`] bytes of text and [`MAX_TRANSCRIPT_MEDIA`] bytes
/// of pictures, with a marker where content was cut, and at most
/// [`MAX_LOCATIONS`] files of [`MAX_LOCATION_TEXT`] bytes, the rest left out.
pub(crate) fn tool(tool: &mut Tool) {
    // Room for the marker a cut ends the card with.
    let room = MAX_TOOL_TEXT.saturating_sub(TRUNCATED.len());
    let mut text: usize = 0;
    let mut media: usize = 0;
    let mut cut = false;
    let mut kept = Vec::new();
    for content in std::mem::take(&mut tool.content) {
        if kept.len() == MAX_TOOL_CONTENT {
            cut = true;
            break;
        }
        let (words, pictures) = content_size(&content);
        if text.saturating_add(words) > room
            || media.saturating_add(pictures) > MAX_TRANSCRIPT_MEDIA
        {
            cut = true;
            continue;
        }
        text += words;
        media += pictures;
        kept.push(content);
    }
    if cut {
        kept.push(ToolContent::Text {
            text: TRUNCATED.trim_start().to_owned(),
        });
    }
    tool.content = kept;
    tool.locations.truncate(MAX_LOCATIONS);
    for location in &mut tool.locations {
        *location = limited(location, MAX_LOCATION_TEXT);
    }
}
