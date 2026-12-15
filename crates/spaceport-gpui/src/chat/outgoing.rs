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
    /// Whether a person may still take this payload back: the program refused
    /// it, or nothing proves whether it ran.
    fn unanswered(&self) -> bool {
        matches!(self.delivery, Delivery::Refused(_) | Delivery::Uncertain)
    }

    /// The files it carried, as the composer holds them.
    pub(crate) fn files(&self) -> Vec<PathBuf> {
        self.attachments
            .iter()
            .map(|attachment| PathBuf::from(&attachment.path))
            .collect()
    }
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

    /// Every payload still owed an answer, oldest first.
    pub(crate) fn unanswered(&self) -> impl Iterator<Item = &Submission> {
        self.submissions.iter().filter(|held| held.unanswered())
    }

    /// Applies what the session settled since the last poll. A prompt the
    /// program took leaves the box, since its payload belongs to the
    /// conversation now.
    pub(crate) fn apply(&mut self, concluded: Vec<(CommandId, Delivery)>) {
        for (id, delivery) in concluded {
            match delivery {
                Delivery::Accepted => self.submissions.retain(|held| held.id != id),
                Delivery::Refused(_) | Delivery::Uncertain => {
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

    /// Takes back the newest prompt addressed to `target` whose delivery was
    /// not confirmed and whose words are `text`, returning the files it
    /// carried. Recalling those words is how the whole prompt comes back: its
    /// words through the history, and its files here. A payload made for
    /// another surface, route, pane, or program is never taken, whatever the
    /// words are.
    pub(crate) fn recover_recalled(&mut self, target: &Target, text: &str) -> Option<Vec<PathBuf>> {
        let index = self
            .submissions
            .iter()
            .rposition(|held| held.target == *target && held.unanswered() && held.text == text)?;
        let held = self.submissions.remove(index)?;
        Some(held.files())
    }

    /// Lets go of one prompt's payload without restoring it. The bound in
    /// [`Self::hold`] is the only other way one leaves.
    pub(crate) fn discard(&mut self, id: CommandId) -> bool {
        let before = self.submissions.len();
        self.submissions.retain(|held| held.id != id);
        self.submissions.len() != before
    }
}
