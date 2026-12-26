// ABOUTME: Read one terminal's Rex resume record and keep only what may be shown.
// ABOUTME: The saved command, what it reported and its paths are dropped at the parse.
#[cfg(any(target_os = "macos", target_os = "linux"))]
use super::Reply;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::{Error, Object, Result, lua_list};
use serde::Deserialize;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_backend::resume::{Gap, MAX_RECORDS, Reason, Resume, valid_program};

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests;

/// The block event Rex names when a terminal's resume record changes. Only
/// the event's arrival is kept: the read that follows is the caller's.
///
/// The name Rex uses is unverified until the disposable fixture sample of
/// #1053; this client matches this one spelling and nothing else.
pub(crate) const RESUME_CHANGED: &str = "terminal.program_resume_changed";

/// The record fields this client reads. Everything else the server sends —
/// `command`, `reported_command`, `paths` — is parsed past and dropped, so no
/// model, log, cache or error text can carry it.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[derive(Deserialize)]
struct Record {
    #[serde(default)]
    chosen: bool,
    #[serde(default)]
    program: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    trusted: bool,
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[derive(Deserialize)]
struct Records {
    #[serde(default, deserialize_with = "lua_list")]
    records: Vec<Object<Record>>,
}

/// Reduce one `program_resume_records` reply to what Spaceport keeps. A reply
/// that names no record is [`Resume::Unknown`], and so is one whose record is
/// not the one Rex would run.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) fn record(reply: &Reply) -> Result<Resume> {
    let Records { records } = reply.decode()?;
    if records.len() > MAX_RECORDS {
        return Err(Error::Resume);
    }
    let records: Vec<Record> = records.into_iter().map(|Object(record)| record).collect();
    if records
        .iter()
        .any(|record| !record.program.as_deref().is_some_and(valid_program))
    {
        return Err(Error::Resume);
    }
    let Some(first) = records.first() else {
        return Ok(Resume::Unknown { gap: Gap::NoRecord });
    };
    // The record Rex would run decides the terminal: one saved record that is
    // not chosen is another record's reason, never this terminal's answer.
    Ok(match records.iter().find(|record| record.chosen) {
        // Chosen and trusted is the only answer that says resume.
        Some(record) if record.trusted => Resume::Expected {
            program: record.program.clone().unwrap_or_default(),
        },
        Some(record) => Resume::Shell {
            program: record.program.clone().unwrap_or_default(),
            reason: reason(record.reason.as_deref(), Reason::Untrusted),
        },
        None => Resume::Shell {
            program: first.program.clone().unwrap_or_default(),
            reason: reason(first.reason.as_deref(), Reason::NotChosen),
        },
    })
}

/// Why Rex would not restore a record, in the reasons this client knows. A
/// reason Rex named that Spaceport does not know keeps the record's state and
/// says so, rather than pretending it was no reason at all; a reply that names
/// none falls back to what the record's own shape already says.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn reason(text: Option<&str>, otherwise: Reason) -> Reason {
    match text {
        Some("untrusted") => Reason::Untrusted,
        Some("not_chosen") => Reason::NotChosen,
        Some("rule_gone") => Reason::RuleGone,
        Some("changed") => Reason::Changed,
        Some(_) => Reason::Unknown,
        None => otherwise,
    }
}

/// Whether one event body names a terminal's resume record changing. Only the
/// channels that discard their events ask, so a roster scan pays nothing for
/// the answer. The body is the `session_event` envelope Rex wraps every block
/// event in: the change is the block event's own name.
pub(super) fn names_resume_change(body: &str) -> bool {
    #[derive(Deserialize)]
    struct Envelope<'a> {
        #[serde(rename = "type", borrow)]
        kind: Option<&'a str>,
        #[serde(default, borrow)]
        payload: Option<Session<'a>>,
    }
    #[derive(Deserialize)]
    struct Session<'a> {
        #[serde(default, borrow)]
        event: Option<Block<'a>>,
    }
    #[derive(Deserialize)]
    struct Block<'a> {
        #[serde(rename = "type", borrow)]
        kind: Option<&'a str>,
        #[serde(default, borrow)]
        payload: Option<Name<'a>>,
    }
    #[derive(Deserialize)]
    struct Name<'a> {
        #[serde(default, borrow)]
        name: Option<&'a str>,
    }
    let envelope: Envelope = match serde_json::from_str(body) {
        Ok(envelope) => envelope,
        Err(_) => return false,
    };
    envelope.kind == Some("session_event")
        && envelope
            .payload
            .and_then(|session| session.event)
            .filter(|block| block.kind == Some("block_event"))
            .and_then(|block| block.payload)
            .and_then(|name| name.name)
            == Some(RESUME_CHANGED)
}
