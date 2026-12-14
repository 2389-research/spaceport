// ABOUTME: Consume complete observations from a single Rex Lua connection.
// ABOUTME: End the watch on source changes, stale views or broken framing.
use std::collections::HashMap;
use std::io::{BufRead, Read};

use crate::{Error, MAX_ROSTER_BYTES, Result, Roster};

/// Read newline-delimited observations on a worker. Publish changes synchronously.
/// Every return ends the observation epoch. Mark prior state stale and never replay it.
pub fn watch(
    mut input: impl BufRead,
    mut publish: impl FnMut(&Roster) -> Result<()>,
) -> Result<()> {
    let mut frame = Vec::new();
    let mut previous: Option<Roster> = None;
    let mut history = History::default();
    while read_frame(&mut input, &mut frame, MAX_ROSTER_BYTES)? {
        let next = Roster::decode(&frame)?;
        if let Some(last) = &previous {
            if last == &next {
                continue;
            }
            if last.account != next.account
                || last.endpoint != next.endpoint
                || last.host_id != next.host_id
                || last.instance_id != next.instance_id
                || last.principal != next.principal
            {
                return Err(Error::Identity);
            }
        }
        history.observe(&next)?;
        publish(&next)?;
        previous = Some(next);
    }
    Err(Error::Disconnected)
}

// A finite capture may end between lines. A live watcher treats even clean EOF as loss.
pub(super) fn read_frame(
    input: &mut impl BufRead,
    frame: &mut Vec<u8>,
    limit: usize,
) -> Result<bool> {
    frame.clear();
    let size = input.take(limit as u64 + 2).read_until(b'\n', frame)?;
    if size == 0 {
        return Ok(false);
    }
    if size > limit + 1 {
        return Err(Error::TooLarge);
    }
    if frame.pop() != Some(b'\n') {
        return Err(Error::Truncated);
    }
    Ok(true)
}

// Rex can restore a hidden session under its old ID. Retain only its layout revision.
#[derive(Default)]
pub(super) struct History {
    id_bytes: usize,
    revisions: HashMap<String, u64>,
}

impl History {
    pub(super) fn observe(&mut self, next: &Roster) -> Result<()> {
        for session in &next.sessions {
            if let Some(old) = self.revisions.get_mut(&session.session_id) {
                if session.revision < *old {
                    return Err(Error::StaleView);
                }
                *old = session.revision;
            } else {
                self.id_bytes += session.session_id.len();
                if self.id_bytes > MAX_ROSTER_BYTES || self.revisions.len() >= 4096 {
                    return Err(Error::HistoryFull);
                }
                self.revisions
                    .insert(session.session_id.clone(), session.revision);
            }
        }
        Ok(())
    }
}
