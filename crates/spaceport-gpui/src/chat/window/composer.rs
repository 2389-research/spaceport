// ABOUTME: Gives each chat its saved words and the composer that shows them.
// ABOUTME: Restores a launch's drafts, styles and fills the composers, then saves them.
//! The window's per-chat passes over text a person would lose: what an
//! earlier launch saved, what each composer holds and shows this poll, and
//! what this launch keeps for the next one. The state lives in
//! [`super::super::draft_store`] and each pane's own fields; nothing here
//! connects to a program.

use super::ChatInput;
use crate::SpaceportWindow;
use crate::chat::{chats::ChatPane, draft_store::Store};
use crate::i18n::fl;
use crate::multiline_input::MultilineInput;
use gpui::{App, Context, prelude::*};
use spaceport_chat_protocol::{Status, assist};

impl SpaceportWindow {
    /// Hands the drafts file what every live window's chats hold, for a launch
    /// that is ending: the last poll may be behind the words typed since it.
    /// A window of any other root view keeps no chat drafts and is passed
    /// over. The store fits the batch only after this traversal returns.
    pub(crate) fn save_every_chat_draft(cx: &mut App, now_ms: u64) {
        for window in cx.windows() {
            let _ = window.update(cx, |root, _, cx| {
                let Ok(view) = root.downcast::<SpaceportWindow>() else {
                    return;
                };
                cx.global_mut::<Store>().begin_quit_batch();
                view.update(cx, |view, cx| view.save_chat_drafts_at(cx, now_ms));
            });
        }
    }

    /// GPUI removes a closed window from the quit pass before it releases the
    /// root view. The view still owns the composers here, even on last close.
    pub(crate) fn save_chat_drafts_on_release(cx: &Context<Self>) {
        cx.on_release(|view, cx| {
            if Store::of(cx).is_some_and(|store| !store.is_quitting()) {
                view.save_chat_drafts(cx);
            }
        })
        .detach();
    }

    /// Takes back the drafts a previous launch saved. A chat restores its own
    /// words before anything makes its composer, so no composer is ever drawn
    /// blank over words a person already wrote and are then replaced under
    /// their hands.
    pub(super) fn restore_chat_drafts(&mut self, cx: &mut Context<Self>, now_ms: u64) -> bool {
        let Some(store) = Store::of(cx) else {
            return false;
        };
        self.chats.restore_drafts(store, now_ms)
    }

    /// Keeps every chat's composer styled, holding the words a previous launch
    /// saved, and keyboard-ready, says whether anything shown changed.
    pub(super) fn sync_chat_composers(&mut self, cx: &mut Context<Self>, now_ms: u64) -> bool {
        let mut changed = false;
        let font = self.chat_font();
        let theme = self.theme.clone();
        for pane in self.chats.panes_mut() {
            if !pane.available() {
                continue;
            }
            pane.text_focus.get_or_insert_with(|| {
                changed = true;
                cx.focus_handle()
            });
            match pane.input() {
                ChatInput::Composer => {}
                // An observed live agent still owns its original terminal
                // editor below the rich conversation. It needs no second
                // composer and must retain normal terminal focus and IME.
                ChatInput::Terminal => {
                    pane.read_only_focus = None;
                    continue;
                }
                ChatInput::ReadOnly => {
                    pane.read_only_focus.get_or_insert_with(|| {
                        changed = true;
                        cx.focus_handle()
                    });
                    continue;
                }
            }
            let composer = pane
                .composer
                .get_or_insert_with(|| {
                    changed = true;
                    cx.new(MultilineInput::new)
                })
                .clone();
            // A draft a previous launch saved comes back into this composer,
            // which nothing has typed in yet. Its caret goes to the end, as it
            // would be after typing it.
            if let Some(draft) = pane.draft.take() {
                composer.update(cx, |input, cx| input.set_text_at(&draft, draft.len(), cx));
                changed = true;
            }
            let accepts = pane.session.transcript().status.accepts_prompts();
            // An agent that exited starts again with the next prompt.
            let restarts = matches!(
                pane.session.transcript().status,
                Status::Exited { restarts: true, .. }
            )
            .then(|| pane.session.transcript().agent.clone());
            // The selected command shows as ghost text after the typed name.
            let text = composer.read(cx).text().to_owned();
            let buttons = pane.buttons(&text);
            if pane.buttons != buttons {
                pane.buttons = buttons;
                changed = true;
            }
            let found = assist::completions(pane.session.transcript(), &text);
            if pane.completion >= found.len() {
                pane.completion = 0;
            }
            let ghost = found
                .get(pane.completion)
                .and_then(|command| command.name.strip_prefix(text.get(1..).unwrap_or("")))
                .map(str::to_owned);
            composer.update(cx, |input, cx| {
                input.set_completion(ghost, cx);
                input.set_appearance(font.clone(), theme.clone(), cx);
                input.set_placeholder_with(
                    move || {
                        if let Some(agent) = &restarts {
                            fl!("chat-composer-restart", agent = agent.as_str())
                        } else if accepts {
                            fl!("chat-composer-placeholder")
                        } else {
                            fl!("chat-composer-closed")
                        }
                    },
                    cx,
                );
            });
            // A pending question's draft is kept across a lost connection and
            // a reconcile, and dropped once its request is answered.
            let ChatPane {
                session, questions, ..
            } = pane;
            let epoch = session.since().map(|cursor| cursor.epoch);
            changed |= questions.sync(&session.transcript().questions, epoch, &font, &theme, cx);
            changed |= questions.invalidate_reviews(now_ms);
        }
        changed
    }

    /// Hands the drafts file what each composer holds: the words a person
    /// would lose if this launch ended now. It reads each pane as it stands
    /// and changes nothing, so a poll landing between a paste and its send
    /// leaves the prompt they are writing the same as it found it. A window
    /// saves once more on close or in the store's quit pass, whichever comes first.
    pub(super) fn save_chat_drafts(&mut self, cx: &mut App) {
        self.save_chat_drafts_at(cx, super::super::now_ms());
    }

    pub(super) fn save_chat_drafts_at(&mut self, cx: &mut App, now_ms: u64) {
        let drafted = self.chats.drafted(cx);
        let Some(store) = Store::of_mut(cx) else {
            return;
        };
        if let Err(error) = self.chats.save_drafts(store, &drafted, now_ms) {
            tracing::debug!(%error, "Cannot save the chat drafts");
        }
    }
}
