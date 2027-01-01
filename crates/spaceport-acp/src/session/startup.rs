//! The one wait the session puts a deadline on: the agent starting, which is
//! its handshake and the session it opens. A turn it is running is never
//! bounded — an agent that thinks for a long time is working, not stalled — so
//! only a request that starts the session is ever waited for with a deadline.

use spaceport_chat_protocol::{NoticeLevel, Status};

use super::{Pending, Session, Unsent, Update, now_ms};

/// How long the agent may take to answer one request that starts the session:
/// its handshake, a new session, or one it was asked to continue. Each gets its
/// own wait, so a long history replayed on `session/load` is not charged for
/// the handshake that came before it.
pub(super) const GRACE_MS: u64 = 20_000;

/// A startup request the agent has not answered, and the moment the session
/// stops waiting for it.
pub(super) struct Startup {
    /// When the wait runs out, in milliseconds since the Unix epoch.
    pub(super) deadline_ms: u64,
    /// The request whose answer would end the wait.
    pub(super) request: i64,
}

impl<R: FnMut(Update)> Session<R> {
    /// The moment the session next needs to look at its own clock, or `None`
    /// when nothing is waited for with a deadline. A running turn never is.
    pub(crate) fn wake_at(&self) -> Option<u64> {
        self.startup
            .as_ref()
            .map(|startup| startup.deadline_ms)
            .into_iter()
            .chain(self.pictures.deadline())
            .min()
    }

    /// Waits for the answer to the startup request `request` just sent, for
    /// [`GRACE_MS`] at most. A request made once the agent runs is not waited
    /// for at all.
    pub(super) fn await_startup(&mut self, request: i64, pending: &Pending) {
        if pending.stage().is_none() {
            return;
        }
        self.startup = Some(Startup {
            deadline_ms: now_ms().saturating_add(GRACE_MS),
            request,
        });
    }

    /// The startup request the session waited for was answered.
    pub(super) fn startup_settled(&mut self) {
        self.startup = None;
    }

    /// The session's own clock reached `now_ms`: a startup request the agent
    /// never answered stops being waited for.
    pub(super) fn deadline(&mut self, now_ms: u64) {
        let waited = self
            .startup
            .as_ref()
            .is_some_and(|startup| now_ms >= startup.deadline_ms);
        if waited {
            self.stalled();
        }
        self.poll_pictures(now_ms);
    }

    /// The agent never answered a startup request: not a turn that is slow, but
    /// no answer at all. What it received is unknown, so the chat stops
    /// waiting, keeps the prompts it accepted, and leaves starting the agent
    /// again to the next prompt. Nothing is started here and nothing is
    /// replayed: the request that went unanswered is forgotten, so an answer to
    /// it arriving later changes nothing.
    fn stalled(&mut self) {
        let Some(startup) = self.startup.take() else {
            return;
        };
        let Some(stage) = self.pending.get(&startup.request).and_then(Pending::stage) else {
            return;
        };
        // Starting again continues the session it had open, when it opened one.
        if let Some(open) = self.phase.session().map(|session| session.0.to_string()) {
            self.config.load = Some(open);
        }
        let summary = format!("{} did not answer {stage}.", self.config.agent);
        let restarts = self.restarts();
        // A prompt waits for the agent that starts again; in a chat that
        // cannot start it, each is named rather than lost, as when one exits.
        let unsent = if restarts { Unsent::Keep } else { Unsent::Drop };
        self.close(unsent);
        let advice = if restarts {
            "The next prompt starts it again, and the prompts waiting go with it."
        } else {
            "This chat cannot start it again."
        };
        let notice = self.projector.notice(
            NoticeLevel::Warning,
            format!("{summary} What it received is unknown. {advice}"),
        );
        self.emit(notice);
        self.status(Status::Exited {
            message: summary,
            restarts,
        });
    }
}
