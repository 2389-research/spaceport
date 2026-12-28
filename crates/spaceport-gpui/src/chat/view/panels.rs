//! What sits between the entries and the composer: structured questions,
//! permission requests, queued prompts, slash-command completions, the review
//! of an answer before it goes, and what became of one.

mod delivery;
mod questions;
mod review;

use super::{super::chats::ChatPane, super::queue::QueueFocus, Hues};
use crate::i18n::{Localize, fl};
use crate::{
    SpaceportWindow,
    config::corners,
    notifications::{safe_text, unsafe_char},
    window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_chat_protocol::{Command, CommandId, PermissionKind, QueueHold, Queued, assist};

/// Queued prompts in view at once; the list scrolls past them.
const QUEUE_ROWS: f32 = 3.5;
/// Characters of a queued prompt shown on its row.
const QUEUED: usize = 160;
/// Characters of an opened prompt drawn; the rest stays on the clipboard
/// for Copy.
const QUEUED_OPEN: usize = 4000;

impl SpaceportWindow {
    pub(super) fn render_chat_permissions(
        &self,
        chat: &ChatPane,
        cx: &mut Context<Self>,
    ) -> Vec<Div> {
        let theme = &self.theme;
        let hues = Hues::of(theme);
        chat.session
            .transcript()
            .permissions
            .iter()
            .map(|permission| {
                let buttons = permission
                    .options
                    .iter()
                    .enumerate()
                    .map(|(index, option)| {
                        let color = match option.kind {
                            kind if kind.allows() => hues.green,
                            PermissionKind::RejectOnce | PermissionKind::RejectAlways => hues.red,
                            _ => theme.foreground,
                        };
                        let pane_id = chat.target.pane_id.clone();
                        let command = Command::Answer {
                            option: option.id.clone(),
                            permission: permission.id,
                        };
                        div()
                            .id(("chat-answer", permission.id.0 * 64 + index as u64))
                            .debug_selector(move || format!("chat-answer-{index}"))
                            .flex_none()
                            .px(px(10.))
                            .py(px(3.))
                            .rounded(px(corners::CONTROL))
                            .border_1()
                            .border_color(rgb(color))
                            .text_color(rgb(color))
                            .cursor_pointer()
                            .hover(|button| button.bg(rgb(theme.active)))
                            .child(safe_text(&option.name, 60))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                this.chat_send(&pane_id, command.clone(), cx);
                            }))
                    });
                div()
                    .debug_selector(|| "chat-permission".into())
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .mx(px(12.))
                    .mb(px(6.))
                    .p(px(8.))
                    .rounded(px(corners::CONTROL))
                    .border_1()
                    .border_color(rgb(hues.yellow))
                    .bg(rgb(theme.surface))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(safe_text(&permission.title, 400)),
                    )
                    .child(div().flex().flex_wrap().gap(px(6.)).children(buttons))
            })
            .collect()
    }

    pub(super) fn render_chat_queue(
        &self,
        chat: &ChatPane,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let transcript = chat.session.transcript();
        let queued = &transcript.queued;
        let hold = transcript.hold;
        if queued.is_empty() && hold.is_none() {
            return None;
        }
        let rows: Vec<Div> = queued
            .iter()
            .enumerate()
            .map(|(index, prompt)| self.chat_queue_row(chat, index, prompt, cx))
            .collect();
        // A height-limited list that scrolls, so a long queue keeps every
        // prompt's withdraw button and never pushes the composer out.
        let row = self.chat_text_size() * 1.5 + 10.;
        let held = self.render_chat_queue_hold(chat, hold, cx);
        Some(
            div()
                .id("chat-queue")
                .debug_selector(|| "chat-queue".into())
                .flex_none()
                .flex()
                .flex_col()
                .max_h(px(row * QUEUE_ROWS))
                .overflow_y_scroll()
                .children(held)
                .children(rows),
        )
    }

    /// One queued prompt: a row a click, Enter or Space opens in place to its
    /// whole text and folds again, with removal beside it in both states.
    /// Reading and copying send nothing.
    fn chat_queue_row(
        &self,
        chat: &ChatPane,
        index: usize,
        prompt: &Queued,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = &self.theme;
        let pane_id = chat.target.pane_id.clone();
        let id = prompt.id;
        let expanded = chat.queue.is_open(id);
        let preview = safe_text(&prompt.text, QUEUED);
        let focus = chat.queue.focus(id);
        let toggle_pane = pane_id.clone();
        let activate_pane = pane_id.clone();
        let toggle = move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
            if let Some(pane) = this.chats.pane_mut(&toggle_pane) {
                pane.queue.toggle(id);
            }
            cx.notify();
        };
        let activate = move |this: &mut Self, cx: &mut Context<Self>| {
            if let Some(pane) = this.chats.pane_mut(&activate_pane) {
                pane.queue.toggle(id);
            }
            cx.notify();
        };
        let clicked = toggle.clone();
        let ring = spaceport_widgets::focus::ring(theme);
        let key_pane = pane_id.clone();
        let stop = QueueStop { id, copy: false };
        let header = crate::accessibility::expandable(
            div()
                .id(id.0)
                .debug_selector(move || format!("chat-queued-{index}"))
                .role(Role::Button)
                .aria_label(fl!("chat-queue-prompt", preview = preview.clone()))
                .when_some(focus, |row, focus| row.track_focus(&focus.row))
                .focus_visible(move |style| style.shadow(ring))
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |row| row.bg(rgb(theme.active)))
                .child(
                    div()
                        .flex_none()
                        .text_color(rgb(theme.muted))
                        .child(fl!("chat-queued")),
                )
                .child(div().flex_1().min_w_0().truncate().child(preview))
                .child(super::disclosure::chevron(expanded, theme))
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        return;
                    }
                    cx.stop_propagation();
                    clicked(this, window, cx);
                }))
                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                    this.queue_key(&key_pane, stop, event, activate.clone(), window, cx);
                })),
            expanded,
            cx.entity().downgrade(),
            toggle,
        );
        let remove = self.chat_queue_remove(index, id, &pane_id, cx);
        div()
            .flex_none()
            .flex()
            .flex_col()
            .mx(px(12.))
            .mb(px(4.))
            .rounded(px(corners::SMALL))
            .bg(rgb(theme.surface))
            // A press inside the row lets gpui's own focus listener on the
            // control under it run first, then stops the press before the chat
            // view hands the keyboard back to the composer on a click.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(2.))
                    .child(header)
                    .child(remove),
            )
            .children(expanded.then(|| self.chat_queue_open(chat, index, prompt, cx)))
    }

    /// The opened text under a queued prompt's row: the prompt wrapped and with
    /// its line breaks, the note when the drawn text stops before its end, and
    /// Copy for the complete prompt.
    fn chat_queue_open(
        &self,
        chat: &ChatPane,
        index: usize,
        prompt: &Queued,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = &self.theme;
        let (drawn, cut) = safe_lines(&prompt.text, QUEUED_OPEN);
        div()
            .debug_selector(move || format!("chat-queue-open-{index}"))
            .flex()
            .flex_col()
            .gap(px(4.))
            .min_w_0()
            .px(px(8.))
            .pb(px(6.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .child(self.chat_queue_copy(
                        &chat.target.pane_id,
                        index,
                        prompt,
                        chat.queue.focus(prompt.id),
                        cx,
                    ))
                    .children(cut.then(|| {
                        div()
                            .debug_selector(move || format!("chat-queue-cut-{index}"))
                            .text_size(self.chat_small_text())
                            .text_color(rgb(theme.subtext()))
                            .child(fl!("chat-queue-cut"))
                    })),
            )
            .child(div().min_w_0().child(drawn))
    }

    /// The control that copies a queued prompt's complete text. It is a tab
    /// stop, and Enter or Space on it copies as a click does.
    fn chat_queue_copy(
        &self,
        pane_id: &str,
        index: usize,
        prompt: &Queued,
        focus: Option<&QueueFocus>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        let ring = spaceport_widgets::focus::ring(theme);
        let label = fl!("chat-queue-copy");
        let aria = label.clone();
        let clicked = prompt.text.clone();
        let keyed = prompt.text.clone();
        let key_pane = pane_id.to_owned();
        let stop = QueueStop {
            id: prompt.id,
            copy: true,
        };
        div()
            .id(("chat-queue-copy", index))
            .debug_selector(move || format!("chat-queue-copy-{index}"))
            .role(Role::Button)
            .aria_label(aria)
            .when_some(focus, |button, focus| button.track_focus(&focus.copy))
            .focus_visible(move |style| style.shadow(ring))
            .flex_none()
            .px(px(8.))
            .py(px(2.))
            .rounded(px(corners::CONTROL))
            .bg(rgb(theme.active))
            .text_color(rgb(theme.text_on(theme.active)))
            .cursor_pointer()
            .hover(|button| button.opacity(0.8))
            .child(label)
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if matches!(event, ClickEvent::Keyboard(_)) {
                    return;
                }
                cx.stop_propagation();
                copy_queued_prompt(this, &clicked, cx);
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                this.queue_key(
                    &key_pane,
                    stop,
                    event,
                    |this, cx| {
                        copy_queued_prompt(this, &keyed, cx);
                    },
                    window,
                    cx,
                );
            }))
    }

    /// The control that withdraws one queued prompt. It stays its own control
    /// in both states, and is the only control here that sends.
    fn chat_queue_remove(
        &self,
        index: usize,
        id: CommandId,
        pane_id: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        let clicked = pane_id.to_owned();
        div()
            .id(("chat-unqueue", index))
            .debug_selector(move || format!("chat-unqueue-{index}"))
            .role(Role::Button)
            .aria_label(fl!("chat-queue-remove"))
            .flex_none()
            .size(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(corners::SMALL))
            .cursor_pointer()
            .hover(|button| button.bg(rgb(theme.active)))
            .child(
                svg()
                    .path("icons/close.svg")
                    .size(px(10.))
                    .text_color(rgb(theme.foreground)),
            )
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.unqueue_chat_prompt(&clicked, id, cx);
            }))
    }

    /// Withdraws the queued prompt `id` and forgets its open state.
    fn unqueue_chat_prompt(&mut self, pane_id: &str, id: CommandId, cx: &mut Context<Self>) {
        if let Some(chat) = self.chats.pane_mut(pane_id) {
            chat.queue.forget(id);
        }
        self.chat_send(pane_id, Command::Unqueue { id }, cx);
    }

    /// Answers the keys of a queue control that holds the keyboard: Enter and
    /// Space run `activate`, and Tab or Shift-Tab step to the next or previous
    /// control of the queue, or into the chat's input past either end.
    fn queue_key(
        &mut self,
        pane_id: &str,
        stop: QueueStop,
        event: &KeyDownEvent,
        activate: impl FnOnce(&mut Self, &mut Context<Self>),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = event.keystroke.modifiers;
        let plain = modifiers == Modifiers::default();
        let shift = modifiers == Modifiers::shift();
        match event.keystroke.key.as_str() {
            "enter" | "space" if plain => {
                cx.stop_propagation();
                window.prevent_default();
                if !event.is_held {
                    activate(self, cx);
                }
            }
            "tab" if plain || shift => {
                cx.stop_propagation();
                window.prevent_default();
                step_queue_focus(self, pane_id, stop, !shift, window, cx);
            }
            _ => {}
        }
    }

    /// Why the queue waits, with the buttons that resume it or drop it: a
    /// stopped turn, or an agent that needs the user to sign in first. Resume
    /// sends at once; Clear drops every queued prompt, so it arms on the first
    /// click and drops them only on a second one that names how many.
    fn render_chat_queue_hold(
        &self,
        chat: &ChatPane,
        hold: Option<QueueHold>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let hold = hold?;
        let theme = &self.theme;
        let hues = Hues::of(theme);
        let pane_id = chat.target.pane_id.clone();
        let (why, color) = match hold {
            QueueHold::Stopped => (fl!("chat-queue-paused"), theme.muted),
            QueueHold::SignIn => (fl!("chat-queue-needs-sign-in"), hues.yellow),
        };
        let queued: Vec<CommandId> = chat
            .session
            .transcript()
            .queued
            .iter()
            .map(|queued| queued.id)
            .collect();
        let armed = chat.clearing.armed(&queued);
        // One button of the bar, in `tint`, sending nothing by itself.
        let button = |id: &'static str, label: String, tint: u32| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .flex_none()
                .px(px(8.))
                .py(px(2.))
                .rounded(px(corners::SMALL))
                .border_1()
                .border_color(rgb(tint))
                .text_color(rgb(tint))
                .cursor_pointer()
                .hover(|button| button.bg(rgb(theme.active)))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(label)
        };
        let resume =
            button("chat-queue-resume", fl!("chat-queue-resume"), color).on_click(cx.listener({
                let pane = pane_id.clone();
                move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.chat_send(&pane, Command::ResumeQueue, cx);
                }
            }));
        let clears = if queued.is_empty() {
            // Nothing waits, so there is nothing to drop; the hold can still
            // flow again through Resume.
            Vec::new()
        } else if armed {
            // Keeping the queue and clearing it are both a click away, so a
            // stray click never drops the prompts the user meant to keep.
            let keep = button("chat-queue-clear-keep", fl!("chat-queue-clear-keep"), color)
                .on_click(cx.listener({
                    let pane = pane_id.clone();
                    move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        if let Some(chat) = this.chats.pane_mut(&pane) {
                            chat.clearing.disarm();
                        }
                        cx.notify();
                    }
                }));
            let confirm = button(
                "chat-queue-clear-confirm",
                fl!("chat-queue-clear-confirm", count = queued.len() as i64),
                hues.red,
            )
            .on_click(cx.listener({
                let pane = pane_id.clone();
                move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.chat_send(&pane, Command::ClearQueue, cx);
                }
            }));
            vec![keep, confirm]
        } else {
            vec![
                button("chat-queue-clear", fl!("chat-queue-clear"), color).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        if let Some(chat) = this.chats.pane_mut(&pane_id) {
                            chat.clearing.arm(queued.clone());
                        }
                        cx.notify();
                    },
                )),
            ]
        };
        Some(
            div()
                .debug_selector(|| "chat-queue-hold".into())
                .flex_none()
                .flex()
                .items_center()
                .gap(px(6.))
                .mx(px(12.))
                .mb(px(4.))
                .px(px(8.))
                .py(px(2.))
                .rounded(px(corners::SMALL))
                .bg(rgb(theme.surface))
                .child(div().flex_none().text_color(rgb(color)).child(why))
                .child(resume)
                .children(clears),
        )
    }

    /// The agent's slash commands the composer's text would complete to,
    /// over the composer; Tab or a click takes the selected one.
    pub(super) fn render_chat_completions(
        &self,
        chat: &ChatPane,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let theme = &self.theme;
        let text = chat.composer.as_ref()?.read(cx).text().to_owned();
        let found = assist::completions(chat.session.transcript(), &text);
        if found.is_empty() {
            return None;
        }
        let selected = chat.completion.min(found.len() - 1);
        let rows = found.into_iter().enumerate().map(|(index, command)| {
            let pane_id = chat.target.pane_id.clone();
            let name = command.name.clone();
            div()
                .id(("chat-completion", index))
                .debug_selector(move || format!("chat-completion-{index}"))
                .flex()
                .gap(px(8.))
                .px(px(8.))
                .py(px(2.))
                .rounded(px(corners::SMALL))
                .cursor_pointer()
                .when(index == selected, |row| row.bg(rgb(theme.active)))
                .hover(|row| row.bg(rgb(theme.active)))
                .child(
                    div()
                        .flex_none()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("/{}", safe_text(&command.name, 60))),
                )
                .children(command.hint.as_ref().map(|hint| {
                    div()
                        .flex_none()
                        .text_color(rgb(theme.muted))
                        .child(safe_text(hint, 60))
                }))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(theme.subtext()))
                        .child(safe_text(&command.description, 200)),
                )
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    this.complete_chat_command(&pane_id, &name, window, cx);
                }))
        });
        Some(
            div()
                .debug_selector(|| "chat-completions".into())
                .flex_none()
                .flex()
                .flex_col()
                .mx(px(12.))
                .mb(px(4.))
                .p(px(4.))
                .rounded(px(corners::CONTROL))
                .border_1()
                .border_color(rgb(theme.active))
                .bg(rgb(theme.surface))
                .children(rows),
        )
    }
}

/// One control of a queued prompt that can hold the keyboard: its row, or the
/// Copy under it while the row is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QueueStop {
    id: CommandId,
    copy: bool,
}

/// Moves the keyboard one control along the queue's rows from `stop`, or into
/// the chat's own input past either end.
fn step_queue_focus(
    this: &mut SpaceportWindow,
    pane_id: &str,
    stop: QueueStop,
    forward: bool,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) {
    let stops: Vec<QueueStop> = this
        .chats
        .pane(pane_id)
        .map(|pane| {
            pane.session
                .transcript()
                .queued
                .iter()
                .flat_map(|prompt| {
                    let row = QueueStop {
                        id: prompt.id,
                        copy: false,
                    };
                    let copy = QueueStop {
                        id: prompt.id,
                        copy: true,
                    };
                    if pane.queue.is_open(prompt.id) {
                        vec![row, copy]
                    } else {
                        vec![row]
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let next = stops
        .iter()
        .position(|each| *each == stop)
        .and_then(|index| {
            if forward {
                stops.get(index + 1).copied()
            } else {
                index
                    .checked_sub(1)
                    .and_then(|index| stops.get(index).copied())
            }
        })
        .and_then(|next| {
            let focus = this.chats.pane(pane_id)?.queue.focus(next.id)?;
            Some(if next.copy {
                focus.copy.clone()
            } else {
                focus.row.clone()
            })
        });
    match next {
        Some(focus) => window.focus(&focus, cx),
        None => this.focus_chat(pane_id, window, cx),
    }
}

/// `text` up to `limit` characters, keeping its line breaks and dropping the
/// control and direction-override characters [`safe_text`] refuses, and whether
/// any of it waits past the limit.
fn safe_lines(text: &str, limit: usize) -> (String, bool) {
    let mut drawn = String::with_capacity(text.len().min(limit));
    let mut cut = false;
    for (kept, c) in text
        .chars()
        .filter(|c| *c == '\n' || !unsafe_char(*c))
        .enumerate()
    {
        if kept == limit {
            cut = true;
            break;
        }
        drawn.push(c);
    }
    (drawn, cut)
}

/// Puts a queued prompt's complete text on the clipboard and says so in a
/// flash. Copying sends nothing to the program. A prompt past the client's
/// copy bound is refused with a warning, as every other copy of untrusted
/// text is.
fn copy_queued_prompt(this: &mut SpaceportWindow, text: &str, cx: &mut Context<SpaceportWindow>) {
    if text.len() > spaceport_client::text::MAX_COPY_BYTES {
        this.show_flash(
            Flash::warning(fl!(
                "chat-queue-not-copied",
                error = crate::Error::SelectionSize.localize()
            )),
            cx,
        );
        return;
    }
    cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
    this.show_flash(Flash::success(fl!("chat-queue-copied")), cx);
}
