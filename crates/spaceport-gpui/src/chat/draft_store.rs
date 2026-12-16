// ABOUTME: Saves the drafts and unanswered prompts each chat could still lose.
// ABOUTME: Binds every record to its exact target, bounds it, and expires it.
//! What a launch would otherwise drop when it ends: the words a chat's
//! composer held, the files beside them, and each prompt the program never
//! answered. Every record names the exact target it was made for — surface,
//! route, pane, and program — and is only ever offered back to that target, so
//! a replacement pane, program, or host never inherits another chat's draft.
//! Windows on the same target keep separate records. Each returning pane
//! claims the newest available record, in file order for equal timestamps.
//!
//! A record holds file paths, never the files themselves, and nothing here is
//! ever sent again: a restored prompt waits for a person to take it back or
//! discard it, exactly as it did in the launch that sent it. The files a browse
//! keeps out of sight wait apart from the draft's, so a restart gives each back
//! where it was rather than letting one ride out with the other.
//!
//! Reads happen before GPUI starts, and writes go to
//! [`spaceport_state_file::Writer`]'s worker, so no window waits for the disk.
//! A file this build cannot read is kept beside the file it would replace, and
//! a file of another version is treated the same way: the launch starts with no
//! records rather than with guesses. A file whose copy could not be kept is
//! never replaced.
//!
//! A save keeps every record the file has room for. One payload it cannot hold
//! — a draft past its room, a prompt past its room, a path no text can carry —
//! is left out on its own, so ordinary typing in one chat never costs another
//! chat its words, nor costs this chat the prompts it is owed an answer for.

mod error;
mod shutdown;
pub(crate) use error::Error;
#[cfg(test)]
pub(crate) use shutdown::Drain;

use super::{
    Target,
    chats::MAX_RETAINED,
    outgoing::{MAX_UNANSWERED, Submission},
    session::Delivery,
};
use gpui::{App, Global};
use serde::{Deserialize, Serialize};
use spaceport_chat_protocol::{Attachment, CommandId};
use std::{
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
};
use uuid::Uuid;

pub(crate) type Result<T, E = Error> = std::result::Result<T, E>;

/// The file these records live in, in the app's state directory.
const FILE: &str = "chat-drafts.json";
/// The shape this build writes, and the only one it reads. Any change to what
/// a record holds, or to [`Target`], is a new version, except a field an earlier
/// build can read past without failing the record: [`Record::parked`] is one,
/// and a launch that never looked for it holds the record without those files.
const VERSION: u32 = 1;
/// Room for one file of records, and the most this store reads. A set larger
/// than this drops its oldest records on the way to the file.
pub(crate) const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
/// The writer ends the file with a newline, and the room above bounds the whole
/// file: a set with one byte to spare has none for that newline.
const END_OF_FILE: u64 = 1;
/// Files one record keeps beside its draft or one prompt.
pub(crate) const MAX_FILES: usize = 64;
/// Bytes one draft, or the words of one prompt, keep.
pub(crate) const MAX_TEXT_BYTES: usize = 64 * 1024;
/// The oldest a record may be when read or claimed. An open chat keeps its
/// own draft whatever its age.
pub(crate) const RETENTION_MS: u64 = 7 * 24 * 60 * 60 * 1000;

/// What one chat's composer held this poll, for the file. A chat with no
/// composer is simply absent, and the words the file already has stay as they
/// are.
#[derive(Debug)]
pub(crate) struct Drafted {
    pub(crate) target: Target,
    pub(crate) text: String,
}

/// What one chat would lose when this launch ends: the draft its composer
/// held, the files beside it, and the prompts it never saw answered.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Record {
    /// Files that would go out with the draft, in the order they were added.
    pub(crate) attachments: Vec<PathBuf>,
    /// The composer's text, exactly as it was typed.
    pub(crate) draft: String,
    /// The conversation epoch the chat had, when it had one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) epoch: Option<Uuid>,
    /// Files a browse kept out of sight while it showed another prompt's, which
    /// wait for the send that clears the composer. They are no part of what the
    /// draft would send, so they are held apart from `attachments`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) parked: Vec<PathBuf>,
    /// Nothing here is ever handed to another target than this one.
    pub(crate) target: Target,
    /// Prompts this chat submitted and never saw answered, oldest first.
    pub(crate) unanswered: Vec<Recovery>,
    /// When this record last changed, in Unix milliseconds.
    pub(crate) updated_ms: u64,
}

impl Record {
    /// A connection can change the record epoch without anyone editing the
    /// draft. Each submitted prompt's own epoch is part of its payload.
    fn same_composer(&self, other: &Self) -> bool {
        self.target == other.target
            && self.attachments == other.attachments
            && self.draft == other.draft
            && self.parked == other.parked
    }

    /// An acceptance can remove any pending prompt. Match the remaining
    /// payloads in order, consuming each at most once, even for duplicates.
    fn only_lost_prompts(&self, previous: &Self) -> bool {
        let mut before = previous.unanswered.iter();
        self.unanswered.len() < previous.unanswered.len()
            && self
                .unanswered
                .iter()
                .all(|prompt| before.any(|old| old == prompt))
    }

    /// Whether a person could still want this record: it holds words, files,
    /// or a prompt to take back.
    fn worth_saving(&self) -> bool {
        !self.draft.is_empty()
            || !self.attachments.is_empty()
            || !self.parked.is_empty()
            || !self.unanswered.is_empty()
    }
}

/// One prompt a previous launch submitted and never saw answered, with its
/// words and the files it carried. A restart cannot tell a refusal from a
/// write nothing answered, so each one comes back uncertain.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Recovery {
    pub(crate) attachments: Vec<PathBuf>,
    /// When the prompt was submitted, in Unix milliseconds.
    pub(crate) created_ms: u64,
    /// Older files named only the newest prompt's epoch, not this one's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) epoch: Option<Uuid>,
    pub(crate) text: String,
}

impl Recovery {
    /// What a prompt this launch could not deliver leaves for the next one.
    pub(crate) fn of(submission: &Submission) -> Self {
        Self {
            attachments: submission.files(),
            created_ms: submission.created_ms,
            epoch: submission.epoch,
            text: submission.text.clone(),
        }
    }

    /// The prompt this record describes, taken back as one this launch holds
    /// for its person and never sends.
    pub(crate) fn submission(&self, target: &Target) -> Submission {
        Submission {
            attachments: self
                .attachments
                .iter()
                .map(|path| Attachment {
                    path: path.display().to_string(),
                })
                .collect(),
            created_ms: self.created_ms,
            delivery: Delivery::Uncertain,
            epoch: self.epoch,
            id: CommandId::random(),
            target: target.clone(),
            text: self.text.clone(),
        }
    }
}

/// The drafts a previous launch saved, and the file this launch writes them to.
#[derive(Default)]
pub(crate) struct Store {
    #[cfg(test)]
    pub(crate) fit_count: usize,
    /// The last fit's inputs, including records that did not fit. Otherwise
    /// every poll would treat an evicted draft as newly edited.
    input: Vec<Rc<Measured>>,
    /// During quit, keep replacements and clears together until every window
    /// has contributed. A temporary overflow must not evict an inactive draft.
    quit_batch: Option<QuitBatch>,
    /// Whether the app is quitting, after which nothing else is saved.
    quitting: bool,
    /// The set last handed to the writer, so an unchanged one is not written
    /// again. A set the disk refused is not lost to that: the worker keeps it
    /// and tries it again, so this only ever names a set still on its way or
    /// already there.
    saved: Option<Saved>,
    writer: shutdown::Worker,
}

#[derive(Default)]
struct QuitBatch {
    overflow: Vec<Rc<Measured>>,
    ranked: Vec<(Vec<u8>, Rc<Measured>)>,
    retired: Vec<Rc<Measured>>,
}

impl QuitBatch {
    /// Every fresh edit shares the quit timestamp. Prefer smaller edits, then
    /// compare the complete encoding: even two windows on one target can differ
    /// only in a prompt or path. Never reorder records carried from the file.
    fn push(&mut self, item: Rc<Measured>, encoded: Vec<u8>) {
        if item.bytes.is_none() {
            self.overflow.push(item);
            return;
        }
        let index = self
            .ranked
            .partition_point(|(key, _)| (key.len(), key) <= (encoded.len(), &encoded));
        self.ranked.insert(index, (encoded, item));

        // A prefix over either limit cannot fit even before carried records
        // and JSON framing. Keep its excess measurements, not their sort keys.
        let mut bytes: u64 = self.ranked.iter().map(|(key, _)| key.len() as u64).sum();
        while self.ranked.len() > MAX_RETAINED || bytes > MAX_FILE_BYTES {
            let Some((key, item)) = self.ranked.pop() else {
                break;
            };
            bytes -= key.len() as u64;
            self.overflow.push(item);
        }
    }
}

impl Global for Store {}

impl Store {
    /// Restores what earlier launches saved. Called before GPUI starts, like
    /// the app's other state files.
    pub(crate) fn load() -> Self {
        Self::at(Self::path(), super::now_ms())
    }

    /// The store at `path`, holding the records `now_ms` has not expired.
    pub(crate) fn at(path: Option<PathBuf>, now_ms: u64) -> Self {
        let mut found = path.as_deref().map_or(
            Restored {
                saved: None,
                replaceable: true,
            },
            |path| restore(path, now_ms),
        );
        // A file this build could not keep a copy of holds the only words a
        // person wrote, and a worker here would be free to replace them.
        let writer = path
            .filter(|_| found.replaceable)
            .map(|path| shutdown::Worker::start(path, || ()))
            .unwrap_or_default();
        if let Some(saved) = &mut found.saved {
            saved
                .records
                .sort_by_key(|record| std::cmp::Reverse(record.updated_ms));
        }
        let input = found
            .saved
            .iter()
            .flat_map(|saved| &saved.records)
            .cloned()
            .map(Measured::of)
            .inspect(|item| item.fitted.set(true))
            .collect();
        Self {
            #[cfg(test)]
            fit_count: 0,
            input,
            quit_batch: None,
            quitting: false,
            saved: found.saved,
            writer,
        }
    }

    fn path() -> Option<PathBuf> {
        crate::preferences::state_dir().map(|dir| dir.join(FILE))
    }

    /// The app's store, for the window that takes a saved draft back before
    /// any composer exists to take it.
    pub(crate) fn of(cx: &App) -> Option<&Self> {
        cx.try_global::<Self>()
    }

    /// The app's store, for the window that saves what its chats hold. A
    /// fixture launch installs one that has no file behind it, so a fixture
    /// never reads or writes a person's drafts.
    pub(crate) fn of_mut(cx: &mut App) -> Option<&mut Self> {
        cx.has_global::<Self>().then(|| cx.global_mut::<Self>())
    }

    /// Start with the first live window. If the last window already closed,
    /// its release saved the final snapshot and there is nothing to refit.
    pub(super) fn begin_quit_batch(&mut self) {
        self.quit_batch.get_or_insert_default();
    }

    pub(super) fn finish_quit_batch(&mut self, now_ms: u64) -> Result<()> {
        let Some(batch) = self.quit_batch.take() else {
            return Ok(());
        };
        let records = batch
            .ranked
            .into_iter()
            .map(|(_, item)| item)
            .chain(batch.overflow);
        self.merge(&batch.retired, records.collect(), now_ms)
    }

    /// The quit pass already saved every live window before stopping the writer.
    pub(super) fn is_quitting(&self) -> bool {
        self.quitting
    }

    /// Finish a fixture's writer before reading the file outside GPUI.
    #[cfg(test)]
    pub(crate) fn finish(self) {
        self.drain().finish();
    }

    /// The newest fitted record for this target, whether claimed or not.
    #[cfg(test)]
    pub(crate) fn record(&self, target: &Target) -> Option<&Record> {
        self.saved
            .as_ref()?
            .records
            .iter()
            .find(|record| record.target == *target)
    }

    /// A record can age out between load (or its owner's release) and the
    /// next save. Check before a new live claim would protect it from expiry.
    pub(super) fn claim(&self, target: &Target, now_ms: u64) -> Option<Revision> {
        self.input
            .iter()
            .filter(|item| {
                item.fitted.get() && item.record.target == *target && kept(&item.record, now_ms)
            })
            .find_map(Revision::claim)
    }

    fn current(&self, revision: &Revision) -> bool {
        self.input
            .iter()
            .any(|held| Rc::ptr_eq(&revision.measured, held))
    }

    /// Compare each pane with its own last snapshot, not another window's.
    /// A local edit or clear retires only the exact revision this pane held,
    /// even if another pane saved identical words in the same millisecond.
    pub(super) fn save_edits(
        &mut self,
        snapshots: Vec<(&mut Option<Revision>, Option<Record>)>,
        now_ms: u64,
    ) -> Result<()> {
        if self.quitting {
            return Ok(());
        }
        let mut retired = Vec::new();
        let mut records = Vec::new();
        let mut updates = Vec::new();
        for (last, snapshot) in snapshots {
            match (last.as_ref(), snapshot.and_then(bounded)) {
                (previous, Some(record)) => {
                    if let Some(previous) = previous
                        && record.same_composer(previous.record())
                    {
                        if record.unanswered == previous.record().unanswered {
                            continue;
                        }
                        if record.only_lost_prompts(previous.record()) && !self.current(previous) {
                            // Remember the acceptance locally without publishing
                            // the stale draft or any of its files again.
                            updates.push((last, Some(Revision::new(Measured::of(record)))));
                            continue;
                        }
                    }
                    if let Some(previous) = previous {
                        retired.push(previous.measured.clone());
                    }
                    let (measured, encoded) = Measured::encode(record);
                    if let Some(batch) = &mut self.quit_batch {
                        batch.push(measured.clone(), encoded);
                    } else {
                        records.push(measured.clone());
                    }
                    updates.push((last, Some(Revision::new(measured))));
                }
                (Some(previous), None) => {
                    retired.push(previous.measured.clone());
                    updates.push((last, None));
                }
                (None, None) => {}
            }
        }
        if let Some(batch) = &mut self.quit_batch {
            batch.retired.extend(retired);
        } else {
            self.merge(&retired, records, now_ms)?;
        }
        for (last, revision) in updates {
            *last = revision;
        }
        Ok(())
    }

    /// Seed the store directly in tests of file bounds and recovery.
    #[cfg(test)]
    pub(crate) fn write(
        &mut self,
        owned: &[Target],
        mut records: Vec<Record>,
        now_ms: u64,
    ) -> Result<()> {
        // Fixture panes compare against their last inputs even when those
        // inputs didn't fit, just as a live pane keeps its revision.
        let mut revisions: Vec<_> = owned
            .iter()
            .map(|target| {
                self.input
                    .iter()
                    .filter(|item| item.record.target == *target)
                    .find_map(Revision::claim)
            })
            .collect();
        let snapshots = revisions
            .iter_mut()
            .zip(owned)
            .map(|(last, target)| {
                let record = records
                    .iter()
                    .position(|record| record.target == *target)
                    .map(|index| records.remove(index));
                (last, record)
            })
            .collect();
        self.save_edits(snapshots, now_ms)
    }

    fn merge(
        &mut self,
        retired: &[Rc<Measured>],
        current: Vec<Rc<Measured>>,
        now_ms: u64,
    ) -> Result<()> {
        // Every live pane keeps its exact revision eligible, even when another
        // window polls after expiry or while the record does not fit.
        let carried = self.input.iter().filter(|held| {
            !retired.iter().any(|old| Rc::ptr_eq(old, held))
                && (held.claim.get() == Claim::Live
                    || (held.fitted.get() && kept(&held.record, now_ms)))
        });
        let mut merged: Vec<_> = carried.cloned().chain(current).collect();
        merged.sort_by_key(|item| std::cmp::Reverse(item.record.updated_ms));
        if self.saved.is_some()
            && merged.len() == self.input.len()
            && merged
                .iter()
                .zip(&self.input)
                .all(|(a, b)| Rc::ptr_eq(a, b))
        {
            return Ok(());
        }
        #[cfg(test)]
        {
            self.fit_count += 1;
        }
        let saved = fit(&merged)?;
        self.input = merged;
        if self.saved.as_ref() == Some(&saved) {
            return Ok(());
        }
        self.writer.save(&saved);
        self.saved = Some(saved);
        Ok(())
    }
}

/// The file's contents, as this build writes them.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
struct Saved {
    records: Vec<Record>,
    version: u32,
}

/// The records `bytes` holds, as `now_ms` leaves them, or why this build
/// cannot read them.
pub(crate) fn parse(bytes: &[u8], now_ms: u64) -> Result<Vec<Record>> {
    let saved: Saved = serde_json::from_slice(bytes)?;
    if saved.version != VERSION {
        return Err(Error::Version {
            current: VERSION,
            found: saved.version,
        });
    }
    if saved.records.len() > MAX_RETAINED {
        return Err(Error::Records {
            count: saved.records.len(),
            limit: MAX_RETAINED,
        });
    }
    for record in &saved.records {
        check(record)?;
    }
    Ok(saved
        .records
        .into_iter()
        .filter(|record| kept(record, now_ms))
        .collect())
}

/// Rejects a record larger than the file may hold, so a damaged or foreign
/// file is dropped whole rather than saved back short.
fn check(record: &Record) -> Result<()> {
    if record.unanswered.len() > MAX_UNANSWERED {
        return Err(Error::Unanswered {
            count: record.unanswered.len(),
            limit: MAX_UNANSWERED,
        });
    }
    let texts = std::iter::once(&record.draft)
        .chain(record.unanswered.iter().map(|recovery| &recovery.text));
    if let Some(bytes) = texts.map(String::len).find(|bytes| *bytes > MAX_TEXT_BYTES) {
        return Err(Error::Text {
            bytes,
            limit: MAX_TEXT_BYTES,
        });
    }
    let files = std::iter::once(record.attachments.len())
        .chain(std::iter::once(record.parked.len()))
        .chain(
            record
                .unanswered
                .iter()
                .map(|recovery| recovery.attachments.len()),
        );
    if let Some(count) = files.max().filter(|count| *count > MAX_FILES) {
        return Err(Error::Files {
            count,
            limit: MAX_FILES,
        });
    }
    Ok(())
}

/// Records exactly at the retention boundary are still eligible.
fn kept(record: &Record, now_ms: u64) -> bool {
    now_ms.saturating_sub(record.updated_ms) <= RETENTION_MS
}

/// The record this file may hold, with each payload it cannot keep left out on
/// its own: a draft past its room goes, and the prompts the record owes answers
/// for stay. `None` when nothing a person could lose is left.
fn bounded(mut record: Record) -> Option<Record> {
    if record.draft.len() > MAX_TEXT_BYTES {
        tracing::debug!(
            pane = %record.target.pane_id,
            bytes = record.draft.len(),
            limit = MAX_TEXT_BYTES,
            "Leaving out a draft past the room this file keeps"
        );
        record.draft.clear();
    }
    let pane = record.target.pane_id.as_str();
    bounded_files(&mut record.attachments, pane);
    bounded_files(&mut record.parked, pane);
    record.unanswered = bounded_recoveries(record.unanswered, pane);
    record.worth_saving().then_some(record)
}

/// Keep the newest recoverable submissions independently of the current draft.
fn bounded_recoveries(recoveries: Vec<Recovery>, pane: &str) -> Vec<Recovery> {
    let mut owed = Vec::with_capacity(recoveries.len());
    for mut recovery in recoveries {
        if recovery.text.len() > MAX_TEXT_BYTES {
            tracing::debug!(
                pane = %pane,
                bytes = recovery.text.len(),
                limit = MAX_TEXT_BYTES,
                "Leaving out a prompt past the room this file keeps"
            );
            continue;
        }
        bounded_files(&mut recovery.attachments, pane);
        owed.push(recovery);
    }
    // A place among the answers this record may owe belongs to the newest
    // prompts: the list is oldest first, so its front goes.
    if owed.len() > MAX_UNANSWERED {
        tracing::debug!(
            pane = %pane,
            count = owed.len(),
            limit = MAX_UNANSWERED,
            "Leaving out the prompts past the answers one record may owe"
        );
        owed.drain(..owed.len() - MAX_UNANSWERED);
    }
    owed
}

/// Leaves out the files a record cannot carry: more than one record keeps, or a
/// name no text can hold, which would stop the whole file from being written.
fn bounded_files(files: &mut Vec<PathBuf>, pane: &str) {
    let named = files.len();
    files.retain(|path| path.to_str().is_some());
    if files.len() < named {
        tracing::debug!(
            pane,
            left_out = named - files.len(),
            "Leaving out the file names this file cannot carry"
        );
    }
    if files.len() > MAX_FILES {
        tracing::debug!(
            pane,
            count = files.len(),
            limit = MAX_FILES,
            "Leaving out the files past the room one record keeps"
        );
        files.truncate(MAX_FILES);
    }
}

/// Only a live pane prevents expiry. A saved shelf still owns its record
/// until it returns the draft to that pane or the shelf entry is dropped.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Claim {
    Unclaimed,
    Live,
    Shelved,
}

/// Exclusive ownership of one snapshot. The store and the pane share the
/// measurement on the UI thread; the writer only receives plain records.
pub(super) struct Revision {
    measured: Rc<Measured>,
}

impl Revision {
    fn claim(measured: &Rc<Measured>) -> Option<Self> {
        (measured.claim.get() == Claim::Unclaimed).then(|| Self::new(measured.clone()))
    }

    fn new(measured: Rc<Measured>) -> Self {
        measured.claim.set(Claim::Live);
        Self { measured }
    }

    pub(super) fn shelve(&mut self) {
        self.measured.claim.set(Claim::Shelved);
    }

    pub(super) fn reopen(&mut self) {
        self.measured.claim.set(Claim::Live);
    }

    pub(super) fn record(&self) -> &Record {
        &self.measured.record
    }
}

impl Drop for Revision {
    fn drop(&mut self) {
        self.measured.claim.set(Claim::Unclaimed);
    }
}

/// The compact JSON size of one bounded record. A record that cannot be
/// encoded has no size and never takes space from another chat.
struct Measured {
    bytes: Option<u64>,
    claim: Cell<Claim>,
    /// Whether this exact input, not just a sibling for its target, was saved.
    fitted: Cell<bool>,
    record: Record,
}

/// File names have no separate byte limit. Stop measuring as soon as the
/// record cannot fit, even if it would be the only one in the file.
#[derive(Default)]
struct Encoding(Vec<u8>);

impl std::io::Write for Encoding {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if buf.len() > MAX_FILE_BYTES as usize - self.0.len() {
            return Err(std::io::ErrorKind::FileTooLarge.into());
        }
        self.0.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Measured {
    fn of(record: Record) -> Rc<Self> {
        Self::encode(record).0
    }

    fn encode(record: Record) -> (Rc<Self>, Vec<u8>) {
        let mut encoded = Encoding::default();
        let bytes = match serde_json::to_writer(&mut encoded, &record) {
            Ok(()) => Some(encoded.0.len() as u64),
            Err(error) => {
                // Serde's own words can repeat the value it refused.
                tracing::debug!(
                    category = ?error.classify(),
                    pane = %record.target.pane_id,
                    "Leaving out a chat record this build cannot write"
                );
                None
            }
        };
        let item = Rc::new(Self {
            bytes,
            claim: Cell::new(Claim::Unclaimed),
            fitted: Cell::new(false),
            record,
        });
        (item, encoded.0)
    }
}

/// Keep the newest prefix that fits, skipping records that cannot fit alone.
/// Compact JSON adds only a comma between records in the empty array.
fn fit(input: &[Rc<Measured>]) -> Result<Saved> {
    let mut saved = Saved {
        records: Vec::new(),
        version: VERSION,
    };
    let empty = serde_json::to_vec(&saved)?.len() as u64;
    let room = MAX_FILE_BYTES.saturating_sub(END_OF_FILE + empty);
    let mut remaining = room;
    for item in input {
        item.fitted.set(false);
    }
    for item in input {
        let Some(bytes) = item.bytes else {
            continue;
        };
        if bytes > room {
            tracing::debug!(
                pane = %item.record.target.pane_id,
                bytes,
                limit = room,
                "Leaving out a chat record the file can never hold"
            );
            continue;
        }
        let needed = bytes + u64::from(!saved.records.is_empty());
        if saved.records.len() == MAX_RETAINED || needed > remaining {
            break;
        }
        remaining -= needed;
        item.fitted.set(true);
        saved.records.push(item.record.clone());
    }
    Ok(saved)
}

/// The bytes the file holds for `records`, as the writer ends it: what a test
/// needs to fill the file to its last byte.
#[cfg(test)]
pub(crate) fn file_bytes(records: &[Record]) -> Result<u64> {
    let saved = Saved {
        records: records.to_vec(),
        version: VERSION,
    };
    Ok(serde_json::to_vec(&saved)?.len() as u64 + END_OF_FILE)
}

/// What a launch found at its drafts file: the records it could read, and
/// whether a save may replace the bytes it found.
struct Restored {
    /// The records this build could read, the expired ones already gone.
    saved: Option<Saved>,
    /// False only for a file holding something this build could not read and
    /// could not copy beside it: those bytes are then the only copy there is.
    replaceable: bool,
}

/// The records `path` holds, and whether this launch may replace them. A file
/// this build cannot read is kept beside the file, since the next save
/// replaces what it holds.
fn restore(path: &Path, now_ms: u64) -> Restored {
    let bytes = match spaceport_state_file::read(path, MAX_FILE_BYTES) {
        // Nothing saved yet: the first save makes the file.
        Ok(None) => {
            return Restored {
                saved: None,
                replaceable: true,
            };
        }
        Ok(Some(bytes)) => bytes,
        // Too large to read, so this launch never held its bytes: a copy of the
        // whole file is kept before a save may replace it.
        Err(error @ spaceport_state_file::Error::Size { .. }) => {
            tracing::warn!(%error, "Cannot restore the saved chat drafts");
            return Restored {
                saved: None,
                replaceable: copied_whole(path),
            };
        }
        Err(error) => {
            tracing::warn!(%error, "Cannot read the saved chat drafts");
            // A file this build cannot read is not one it may replace either.
            return Restored {
                saved: None,
                replaceable: false,
            };
        }
    };
    match parse(&bytes, now_ms) {
        Ok(records) => Restored {
            saved: Some(Saved {
                records,
                version: VERSION,
            }),
            replaceable: true,
        },
        Err(error) => {
            tracing::warn!(%error, "Cannot restore the saved chat drafts");
            Restored {
                saved: None,
                replaceable: kept_beside(path, &bytes),
            }
        }
    }
}

/// Keeps a copy of the file at `path` whole, for bytes this launch never held.
/// Says whether a save may replace the file now.
fn copied_whole(path: &Path) -> bool {
    match spaceport_state_file::preserve_rejected_file(path, 2 * MAX_FILE_BYTES) {
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(%error, "Cannot keep the chat drafts this build cannot read");
            false
        }
    }
}

/// Keeps the bytes this launch read and refused beside the file. Says whether a
/// save may replace the file now.
fn kept_beside(path: &Path, bytes: &[u8]) -> bool {
    match spaceport_state_file::preserve_rejected(path, bytes) {
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(%error, "Cannot keep the chat drafts this build cannot read");
            false
        }
    }
}
