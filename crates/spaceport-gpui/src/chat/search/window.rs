// ABOUTME: The chat view's retained search hosted in the window: Find, keys, jump and refresh.
//! Where the chat's retained search meets the window: the Find commands, the
//! bar's keys, the jump the list takes to a hit and the explicit Refresh.
//!
//! The state itself, and what a key means to it, live in the module above
//! ([`super::ChatSearch`]); this module only reads the window's live picture of
//! the chat and asks that state, so nothing here scans or waits.

use super::{ChatPane, ChatStep, Field, copy_boot, live_owner};
use crate::{
    SpaceportWindow,
    i18n::fl,
    search_input::{self, SearchInput},
};
use gpui::{prelude::*, *};
use spaceport_chat_core::briefing_search::{Refresh, RetainedConversation};
use spaceport_chat_protocol::EntryId;
use spaceport_client::briefing_ranges::Origin;

/// Puts the list back at the reading position `anchor`, named by the entry
/// `reading` the list had at its top. The entry decides where the person
/// returns, wherever the list has moved it since the bar opened, and the offset
/// into it returns with it. When that entry is gone the list clamps to the
/// nearest later entry at the top, and failing that to the end of the list,
/// never to a hit. With no entry named, the saved top returns while the list
/// still holds that many rows.
fn restore_anchor(
    list: &ListState,
    keys: &[(EntryId, u64)],
    anchor: ListOffset,
    reading: Option<EntryId>,
) {
    let listed =
        |at: Option<EntryId>| at.and_then(|id| keys.iter().position(|(key, _)| *key == id));
    let place = if let Some(item_ix) = listed(reading) {
        // The entry the person was reading, at the offset into it the list had.
        ListOffset {
            item_ix,
            offset_in_item: anchor.offset_in_item,
        }
    } else if let Some(item_ix) =
        reading.and_then(|reading| keys.iter().position(|(key, _)| *key >= reading))
    {
        // The nearest later entry the program still lists takes its place.
        ListOffset {
            item_ix,
            offset_in_item: px(0.),
        }
    } else if reading.is_none() && anchor.item_ix < keys.len() {
        anchor
    } else {
        ListOffset {
            item_ix: keys.len(),
            offset_in_item: px(0.),
        }
    };
    list.scroll_to(place);
}

impl SpaceportWindow {
    /// The chat pane the Find commands act on: the chat that holds the
    /// keyboard, or the chat view drawn over the daemon's focused pane.
    pub(crate) fn focused_chat_pane(&self, window: &Window, cx: &App) -> Option<String> {
        if let Some(pane) = self.chats.panes().find(|pane| {
            pane.available()
                && !self.chats.raw(&pane.target.pane_id)
                && (pane.focus_handles(cx).any(|focus| focus.is_focused(window))
                    || pane.search.focused(window, cx)
                    || pane.menu_search_focused(window, cx))
        }) {
            return Some(pane.target.pane_id.clone());
        }
        let surface = self
            .live
            .surface
            .as_deref()
            .filter(|surface| surface.popup.is_none())?;
        let focused = self.live.snapshot.as_ref()?.focused_pane_id.as_deref()?;
        (self.chats.shown(focused) && surface.panes.iter().any(|pane| pane.pane_id == focused))
            .then(|| focused.to_owned())
    }

    /// Opens the chat's search bar, or returns to its field when it is already
    /// open. The bar reads the conversation the chat names and the copy of it
    /// retained now; a chat that names none says so in the bar.
    pub(crate) fn open_chat_search(
        &mut self,
        pane_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.chats.pane(pane_id) else {
            return;
        };
        if pane.search.is_open() {
            if let Some(input) = pane.search.input().cloned() {
                input.update(cx, |input, cx| {
                    let text = input.text().to_owned();
                    if !text.is_empty() {
                        input.set_text_selected(&text, cx);
                    }
                });
                let focus = input.read(cx).focus.clone();
                window.focus(&focus, cx);
                cx.notify();
            }
            return;
        }
        let anchor = pane.list.logical_scroll_top();
        let reading = pane
            .entry_keys()
            .get(
                anchor
                    .item_ix
                    .min(pane.entry_keys().len().saturating_sub(1)),
            )
            .map(|(id, _)| *id);
        let font = self.chat_font();
        let theme = self.theme.clone();
        let input = cx.new(|cx| {
            let mut field = SearchInput::new(cx);
            field.set_debug_selector("chat-search-field", cx);
            field.set_placeholder_with(|| fl!("chat-search-placeholder"), cx);
            field.set_appearance(font, theme, cx);
            field
        });
        let changed_pane = pane_id.to_owned();
        let changed = cx.subscribe(&input, move |this, input, _: &search_input::Changed, cx| {
            let term = input.read(cx).text().to_owned();
            this.set_chat_search_term(&changed_pane, term, cx);
        });
        let boot = self.live.snapshot.as_ref().map(|s| s.boot_id.clone());
        let now_ms = crate::chat::now_ms();
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        let owner = live_owner(pane, boot.as_deref());
        let attached = pane.attached();
        let stamp = (attached, pane.session.snapshots(), pane.session.keys());
        let retained = owner.as_ref().and_then(|owner| {
            RetainedConversation::read(
                owner.clone(),
                copy_boot(pane, boot.as_deref()),
                Origin::First,
                pane.session.transcript(),
                now_ms,
                attached,
            )
        });
        pane.search.begin(
            Field {
                input: input.clone(),
                _changed: changed,
            },
            anchor,
            reading,
            owner,
            retained,
            stamp,
        );
        let focus = input.read(cx).focus.clone();
        window.focus(&focus, cx);
        self.redraw_terminal(cx);
        cx.notify();
    }

    /// Asks the chat search over `pane_id` for the field's newest `term`.
    fn set_chat_search_term(&mut self, pane_id: &str, term: String, cx: &mut Context<Self>) {
        let boot = self.live.snapshot.as_ref().map(|s| s.boot_id.clone());
        let now_ms = crate::chat::now_ms();
        let changed = {
            let Some(pane) = self.chats.pane_mut(pane_id) else {
                return;
            };
            let live = live_owner(pane, boot.as_deref());
            let attached = pane.attached();
            let stamp = (attached, pane.session.snapshots(), pane.session.keys());
            let ChatPane {
                search, session, ..
            } = pane;
            // A term typed after replies arrived searches the conversation as
            // it is now, not the copy read when the bar opened: the copy is read
            // again first, and only when the transcript moved since then.
            search.reread(stamp, session.transcript(), attached, now_ms);
            search.ask(term, live.as_ref());
            true
        };
        if changed {
            self.redraw_terminal(cx);
            cx.notify();
        }
    }

    /// Steps the chat's search one hit toward `toward`, jumping the list to a
    /// hit the copy at hand still shows. A refused hit leaves the list where
    /// it was and shows why a Refresh is offered.
    pub(crate) fn step_chat_search(
        &mut self,
        pane_id: &str,
        toward: ChatStep,
        cx: &mut Context<Self>,
    ) {
        let boot = self.live.snapshot.as_ref().map(|s| s.boot_id.clone());
        let now_ms = crate::chat::now_ms();
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        let live = live_owner(pane, boot.as_deref());
        let attached = pane.attached();
        let stamp = (attached, pane.session.snapshots(), pane.session.keys());
        let entry = {
            let ChatPane {
                search, session, ..
            } = pane;
            search.step(
                toward,
                live.as_ref(),
                stamp,
                session.transcript(),
                attached,
                now_ms,
            )
        };
        if let Some(entry) = entry {
            match pane.entry_index(entry) {
                Some(item_ix) => {
                    pane.list.scroll_to(ListOffset {
                        item_ix,
                        offset_in_item: px(0.),
                    });
                    pane.glide.user_scrolled();
                }
                // The entry left the transcript between the scan and the jump:
                // a stale hit asks for a Refresh rather than moving anywhere.
                None => pane.search.refuse_step(Refresh::Evicted(entry)),
            }
        }
        self.redraw_terminal(cx);
        cx.notify();
    }

    /// Asks the same term again over the copy rebuilt from the transcript at
    /// hand, after the bar named a reason to.
    pub(crate) fn refresh_chat_search(&mut self, pane_id: &str, cx: &mut Context<Self>) {
        let boot = self.live.snapshot.as_ref().map(|s| s.boot_id.clone());
        let now_ms = crate::chat::now_ms();
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        let live = live_owner(pane, boot.as_deref());
        let attached = pane.attached();
        let read_boot = copy_boot(pane, boot.as_deref()).map(str::to_owned);
        let stamp = (attached, pane.session.snapshots(), pane.session.keys());
        let started = {
            let ChatPane {
                search, session, ..
            } = pane;
            search.refresh(
                live.as_ref(),
                read_boot.as_deref(),
                stamp,
                session.transcript(),
                attached,
                now_ms,
            )
        };
        if started {
            self.redraw_terminal(cx);
        }
        cx.notify();
    }

    /// Closes the chat's search bar, restoring the reading position it
    /// captured, and gives the pane its normal input back.
    fn close_chat_search(&mut self, pane_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        let anchor = pane.search.anchor();
        let reading = pane.search.reading();
        if let Some(anchor) = anchor {
            restore_anchor(&pane.list, pane.entry_keys(), anchor, reading);
            pane.glide.user_scrolled();
        }
        pane.search.close();
        let surface = pane.target.surface.clone();
        let input = pane.available().then(|| pane.input_focus(cx)).flatten();
        self.restore_chat_input(surface, input, window, cx);
        self.redraw_terminal(cx);
        cx.notify();
    }

    /// Polls every open chat search, so an answer a worker found draws on this
    /// tick without the window ever waiting on it.
    pub(crate) fn poll_chat_searches(&mut self) -> bool {
        let boot = self.live.snapshot.as_ref().map(|s| s.boot_id.clone());
        let mut changed = false;
        for pane in self.chats.panes_mut() {
            if !pane.search.is_open() {
                continue;
            }
            let live = live_owner(pane, boot.as_deref());
            changed |= pane.search.tick(live.as_ref());
        }
        changed
    }

    /// Takes the keys of the chat's search bar before the reader, composer and
    /// question form see them: Escape closes it and restores the reading
    /// position, and Enter or Shift-Enter steps while the field holds the
    /// keyboard. A printable key stays the field's own.
    pub(crate) fn chat_search_key(
        &mut self,
        pane_id: &str,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(pane) = self.chats.pane(pane_id) else {
            return false;
        };
        if !pane.search.is_open() {
            return false;
        }
        // A question review forms its own Escape and a header menu's search
        // field owns its keys while open.
        if pane.questions_focused(window, cx) || pane.menu_search_focused(window, cx) {
            return false;
        }
        let field = pane.search.focused(window, cx);
        if field
            && pane
                .search
                .input()
                .is_some_and(|input| input.read(cx).is_composing())
        {
            return false;
        }
        let modifiers = event.keystroke.modifiers;
        let plain = !modifiers.modified();
        let shift_only =
            modifiers.shift && !modifiers.control && !modifiers.alt && !modifiers.platform;
        let key = event.keystroke.key.as_str();
        let taken = if key == "escape" && plain {
            self.close_chat_search(pane_id, window, cx);
            true
        } else if field && key == "enter" && (plain || shift_only) {
            if self
                .chats
                .pane(pane_id)
                .is_some_and(|pane| pane.search.refresh_offered())
            {
                self.refresh_chat_search(pane_id, cx);
            } else {
                let toward = if shift_only {
                    ChatStep::Previous
                } else {
                    ChatStep::Next
                };
                self.step_chat_search(pane_id, toward, cx);
            }
            true
        } else {
            false
        };
        if taken {
            cx.stop_propagation();
            window.prevent_default();
        }
        taken
    }
}
