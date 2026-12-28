// ABOUTME: Starts, watches, and ends one chat's connection to its program.
//! A chat's link to the program that owns its conversation: when the next
//! attempt is due, what a failed one means, and how a queued command reaches
//! the program while it is there. A connection that cannot be retried leaves
//! the pane showing its terminal.

use super::{ChatPane, Connect, FIRST_RETRY, LAST_RETRY, Link};
use crate::chat::{Error, MAX_FAILURES, Result, Source};
use spaceport_chat_protocol::{ClientMessage, Command};
use std::time::{Duration, Instant};

/// Where a chat's connection to its program stands.
pub(super) enum Phase {
    /// A failed attempt; connect again at this time.
    Backoff(Instant),
    /// Never connected; connect on the next reconcile.
    Due,
    /// Trying again cannot help, or the observed agent exited: no more
    /// attempts.
    Ended,
    /// Connected. Replacing the link drops it, which closes it.
    Linked(Link),
    /// A native fixture: no connection, and none is ever started.
    #[cfg(feature = "integration-test")]
    Preview,
    /// A test fixture holding a reading, attached with no connection behind it.
    #[cfg(test)]
    Seeded,
}

impl ChatPane {
    /// Whether the view can stand in for the pane's terminal: it has a
    /// transcript, and its program is reachable or only briefly away.
    pub(crate) fn available(&self) -> bool {
        self.session.synced() && !matches!(self.phase, Phase::Ended) && self.failures < MAX_FAILURES
    }

    pub(crate) fn attached(&self) -> bool {
        match self.phase {
            Phase::Linked(_) => self.session.live(),
            #[cfg(feature = "integration-test")]
            Phase::Preview => self.session.live(),
            #[cfg(test)]
            Phase::Seeded => self.session.live(),
            Phase::Backoff(_) | Phase::Due | Phase::Ended => false,
        }
    }

    #[cfg(test)]
    pub(crate) fn has_link(&self) -> bool {
        matches!(self.phase, Phase::Linked(_))
    }

    /// Whether to start a connection at `now`.
    pub(super) fn due(&self, now: Instant) -> bool {
        match self.phase {
            Phase::Backoff(at) => at <= now,
            Phase::Due => true,
            Phase::Ended | Phase::Linked(_) => false,
            #[cfg(feature = "integration-test")]
            Phase::Preview => false,
            #[cfg(test)]
            Phase::Seeded => false,
        }
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Queues `command` for the program. It waits for its acknowledgement
    /// either way, so a command sent while reconnecting goes out with the
    /// next connection.
    pub(crate) fn send(&mut self, command: Command) -> Result<()> {
        // A command from this window settles whatever Clear Queue waited for.
        self.clearing.disarm();
        let message = self.session.submit(command)?;
        // Only a prompt carries words and files, so only a prompt keeps a
        // record; every other command is answered by the transcript itself.
        if let ClientMessage::Command { command, id } = &message
            && let Command::Prompt { text, attachments } = command
        {
            let epoch = self.session.since().map(|cursor| cursor.epoch);
            self.outbox.hold(
                &self.target,
                epoch,
                *id,
                text.clone(),
                attachments.clone(),
                crate::chat::now_ms(),
            );
        }
        self.dispatch();
        self.settle_concluded();
        Ok(())
    }

    /// Queue success only transfers ownership to the writer. Its receipt
    /// distinguishes an unsent command from an uncertain delivery.
    pub(crate) fn dispatch(&mut self) {
        let Phase::Linked(link) = &self.phase else {
            return;
        };
        if link.stopped() {
            return;
        }
        for message in self.session.resend() {
            if let Err(error) = link.send(message) {
                link.stop(error);
                break;
            }
        }
    }

    pub(super) fn start(&mut self, now: Instant, connect: &mut Connect<'_>) {
        self.generation += 1;
        self.session.begin();
        match connect(&self.target, self.session.since()) {
            Ok(link) => self.phase = Phase::Linked(link),
            Err(error) => self.fail(&error, now),
        }
    }

    pub(super) fn fail(&mut self, error: &Error, now: Instant) {
        tracing::debug!(%error, pane = %self.target.pane_id, "Chat connection ended");
        // Ended unless a retry is set below; this drops and closes the link.
        self.phase = Phase::Ended;
        // Only a failure to attach can have ended the connection's transcript.
        if let Error::Attach(error) = error {
            self.session.lost(error);
        }
        // A write the connection lost settles here, as one a person may still
        // take back.
        self.settle_concluded();
        // An answer waiting on this connection was never acknowledged, so the
        // form is editable again rather than wedged on a pending submission.
        self.questions.stop_sending();
        // No window here: `poll_chats_with` gives the keyboard back to the
        // composer when the closed menu's search field held it.
        self.close_menu();
        if error.permanent()
            || (matches!(self.target.source, Source::Observed(_))
                && matches!(
                    error,
                    Error::Attach(spaceport_chat_core::Error::Bye(
                        spaceport_chat_protocol::ByeReason::Exiting
                    ))
                ))
        {
            return;
        }
        // A stream that stopped fitting is fetched again at once, as a
        // snapshot; anything else backs off.
        let delay = if error.desynced() {
            Duration::ZERO
        } else {
            self.failures = self.failures.saturating_add(1);
            FIRST_RETRY
                .saturating_mul(1 << self.failures.min(5))
                .min(LAST_RETRY)
        };
        self.phase = Phase::Backoff(now + delay);
    }
}
