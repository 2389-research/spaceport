//! The agent started its conversation over in place, as Claude Code does on
//! `/clear`: the transcript says so, the context meter empties, and the
//! session it continues in becomes the one shown and resumed.

use acp::v1 as wire;
use serde_json::Value;
use spaceport_chat_protocol::{Change, NoticeLevel, Usage};

use super::{Session, Update};
use crate::{harness::reset::Reset, project};

impl<R: FnMut(Update)> Session<R> {
    pub(super) fn conversation_reset(&mut self, params: Value) {
        let Ok(reset) = serde_json::from_value::<Reset>(params) else {
            return;
        };
        if self
            .phase
            .session()
            .is_none_or(|ours| *ours.0 != *reset.session_id)
        {
            return;
        }
        // Everything the conversation that ended left in flight is stale: the
        // agent hears each request it still waits on cancelled, and an answer
        // that arrives later is refused rather than answered into the cleared
        // conversation. The words above stay, because the chat still has them.
        self.next_generation();
        if let Some(new) = reset.new_session_id {
            self.replace_session(new);
        }
        if let Some(usage) = self.transcript.usage.clone() {
            self.emit(Change::Usage {
                usage: Some(Usage { used: 0, ..usage }),
            });
        }
        self.notice(
            NoticeLevel::Info,
            format!(
                "Context cleared: {} no longer sees the conversation above.",
                self.config.agent
            ),
        );
    }

    /// The agent continues in session `new` from now: its messages name it,
    /// and a resume keeps this chat in it rather than in the one it left.
    fn replace_session(&mut self, new: String) {
        let session = wire::SessionId::new(new.as_str());
        self.phase.replaced(session.clone());
        let mut info = project::session(&session, &self.config.cwd);
        info.title = self
            .transcript
            .session
            .as_ref()
            .and_then(|session| session.title.clone());
        self.emit(Change::Session {
            session: Some(info),
        });
    }
}
