// ABOUTME: Seeds a chat pane holding a transcript for Briefing tests.
// ABOUTME: Attaches or withholds the link without a socket or a daemon behind it.
use super::{ChatPane, Chats, connection::Phase};
use crate::chat::{Result, Target};
use spaceport_chat_protocol::{Cursor, ServerMessage};

impl Chats {
    /// A chat attached to `transcript` for `target`, with no connection behind
    /// it, so a test reads a pending question without a scripted program.
    #[cfg(test)]
    pub(crate) fn seed_attached_for_test(
        &mut self,
        target: Target,
        transcript: spaceport_chat_protocol::Transcript,
    ) -> Result<()> {
        self.seed_for_test(target, transcript, Phase::Seeded)
    }

    /// A chat holding `transcript` whose link is not attached.
    #[cfg(test)]
    pub(crate) fn seed_unattached_for_test(
        &mut self,
        target: Target,
        transcript: spaceport_chat_protocol::Transcript,
    ) -> Result<()> {
        self.seed_for_test(target, transcript, Phase::Due)
    }

    /// A chat holding `transcript` whose link ended, so it is unavailable.
    #[cfg(test)]
    pub(crate) fn seed_unavailable_for_test(
        &mut self,
        target: Target,
        transcript: spaceport_chat_protocol::Transcript,
    ) -> Result<()> {
        self.seed_for_test(target, transcript, Phase::Ended)
    }

    /// Builds one seeded chat pane in `phase`, replacing a pane with its target
    /// so a test can redraw the same question.
    #[cfg(test)]
    fn seed_for_test(
        &mut self,
        target: Target,
        transcript: spaceport_chat_protocol::Transcript,
        phase: Phase,
    ) -> Result<()> {
        let mut pane = ChatPane::new(target.clone());
        pane.generation = 1;
        pane.phase = phase;
        pane.session.begin();
        pane.session.receive(ServerMessage::Welcome {
            agent: transcript.agent.clone(),
            pane: Some(pane.target.pane_id.clone()),
            questions: None,
            version: spaceport_chat_protocol::VERSION,
        })?;
        pane.session.receive(ServerMessage::Snapshot {
            cursor: Cursor::new_epoch(),
            transcript: Box::new(transcript),
        })?;
        pane.sync_view();
        if let Some(index) = self.panes.iter().position(|each| each.target == target) {
            self.panes[index] = pane;
        } else {
            self.panes.push(pane);
        }
        Ok(())
    }
}
