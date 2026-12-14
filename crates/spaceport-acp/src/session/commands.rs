//! What clients ask for.

use acp::v1 as wire;
use spaceport_chat_protocol::{
    Attachment, Author, Change, Command, CommandId, MAX_ATTACHMENTS, MAX_PROMPT_SIZE, NoticeLevel,
    OptionValue, PermissionId, QueueHold, Queued, Rejection, Status, Turn,
};

use super::{ConnId, MAX_QUEUED, MAX_QUEUED_TEXT, Pending, Phase, Session, Update};

/// Whether the prompts `waiting` behind a turn have room for one more of
/// `text` bytes: the bound on what the queue holds, by count and by text.
fn queue_room(waiting: &[Queued], text: usize) -> bool {
    let held: usize = waiting.iter().map(|queued| queued.text.len()).sum();
    waiting.len() < MAX_QUEUED && held.saturating_add(text) <= MAX_QUEUED_TEXT
}

impl<R: FnMut(Update)> Session<R> {
    pub(super) fn command(&mut self, conn: ConnId, id: CommandId, command: Command) {
        if let Some((_, rejected)) = self.handled.iter().find(|(handled, _)| *handled == id) {
            let rejected = *rejected;
            return self.send_to(
                conn,
                spaceport_chat_protocol::ServerMessage::Ack { id, rejected },
            );
        }
        let rejected = match command {
            Command::Prompt { text, attachments } => self.prompt(id, text, attachments),
            Command::Cancel => self.cancel(),
            Command::Stop => self.stop(),
            Command::ClearQueue => {
                self.drop_queue();
                Ok(())
            }
            Command::ResumeQueue => {
                self.resume_queue();
                Ok(())
            }
            Command::Answer { option, permission } => self.answer(permission, &option),
            Command::AnswerQuestion { answer, question } => {
                self.answer_question(conn, question, answer)
            }
            Command::SetMode { id } => self.set_mode(id),
            Command::SetOption { id, value } => self.set_option(id, &value),
            Command::Unqueue { id } => self.unqueue(id),
            Command::SetAutoAccept { on } => {
                self.set_auto_accept(on);
                Ok(())
            }
        }
        .err();
        self.ack(conn, id, rejected);
    }

    fn prompt(
        &mut self,
        id: CommandId,
        text: String,
        attachments: Vec<Attachment>,
    ) -> Result<(), Rejection> {
        if text.trim().is_empty() && attachments.is_empty() {
            return Err(Rejection::EmptyPrompt);
        }
        if attachments.len() > MAX_ATTACHMENTS {
            return Err(Rejection::TooManyAttachments);
        }
        if !attachments.iter().all(crate::files::readable) {
            return Err(Rejection::UnknownFile);
        }
        if text.len() > MAX_PROMPT_SIZE {
            return Err(Rejection::PromptTooLong);
        }
        if !self.transcript.status.accepts_prompts() {
            return Err(Rejection::NotReady);
        }
        // The agent exited: it starts again, and the prompt waits for it.
        if matches!(self.transcript.status, Status::Exited { .. }) {
            if !self.restarts() {
                return Err(Rejection::NotReady);
            }
            self.restart()?;
        }
        // A held queue stays held: a prompt written after a stop waits
        // behind what the stop, or the sign-in, already holds there.
        if !self.phase.free() || self.transcript.hold.is_some() {
            let waiting = &self.transcript.queued;
            if !queue_room(waiting, text.len()) {
                return Err(Rejection::QueueFull);
            }
            let mut queued = self.transcript.queued.clone();
            queued.push(Queued {
                attachments,
                id,
                text,
            });
            self.queue_changed(queued);
            return Ok(());
        }
        if !self.send_prompt(&text, &attachments) {
            return Err(Rejection::AgentUnavailable);
        }
        Ok(())
    }

    /// Sends a prompt with its files, read now, and shows it in the
    /// transcript: the text with a line per file, then the pictures. Says
    /// whether the agent took it: a prompt that could not be queued leaves the
    /// transcript as it was, so nothing shows what never happened.
    fn send_prompt(&mut self, text: &str, attachments: &[Attachment]) -> bool {
        let Phase::Ready { session, .. } = &self.phase else {
            return false;
        };
        let session = session.clone();
        let prepared: Vec<_> = attachments
            .iter()
            .map(|attachment| (attachment, crate::files::prepare(attachment, self.accepts)))
            .collect();
        let mut shown = text.to_owned();
        for attachment in attachments {
            if !shown.is_empty() {
                shown.push('\n');
            }
            shown.push_str(spaceport_chat_protocol::ATTACHED);
            shown.push_str(attachment.name());
        }
        let mut blocks = Vec::with_capacity(prepared.len() + 1);
        if !text.trim().is_empty() {
            blocks.push(wire::ContentBlock::Text(wire::TextContent::new(text)));
        }
        let mut pictures = Vec::new();
        // The names of the pictures the request carries, in the order it
        // carries them: a report of ones left out names them by that order.
        let mut sent = Vec::new();
        let mut losses: Vec<(String, crate::files::Loss)> = Vec::new();
        for (attachment, item) in prepared {
            if let Some(image) = item.image {
                pictures.push(image);
                sent.push(attachment.name().to_owned());
            }
            if let Some(loss) = item.loss {
                losses.push((attachment.name().to_owned(), loss));
            }
            blocks.push(item.block);
        }
        let request = wire::PromptRequest::new(session, blocks);
        if !self.request("session/prompt", &request, Pending::Prompt) {
            self.sent_pictures.clear();
            return false;
        }
        self.sent_pictures = sent;
        let prompt = self.projector.prompt(&shown, attachments.len());
        self.emit(prompt);
        let pictures: Vec<Change> = pictures
            .into_iter()
            .map(|image| self.projector.image(Author::User, image))
            .collect();
        self.emit_all(pictures);
        // Said where it happened, so what the transcript shows of the files
        // and what the agent was given do not disagree.
        if !losses.is_empty() {
            self.notice(NoticeLevel::Warning, crate::files::unsent(&losses));
        }
        // Only a prompt the agent received names the chat.
        (self.report)(Update::Prompt(shown));
        self.phase.set_turn(Some(self.next_request));
        self.emit(Change::Turn {
            turn: Some(Turn {
                started_ms: super::now_ms(),
            }),
        });
        self.status(Status::Working);
        true
    }

    /// Sends the oldest queued prompt once the agent is free and the queue
    /// flows. It leaves the queue only once the agent has it, so one it
    /// cannot take is still named in a warning rather than lost.
    pub(super) fn next_queued(&mut self) {
        if !self.phase.free() || self.transcript.hold.is_some() {
            return;
        }
        let Some(next) = self.transcript.queued.first().cloned() else {
            return;
        };
        if !self.send_prompt(&next.text, &next.attachments) {
            return;
        }
        let mut queued = self.transcript.queued.clone();
        queued.remove(0);
        self.queue_changed(queued);
    }

    /// Ends the running turn and drops the prompts queued behind it, as it
    /// always has: an older client that sends this expects the queue gone.
    /// Nothing stays held either, so a chat it stopped takes prompts again.
    fn cancel(&mut self) -> Result<(), Rejection> {
        if self.phase.turn().is_none() && self.transcript.queued.is_empty() {
            return Err(Rejection::NotWorking);
        }
        self.clear_queue();
        self.hold_queue(None);
        self.resolve_all();
        self.interrupt()
    }

    /// Stops the running turn and holds the prompts behind it, which nothing
    /// sends until [`Command::ResumeQueue`]: unlike `Cancel`, no queued
    /// prompt is dropped. The requests the turn left open are declined, as
    /// `Cancel` declines them.
    fn stop(&mut self) -> Result<(), Rejection> {
        if self.phase.turn().is_none() {
            return Err(Rejection::NotWorking);
        }
        self.hold_queue(Some(QueueHold::Stopped));
        self.resolve_all();
        self.interrupt()
    }

    /// Lets the queue flow again and sends the oldest prompt it held back;
    /// the turn that stopped is over, or its end sends it instead.
    fn resume_queue(&mut self) {
        self.hold_queue(None);
        self.next_queued();
    }

    /// Asks the agent to end the running turn, which settles it later.
    fn interrupt(&mut self) -> Result<(), Rejection> {
        if self.phase.turn().is_none() {
            return Ok(());
        }
        if let Some(session) = self.phase.session().cloned()
            && let Err(error) = self
                .outbox
                .notify("session/cancel", &wire::CancelNotification::new(session))
        {
            self.fail(&error.to_string());
            return Err(Rejection::AgentUnavailable);
        }
        Ok(())
    }

    fn answer(&mut self, permission: PermissionId, option: &str) -> Result<(), Rejection> {
        let asked = self
            .asked
            .get(&permission)
            .ok_or(Rejection::UnknownPermission)?;
        if !asked.options.iter().any(|known| known == option) {
            return Err(Rejection::UnknownOption);
        }
        if !self.resolve(permission, Some(option)) {
            return Err(Rejection::AgentUnavailable);
        }
        Ok(())
    }

    fn set_mode(&mut self, mode: String) -> Result<(), Rejection> {
        let session = self.phase.session().cloned().ok_or(Rejection::NotReady)?;
        let known = self
            .transcript
            .modes
            .as_ref()
            .is_some_and(|modes| modes.available.iter().any(|known| known.id == mode));
        if !known {
            return Err(Rejection::UnknownMode);
        }
        let request = wire::SetSessionModeRequest::new(session, mode.clone());
        if !self.request("session/set_mode", &request, Pending::SetMode(mode)) {
            return Err(Rejection::AgentUnavailable);
        }
        Ok(())
    }

    fn set_option(&mut self, id: String, value: &OptionValue) -> Result<(), Rejection> {
        let session = self.phase.session().cloned().ok_or(Rejection::NotReady)?;
        let known = self
            .transcript
            .options
            .iter()
            .any(|option| option.id == id && option.accepts(value));
        if !known {
            return Err(Rejection::UnknownSetting);
        }
        let request = wire::SetSessionConfigOptionRequest::new(
            session,
            id,
            crate::project::option_value(value),
        );
        if !self.request("session/set_config_option", &request, Pending::SetOption) {
            return Err(Rejection::AgentUnavailable);
        }
        Ok(())
    }

    /// Turns auto-accepting on or off; turning it on also answers the
    /// requests already waiting.
    fn set_auto_accept(&mut self, on: bool) {
        if self.transcript.auto_accept != on {
            self.emit(Change::AutoAccept { on });
        }
        if on {
            let waiting: Vec<PermissionId> = self
                .transcript
                .permissions
                .iter()
                .map(|permission| permission.id)
                .collect();
            for permission in waiting {
                self.auto_answer(permission);
            }
        }
    }

    /// Answers `permission` with its allow option while auto-accepting;
    /// one that offers no way to allow it keeps waiting for a person.
    pub(super) fn auto_answer(&mut self, permission: PermissionId) {
        if !self.transcript.auto_accept {
            return;
        }
        let option = self
            .transcript
            .permissions
            .iter()
            .find(|asked| asked.id == permission)
            .and_then(|asked| asked.allow_option())
            .map(|option| option.id.clone());
        if let Some(option) = option {
            self.resolve(permission, Some(&option));
        }
    }

    fn unqueue(&mut self, id: CommandId) -> Result<(), Rejection> {
        let mut queued = self.transcript.queued.clone();
        let index = queued
            .iter()
            .position(|queued| queued.id == id)
            .ok_or(Rejection::UnknownQueued)?;
        queued.remove(index);
        self.queue_changed(queued);
        Ok(())
    }
}
