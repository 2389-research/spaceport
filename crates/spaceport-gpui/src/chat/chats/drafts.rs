// ABOUTME: Builds what a restart must keep of each chat and hands it to the drafts store.
// ABOUTME: Describes a chat in the window and one on the shelf by the same rules.
//! The window's single answer to "what would this launch lose?": a chat still
//! in the window, and one that left before the next save and waits on the
//! shelf, are read here into records that name the exact target each was made
//! for. Nothing here is sent again; the store only reads it back next launch.

use super::{Chats, Recall, Target};
use crate::chat::{draft_store, outgoing};
use gpui::App;

/// What one chat holds that a restart must keep, from the words its composer
/// holds this poll and what waits below them. A chat in the window and one on
/// the shelf are described by the same rules, so both build their record here
/// rather than deciding apart what a person would lose.
pub(super) struct Snapshot<'a> {
    /// Files that would go out with the draft, in the order they were added.
    pub(super) attachments: &'a [std::path::PathBuf],
    /// The words a launch gave the chat back, which its composer may not hold
    /// yet.
    pub(super) draft: Option<&'a str>,
    /// The conversation the chat was attached to, when it had one.
    pub(super) epoch: Option<uuid::Uuid>,
    /// The stamp this save is made at, in Unix milliseconds.
    pub(super) now_ms: u64,
    /// The prompts it submitted and never saw answered.
    pub(super) outbox: &'a outgoing::Outbox,
    /// The draft's own files, kept out of sight under the prompt a browse
    /// shows.
    pub(super) parked: &'a [std::path::PathBuf],
    /// The browse it was in, which shows another prompt in place of the draft.
    pub(super) recall: Option<&'a Recall>,
    /// Nothing here is ever handed to another target than this one.
    pub(super) target: &'a Target,
    /// What its composer held this poll.
    pub(super) text: &'a str,
}

impl Snapshot<'_> {
    /// The record a restart reads back, or `None` when it holds nothing a
    /// person could lose.
    pub(super) fn record(self) -> Option<draft_store::Record> {
        let Self {
            attachments,
            draft,
            epoch,
            now_ms,
            outbox,
            parked,
            recall,
            target,
            text,
        } = self;
        // A draft handed back before its composer existed is still this
        // chat's to keep.
        let mut text = draft.unwrap_or(text);
        // What the composer holds is what a send would carry; the files a
        // browse keeps out of sight wait for the send that clears it, so the
        // record holds them apart rather than in one list.
        let mut files = attachments.to_vec();
        let mut parked = parked.to_vec();
        // A browse shows another prompt's words and files in place of the
        // draft. What a restart must keep is the draft under them: the files
        // it kept out of sight, and no words at all unless the person wrote
        // into the prompt, since a browse only begins over an empty composer.
        // The prompts themselves are kept apart, held below.
        if let Some(recall) = recall
            && text == recall.text
        {
            // Nothing was written into the prompt it shows, so the draft is
            // only the files it kept out of sight.
            text = "";
            files = std::mem::take(&mut parked);
        }
        // Keep both references when two drafts use the same path. Sending
        // the visible prompt must leave the parked attachment intact.
        // A prompt the program has not answered yet is kept too: submitting
        // it cleared the words and files it carried.
        let unanswered: Vec<_> = outbox.held().map(draft_store::Recovery::of).collect();
        if text.is_empty() && files.is_empty() && parked.is_empty() && unanswered.is_empty() {
            return None;
        }
        // The newest prompt names the conversation its record was made for;
        // an empty chat names the one it is attached to now.
        let epoch = unanswered
            .last()
            .and_then(|recovery| recovery.epoch)
            .or(epoch);
        Some(draft_store::Record {
            attachments: files,
            draft: text.to_owned(),
            epoch,
            parked,
            target: target.clone(),
            unanswered,
            updated_ms: now_ms,
        })
    }
}

/// The words `drafted` holds for exactly `target`, when a composer was there
/// to hold them at all.
fn composed<'a>(drafted: &'a [draft_store::Drafted], target: &Target) -> &'a str {
    drafted
        .iter()
        .find(|drafted| drafted.target == *target)
        .map_or("", |held| held.text.as_str())
}

impl Chats {
    /// Hands the drafts store what this window's chats would lose when it
    /// ends. `drafted` carries the text each composer held this poll; a chat
    /// whose composer is not there yet keeps the words the file already has.
    pub(crate) fn save_drafts(
        &mut self,
        store: &mut draft_store::Store,
        drafted: &[draft_store::Drafted],
        now_ms: u64,
    ) -> draft_store::Result<()> {
        // Every chat's target is this window's to replace, so a discarded
        // prompt or a cleared draft leaves the file with the next save.
        let mut owned: Vec<Target> = self.panes.iter().map(|pane| pane.target.clone()).collect();
        let mut records = Vec::with_capacity(self.panes.len());
        for pane in &self.panes {
            if let Some(record) = pane.saved(composed(drafted, &pane.target), now_ms) {
                records.push(record);
            }
        }
        // A chat that left before this save kept what a person typed in its
        // composer alone, and the shelf still holds that composer, so its
        // record is made here rather than left at the words of an older poll.
        for retained in &self.retained {
            // A chat in the window speaks for its own target; nothing on the
            // shelf replaces a record the window is showing.
            if !retained.needs_save || self.panes.iter().any(|pane| pane.target == retained.target)
            {
                continue;
            }
            owned.push(retained.target.clone());
            if let Some(record) = retained.saved(composed(drafted, &retained.target), now_ms) {
                records.push(record);
            }
        }
        store.write(&owned, records, now_ms)?;
        // Only a successful save hands the record off to the store. Submitting
        // it as a live chat again would keep it from expiring.
        for retained in &mut self.retained {
            retained.needs_save = false;
        }
        Ok(())
    }

    /// The words each composer holds this poll, for a chat still in the window
    /// and one waiting for its first save on the shelf. A chat that left keeps
    /// what a person typed last in its composer alone, so a launch that ends
    /// before it returns must read the shelf too.
    pub(crate) fn drafted(&self, cx: &App) -> Vec<draft_store::Drafted> {
        self.panes
            .iter()
            .map(|pane| (&pane.target, &pane.composer))
            .chain(
                self.retained
                    .iter()
                    .filter(|retained| retained.needs_save)
                    .map(|retained| (&retained.target, &retained.composer)),
            )
            .filter_map(|(target, composer)| {
                composer.as_ref().map(|composer| draft_store::Drafted {
                    target: target.clone(),
                    text: composer.read(cx).text().to_owned(),
                })
            })
            .collect()
    }
}
