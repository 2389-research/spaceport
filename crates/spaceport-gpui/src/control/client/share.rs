//! `share`: the peer surface, read-only, answered by this process from the
//! signed presence records in this instance's own directory, and the explicit
//! peer tickets configured in `share_peers`.
//!
//! Nothing here asks the app, opens a socket or starts a process: a poll reads
//! one directory and the ticket commands read and write one settings file, and
//! the answer is counts alone. The record format, the directory and the switch
//! are elsewhere; this is only what a person sees.
mod peer;

use super::Output;
use crate::cli::control::ShareCommand;
use crate::control::ErrorCode;
use serde_json::{Value, json};
use spaceport_control_protocol::presence::{
    Counts, Directory, InstanceKey, MAX_RECORDS, Poll, PresenceRecord, RecordDirectory,
};
use std::{
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub(crate) use peer::add_peer_at;

pub(in crate::control::client) fn share(command: ShareCommand) -> crate::Result<Output> {
    match command {
        ShareCommand::List => {
            // Off is the shipped state, and off reads nothing at all: not the
            // flag's directory, and no record in it.
            if !crate::config::Config::load_startup()?.share_enabled {
                return off();
            }
            answer(&directory()?, now())
        }
        ShareCommand::Peer(command) => peer::peer(command),
    }
}

/// Unix seconds now: the moment the answer stands at. The directory reads no
/// clock of its own, so a record's window is judged against this.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// The answer for an instance that shares nothing, which is every instance
/// until `share_enabled` is set. Exit 4: there is nothing to report.
fn off() -> crate::Result<Output> {
    let text = "Sharing is off: this Spaceport leaves no presence record and lists no peers.\n\
                Turn it on with: spaceport config set share_enabled true";
    let data = json!({ "sharing": false, "read_only": true, "peers": [], "refused": 0 });
    Ok(Output::data(text, &data)?.nothing())
}

/// Where this instance leaves its own record and looks for peers': one
/// directory under this user's state, never the home directory itself.
fn directory() -> crate::Result<PathBuf> {
    let state = crate::preferences::state_dir().ok_or(crate::Error::MissingStateRoot)?;
    Ok(state.join(crate::presence::SHARE_DIR))
}

/// One poll of `root` at `now`, printed as the peers it lists. Counts are the
/// whole of what a peer may show here: no name, pane, path or command.
fn answer(root: &Path, now: u64) -> crate::Result<Output> {
    let poll = RecordDirectory::in_directory(root)
        .poll(now)
        .map_err(|error| crate::control::Error::Rejected {
            code: ErrorCode::Failed,
            message: error.to_string(),
        })?;
    let rows: Vec<String> = poll.records().iter().map(row).collect();
    let text = text(&poll, &rows, root);
    let data = data(&poll, root);
    let answer = Output::data(text, &data)?;
    Ok(if poll.records().is_empty() {
        answer.nothing()
    } else {
        answer
    })
}

fn text(poll: &Poll, rows: &[String], root: &Path) -> String {
    let mut text = String::from("This Spaceport shares counts only. Nothing here can be changed.");
    if rows.is_empty() {
        text.push_str("\nNo peers yet.");
    }
    for row in rows {
        text.push('\n');
        text.push_str(row);
    }
    text.push_str(&format!("\n{} · read-only", peers(poll.records().len())));
    if poll.unreadable() > 0 {
        text.push_str(&format!(
            "\n{} was not a readable record",
            files(poll.unreadable())
        ));
    }
    if poll.expired() > 0 {
        text.push_str(&format!(
            "\n{} had expired and was left out",
            records(poll.expired())
        ));
    }
    if poll.skipped() > 0 {
        text.push_str(&format!(
            "\n{} not read: past the {} one poll reads",
            files(poll.skipped()),
            MAX_RECORDS
        ));
    }
    text.push_str(&format!("\ndirectory {}", root.display()));
    text
}

fn data(poll: &Poll, root: &Path) -> Value {
    let peers: Vec<Value> = poll
        .records()
        .iter()
        .map(|record| {
            let counts = record.presence().counts;
            json!({
                "instance": record.presence().instance.to_string(),
                "sessions": counts.sessions,
                "agents": {
                    "working": counts.working,
                    "blocked": counts.blocked,
                    "done": counts.done,
                    "idle": counts.idle,
                    "unknown": counts.unknown,
                },
            })
        })
        .collect();
    json!({
        "sharing": true,
        "read_only": true,
        "directory": root.display().to_string(),
        "peers": peers,
        "refused": poll.unreadable(),
        "expired": poll.expired(),
        "skipped": poll.skipped(),
    })
}

/// One peer's row: its instance, shortened to name a row, then its counts.
fn row(record: &PresenceRecord) -> String {
    let presence = record.presence();
    format!(
        "{}  sessions {} · {}",
        short(presence.instance),
        presence.counts.sessions,
        agents(presence.counts)
    )
}

/// The agents of one record as the daemon tallied them, in a fixed order and
/// without the statuses at zero.
fn agents(counts: Counts) -> String {
    let total = counts.working + counts.blocked + counts.done + counts.idle + counts.unknown;
    let mut text = format!("agents {total}");
    let mut states = Vec::new();
    for (count, name) in [
        (counts.working, "working"),
        (counts.blocked, "blocked"),
        (counts.done, "done"),
        (counts.idle, "idle"),
        (counts.unknown, "unknown"),
    ] {
        if count > 0 {
            states.push(format!("{name} {count}"));
        }
    }
    if !states.is_empty() {
        text.push_str(" · ");
        text.push_str(&states.join(", "));
    }
    text
}

/// An instance key's first eight hex characters: enough to name a row, with
/// the whole key in the JSON answer.
fn short(instance: InstanceKey) -> String {
    let hex = instance.to_string();
    let mut short: String = hex.chars().take(8).collect();
    short.push('…');
    short
}

fn peers(count: usize) -> String {
    if count == 1 {
        "1 peer".into()
    } else {
        format!("{count} peers")
    }
}

fn records(count: usize) -> String {
    if count == 1 {
        "1 record".into()
    } else {
        format!("{count} records")
    }
}

fn files(count: usize) -> String {
    if count == 1 {
        "1 file".into()
    } else {
        format!("{count} files")
    }
}

#[cfg(test)]
mod tests;
