// ABOUTME: Holds the exact payload of each prompt this window submitted.
// ABOUTME: Keeps its delivery evidence and hands it back to a person on request.
//! A submitted prompt leaves the composer, so this holds what it carried: its
//! words, its files, and every part of the target it was addressed to, until
//! the program acknowledges it or a person takes it back. Nothing here is ever
//! sent again on its own. A prompt whose delivery is unknown, or that the
//! program refused, keeps its payload for as long as this window lives.

use super::{Target, session::Delivery};
use spaceport_chat_protocol::{Attachment, CommandId};
use std::{collections::VecDeque, path::PathBuf};

/// Unanswered prompts one chat keeps payloads for. Past it the oldest payload
/// a person has not taken back goes, so a chat cannot grow without a bound.
pub(crate) const MAX_UNANSWERED: usize = 8;

/// One submitted prompt, with everything putting it back needs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Submission {
    /// The files the prompt carried, exactly as they went out.
    pub(crate) attachments: Vec<Attachment>,
    /// When it was submitted, in Unix milliseconds, which is how long a
    /// restart keeps it for.
    pub(crate) created_ms: u64,
    /// How far its delivery got, from the evidence this window has.
    pub(crate) delivery: Delivery,
    /// The conversation epoch the program had when it was submitted, which is
    /// the one a saved record names for it.
    pub(crate) epoch: Option<uuid::Uuid>,
    pub(crate) id: CommandId,
    /// Every part of where the prompt was addressed: surface, route, pane, and
    /// program. A record is only ever restored into this same target.
    pub(crate) target: Target,
    /// The words the prompt carried, exactly as they went out.
    pub(crate) text: String,
}

impl Submission {
    /// Whether a person may still take this payload back: nothing was sent,
    /// the program refused it, or nothing proves whether it ran.
    fn unanswered(&self) -> bool {
        matches!(
            self.delivery,
            Delivery::NotSent | Delivery::Refused(_) | Delivery::Uncertain
        )
    }

    /// The files it carried, as the composer holds them.
    pub(crate) fn files(&self) -> Vec<PathBuf> {
        self.attachments
            .iter()
            .map(|attachment| PathBuf::from(&attachment.path))
            .collect()
    }
}

/// One payload a person may still take back, named by the exact prompt it
/// came from so an edit spends the one a browse showed and no other.
#[derive(Debug, PartialEq)]
pub(crate) struct Recalled {
    /// The files the prompt carried, as the composer holds them.
    pub(crate) files: Vec<PathBuf>,
    pub(crate) id: CommandId,
}

/// The prompts one chat submitted and has not seen accepted, oldest first.
#[derive(Debug, Default)]
pub(crate) struct Outbox {
    /// The payloads held, oldest first.
    pub(crate) submissions: VecDeque<Submission>,
}

impl Outbox {
    /// Takes ownership of one prompt, as it was submitted to `target`.
    pub(crate) fn hold(
        &mut self,
        target: &Target,
        epoch: Option<uuid::Uuid>,
        id: CommandId,
        text: String,
        attachments: Vec<Attachment>,
        created_ms: u64,
    ) {
        if self.submissions.len() >= MAX_UNANSWERED
            && let Some(oldest) = self.submissions.front().map(|held| held.id)
        {
            self.discard(oldest);
        }
        self.submissions.push_back(Submission {
            attachments,
            created_ms,
            delivery: Delivery::Pending,
            epoch,
            id,
            target: target.clone(),
            text,
        });
    }

    /// Takes back a prompt a previous launch saved as unanswered, as one this
    /// launch keeps for its person. Nothing here is ever sent again.
    pub(crate) fn restore(&mut self, submission: Submission) {
        if self.submissions.len() >= MAX_UNANSWERED
            && let Some(oldest) = self.submissions.front().map(|held| held.id)
        {
            self.discard(oldest);
        }
        self.submissions.push_back(submission);
    }

    /// Every payload a person may still take back, oldest first: one the
    /// program refused, or one nothing proves either way. A prompt still
    /// awaiting its answer is not one of these: it may yet run, so taking it
    /// back would put it in front of the program twice.
    #[cfg(test)]
    pub(crate) fn unanswered(&self) -> impl Iterator<Item = &Submission> {
        self.submissions.iter().filter(|held| held.unanswered())
    }

    /// Every payload this chat holds, oldest first, whichever stage its
    /// delivery reached. Submitting a prompt cleared the composer and the
    /// files beside it, so until the program answers, this is the only copy
    /// of them a restart could keep.
    pub(crate) fn held(&self) -> impl Iterator<Item = &Submission> {
        self.submissions.iter()
    }

    /// Applies what the session settled since the last poll. A prompt the
    /// program took leaves the box, since its payload belongs to the
    /// conversation now.
    pub(crate) fn apply(&mut self, concluded: Vec<(CommandId, Delivery)>) {
        for (id, delivery) in concluded {
            match delivery {
                Delivery::Accepted => self.submissions.retain(|held| held.id != id),
                Delivery::NotSent | Delivery::Refused(_) | Delivery::Uncertain => {
                    if let Some(held) = self.submissions.iter_mut().find(|held| held.id == id) {
                        held.delivery = delivery;
                    }
                }
                // Only a settled command is ever concluded.
                Delivery::Pending => {}
            }
        }
    }

    /// Concludes every prompt still waiting as its chat leaves the window.
    /// Nothing here can see an answer any more, so none of them is taken as
    /// accepted and none is kept as proven unsent: each waits for a person.
    pub(crate) fn abandon(&mut self) {
        for held in &mut self.submissions {
            if held.delivery == Delivery::Pending {
                held.delivery = Delivery::Uncertain;
            }
        }
    }

    /// The newest prompt this chat gave to `target`, which is the one a send
    /// that just returned made: the exact submit its recall comes back as.
    pub(crate) fn newest(&self, target: &Target) -> Option<CommandId> {
        self.submissions
            .iter()
            .rev()
            .find(|held| held.target == *target)
            .map(|held| held.id)
    }

    /// The payload the exact submit `id` carried, addressed to `target`,
    /// without taking anything. Recall reads this for each step it shows, so
    /// stepping past a payload and back reaches it again, and two prompts with
    /// the same words never trade files. A payload made for another surface,
    /// route, pane, or program is never shown, whatever its id.
    pub(crate) fn recalled(&self, target: &Target, id: CommandId) -> Option<Recalled> {
        let held = self
            .submissions
            .iter()
            .find(|held| held.target == *target && held.id == id && held.unanswered())?;
        Some(Recalled {
            files: held.files(),
            id: held.id,
        })
    }

    /// The payload for `text` as a person reads it, for a test that names a
    /// prompt by its words. The window never matches on words: it resolves a
    /// recall by the exact submit the prompt came from.
    #[cfg(test)]
    pub(crate) fn recalled_text(&self, target: &Target, text: &str) -> Option<Recalled> {
        let held = self
            .submissions
            .iter()
            .rev()
            .find(|held| held.target == *target && held.unanswered() && held.text == text)?;
        Some(Recalled {
            files: held.files(),
            id: held.id,
        })
    }

    /// Lets go of one prompt's payload without restoring it: the one `id`
    /// names, and no other whose words happen to match. It is how a shown
    /// payload is spent once, so it is never recalled with the same files
    /// again.
    pub(crate) fn discard(&mut self, id: CommandId) -> bool {
        let before = self.submissions.len();
        self.submissions.retain(|held| held.id != id);
        self.submissions.len() != before
    }
}
