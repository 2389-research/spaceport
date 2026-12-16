// ABOUTME: Draws what became of a reviewed answer, beside the draft it was reviewed from.
// ABOUTME: Says one ending per outcome, names it for a screen reader, and offers no retry.
//! The delivery result of a reviewed answer, as a form shows it beside the
//! draft the person read.
//!
//! [`Receipts::receipt`] answers which outcome belongs to the draft in hand and
//! nothing else: a receipt for another draft, one edited since its review or one
//! asked again under a reused id is never reported, so this draws the outcome of
//! the words the person confirmed. What it draws is the session's own
//! [`Delivery`], said whole and unaltered.
//!
//! # One ending, said once
//!
//! Each ending has its own words, so a person reads whether anything was
//! written rather than a phrase that could mean either:
//!
//! - [`Delivery::Accepted`]: the agent acknowledged the answer.
//! - [`Delivery::Uncertain`]: the answer was written once and nothing proves the
//!   agent received it.
//! - [`Delivery::NotSent`]: no writer took it before the connection ended, so it
//!   never arrived.
//! - [`Delivery::Refused`]: the agent refused it, in the session's own words
//!   ([`Localize::localize`]), because that refusal names which gate failed.
//!
//! [`Delivery::Pending`] is no result at all: an answer the agent has not
//! acknowledged yet draws nothing here, and its form says it waits.
//!
//! # A name for a screen reader, and no control
//!
//! The result is one live region: its name is the ending and its description is
//! the sentence under it, so a screen reader announces one outcome and not a
//! heading and a body read twice. A refusal is a [`Role::Alert`], because it
//! ended the answer, and the three settled endings are a [`Role::Status`].
//!
//! Nothing here retries, replays, resends or clears: a person whose answer did
//! not arrive reviews the draft again, and that review is checked once more
//! before anything is written. The component carries no control, so no click
//! here writes anything. It reads no clock, connection, terminal or store, and
//! names no request, command or session: the person reads the outcome of the
//! answer they confirmed, not an identifier they cannot act on.
//!
//! # Not yet drawn
//!
//! #755's reviewed stage
//! ([`Stage`](super::super::super::question_form::stage::Stage)) hands an answer
//! over and keeps its receipt, and no surface drives that stage yet: the form in
//! [`questions`](super::questions) still sends `Command::AnswerQuestion` itself.
//! Until that slice lands this component's own tests are its only caller.

use super::super::Hues;
use crate::chat::question_form::Card;
use crate::chat::question_form::receipts::Receipts;
use crate::i18n::{Localize, fl};
use crate::{SpaceportWindow, config::corners};
use gpui::{prelude::*, *};
use spaceport_chat_core::session::Delivery;

impl SpaceportWindow {
    /// What became of the answer the draft `card` holds, drawn beside it, or
    /// nothing while no outcome settled for that draft.
    ///
    /// The receipt is the one [`Receipts`] binds to this draft, so a draft
    /// edited past its review, replaced under the same id or asked in another
    /// epoch draws nothing rather than another draft's ending. `index` names
    /// the card the result stands under, so two cards keep two results.
    // #755's reviewed stage is what keeps a receipt.
    #[allow(
        dead_code,
        reason = "2026-12-16: #755's reviewed stage keeps the receipts; until it lands this component's own tests are its only caller"
    )]
    pub(in crate::chat) fn render_chat_delivery(
        &self,
        receipts: &Receipts,
        card: &Card,
        index: usize,
    ) -> Option<AnyElement> {
        let theme = &self.theme;
        let hues = Hues::of(theme);
        let delivery = receipts.receipt(card)?.delivery();
        // Each ending in its own words: the name a selector tells it by, the
        // role a screen reader announces, the title it says, the sentence under
        // it, and the line it stands in.
        let (name, role, title, detail, tint) = match delivery {
            Delivery::Accepted => (
                "accepted",
                Role::Status,
                fl!("chat-question-delivery-accepted"),
                fl!("chat-question-delivery-accepted-detail"),
                hues.green,
            ),
            Delivery::Uncertain => (
                "uncertain",
                Role::Status,
                fl!("chat-question-delivery-uncertain"),
                fl!("chat-question-delivery-uncertain-detail"),
                hues.yellow,
            ),
            Delivery::NotSent => (
                "not-sent",
                Role::Status,
                fl!("chat-question-delivery-not-sent"),
                fl!("chat-question-delivery-not-sent-detail"),
                hues.yellow,
            ),
            Delivery::Refused(refusal) => (
                "refused",
                Role::Alert,
                fl!("chat-question-delivery-refused"),
                refusal.localize(),
                hues.red,
            ),
            // A settled command is never pending: an answer the agent has not
            // acknowledged yet waits, and its form says so.
            Delivery::Pending => return None,
        };
        Some(
            div()
                .id(("chat-delivery", index as u64))
                .debug_selector(move || format!("chat-delivery-{index}-{name}"))
                .role(role)
                .aria_label(title.clone())
                .aria_description(detail.clone())
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(2.))
                .mx(px(12.))
                .mb(px(6.))
                .p(px(8.))
                .rounded(px(corners::CONTROL))
                .border_1()
                .border_color(rgb(tint))
                .bg(rgb(theme.surface))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(self.chat_text_size()))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(self.chat_small_text())
                        .text_color(rgb(theme.subtext()))
                        .child(detail),
                )
                .into_any_element(),
        )
    }
}
