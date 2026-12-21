// ABOUTME: Reduce status events captured for one Rex terminal from its creation.
// ABOUTME: Keep this diagnostic independent of samples without a shared sequence.
use std::io::BufRead;

use serde::Deserialize;

use crate::{
    Error, MAX_RECORDS, Object, Record, Result, Status, TERMINAL, object, valid_id,
    valid_record_id, watch::read_frame,
};

// Leave space for one removal naming all 256 records at 128 bytes per ID.
const MAX_EVENT_BYTES: usize = 64 * 1024;

/// Replay one finite, prefiltered revision 31 capture from a known empty terminal.
/// Supply complete status event envelopes in capture order from one connection.
/// This cannot bridge a snapshot or establish freshness. Never splice in a second stream.
pub fn trace_status(
    mut input: impl BufRead,
    session: &str,
    block: &str,
    mut publish: impl FnMut(&Status) -> Result<()>,
) -> Result<()> {
    if !valid_id(session) || !valid_id(block) {
        return Err(Error::Identity);
    }
    let mut frame = Vec::new();
    let mut status = Status {
        records: Vec::new(),
    };
    while read_frame(&mut input, &mut frame, MAX_EVENT_BYTES)? {
        let (session_id, block_id, change) = parse(&frame)?;
        if session_id != session || block_id != block {
            return Err(Error::Identity);
        }
        if status.apply(change)? {
            publish(&status)?;
        }
    }
    Ok(())
}

pub(super) fn parse(frame: &[u8]) -> Result<(String, String, Change)> {
    let Object(Envelope::Session { session_id, event }) = serde_json::from_slice(frame)?;
    let Event::Block {
        block_id,
        creator_name,
        change,
    } = event;
    if creator_name != TERMINAL || !valid_id(&session_id) || !valid_id(&block_id) {
        return Err(Error::Identity);
    }
    Ok((session_id, block_id, change))
}

#[derive(Deserialize)]
#[serde(tag = "type", content = "payload")]
enum Envelope {
    #[serde(rename = "session_event")]
    Session {
        session_id: String,
        #[serde(deserialize_with = "object")]
        event: Event,
    },
}

#[derive(Deserialize)]
#[serde(tag = "type", content = "payload")]
enum Event {
    #[serde(rename = "block_event")]
    Block {
        block_id: String,
        creator_name: String,
        #[serde(flatten)]
        change: Change,
    },
}

#[derive(Deserialize)]
#[serde(tag = "name", content = "payload")]
pub(super) enum Change {
    #[serde(rename = "program_status_changed")]
    Report {
        id: String,
        #[serde(deserialize_with = "object")]
        record: Box<Record>,
    },
    #[serde(rename = "program_status_removed")]
    Removal { ids: Vec<String> },
}

impl Status {
    pub(super) fn apply(&mut self, change: Change) -> Result<bool> {
        match change {
            Change::Report { id, record } => {
                let record = *record;
                if record.id != id || !record.valid() {
                    return Err(Error::Status);
                }
                if let Some(old) = self.records.iter_mut().find(|r| r.id == id) {
                    if *old == record {
                        return Ok(false);
                    }
                    *old = record;
                } else {
                    if self.records.len() >= MAX_RECORDS {
                        return Err(Error::Status);
                    }
                    let index = self.records.partition_point(|old| old.id < id);
                    self.records.insert(index, record);
                }
                Ok(true)
            }
            Change::Removal { ids } => {
                if ids.len() > MAX_RECORDS || !ids.iter().all(|id| valid_record_id(id)) {
                    return Err(Error::Status);
                }
                let before = self.records.len();
                self.records.retain(|r| !ids.contains(&r.id));
                Ok(self.records.len() != before)
            }
        }
    }
}
