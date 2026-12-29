// ABOUTME: Draws one prepared Briefing detail's catch-up, changes and gaps.
// ABOUTME: Reads the prepared detail by reference, so drawing marks nothing reviewed.
//! The detail one visit prepared, drawn for the person reading it: what the
//! source says the session asks of them now, when it last reported it, every
//! fact since their last check and every stretch of that time this client
//! cannot account for.
//!
//! The detail is prepared state (`Rc<Detail>`, from
//! [`Visit::prepare`](super::visit::Visit::prepare)), so drawing it asks no
//! daemon, opens no record, prepares no second detail and focuses, attaches to
//! or reads no terminal. It also marks nothing reviewed: the marker a person
//! advances belongs to [`Visit::review`](super::visit::Visit::review), and a
//! frame that drew a detail is not an acknowledgement of it. Drawing the same
//! detail twice therefore says the same thing twice and reads nothing.
//!
//! It reads no clock of its own either. Every age is taken at `now_ms`, the
//! caller's clock, and is worded exactly as the roster row's age is, so a row
//! and the detail of one session cannot disagree about when it was last
//! reported. The label's word is the roster's too: one
//! [`Attention`](spaceport_client::briefing_attention::Attention) has one
//! spelling in the app.
//!
//! # The states a detail keeps apart
//!
//! - **The catch-up** is the label the source reports, the last time it
//!   reported the session, and each [`Change`] since the person's last mark,
//!   oldest first. A status change is the daemon's own status word at the time
//!   it was read; an answer that listed no session says that instead of naming
//!   a status it never gave.
//! - **A quiet interval** (`Catchup::is_quiet`) is the only state in which the
//!   detail says nothing changed. An interval with no changes and a gap is a
//!   gap, not a quiet one.
//! - **A gap** is one [`Unknown`] reason stated in its own words: no history
//!   kept, a replaced record, a lost stretch, a stretch read without a fresh
//!   answer, or a newest reading the record does not hold. Each reason appears
//!   at most once and none of them reads as "nothing happened".
//! - **A stale detail** is one prepared from a reading whose link stopped
//!   refreshing ([`Link::Retained`]). Every fact below is then what the device
//!   last reported rather than what it says now, and the detail says so before
//!   the facts.
//!
//! # What it never says
//!
//! The name the caller has for the session is the only one drawn: an empty one
//! is stated as an unnamed agent rather than falling back to a pane id. The key
//! the session is identified by never reaches what the detail shows or
//! announces, and no word here is a claim about work the source did not report.
//! Nothing here offers an action, so a detail is read without the risk of
//! answering, marking or navigating by drawing it.

use super::{
    history::Detail,
    list::Link,
    roster_list::{age_text, attention_text},
};
use crate::{
    ago,
    config::{FontConfig, Theme},
    fonts::StyledFont,
    i18n::fl,
    sidebar::status_text,
};
use gpui::{prelude::*, *};
use spaceport_client::{
    briefing_catchup::{Change, Unknown},
    briefing_status::Age,
};
use std::rc::Rc;

/// What the detail draws with: the app's theme, its UI face and whether the
/// endpoint's connection still refreshes the reading the detail was prepared
/// from.
pub(crate) struct DetailLook<'a> {
    /// Whether the endpoint's link still refreshes the reading. A retained link
    /// is what makes the detail stale.
    pub(crate) link: Link,
    pub(crate) theme: &'a Theme,
    pub(crate) ui: &'a FontConfig,
}

/// Draws `detail`, one session's prepared catch-up, for a person reading it.
///
/// `name` is the caller's own word for the session, from facts this component
/// does not hold; `now_ms` is the caller's clock. Drawing reads the prepared
/// detail by reference only, so it marks nothing reviewed and prepares no
/// second detail: what the person acknowledges stays the visit's own act.
pub(crate) fn render(
    detail: &Rc<Detail>,
    look: &DetailLook<'_>,
    name: &str,
    now_ms: u64,
    question: Option<AnyElement>,
) -> impl IntoElement {
    let catchup = detail.catchup();
    let named = if name.is_empty() {
        fl!("briefing-row-unnamed")
    } else {
        name.to_owned()
    };
    let label = attention_text(catchup.label());
    let mut section = div()
        .id("briefing-detail")
        .debug_selector(|| "briefing-detail".into())
        .role(Role::Group)
        .aria_label(fl!(
            "briefing-detail-label",
            name = named.clone(),
            status = label.clone()
        ))
        .flex()
        .flex_col()
        .gap(px(2.))
        .text_font(look.ui)
        .text_size(px(look.ui.size))
        .text_color(rgb(look.theme.foreground))
        .child(heading(look, &named, &label));
    // The original question the chosen row's chat waits on, verbatim and read
    // only, before anything this client words itself — the retained banner
    // included, and then the catch-up facts it prepared.
    if let Some(question) = question {
        section = section.child(question);
    }
    // The link stopped refreshing, so every fact below is what the device last
    // reported rather than what it says now.
    if look.link == Link::Retained {
        section = section.child(statement(
            look,
            "briefing-detail-retained",
            fl!("briefing-retained"),
        ));
    }
    // When the device last reported the session, in the row's own words. The
    // fallback is the roster's too: a reading that answered without reporting
    // the session is about the time it was taken.
    let seen_ms = catchup
        .last_seen_ms()
        .unwrap_or_else(|| catchup.observed_at_ms());
    section = section.child(statement(
        look,
        "briefing-detail-observed",
        age_text(Age::of(seen_ms, now_ms)),
    ));
    if !catchup.changes().is_empty() {
        section = section.child(changes(catchup.changes(), look, now_ms));
    }
    // A quiet interval is the only state in which the detail says nothing
    // changed; an interval with no changes and a gap is stated below instead.
    if catchup.is_quiet() {
        section = section.child(statement(
            look,
            "briefing-detail-quiet",
            fl!("briefing-detail-quiet"),
        ));
    }
    for reason in catchup.unknown() {
        let (id, text) = gap(*reason);
        section = section.child(statement(look, id, text));
    }
    section
}

/// The session's name and what it asks of the person now.
fn heading(look: &DetailLook<'_>, name: &str, label: &str) -> impl IntoElement {
    div()
        .id("briefing-detail-heading")
        .debug_selector(|| "briefing-detail-heading".into())
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(name.to_owned()),
        )
        .child(
            div()
                .flex_none()
                .text_color(rgb(look.theme.subtext()))
                .child(label.to_owned()),
        )
}

/// Every fact the detail lists since the person's last check, oldest first.
fn changes(list: &[Change], look: &DetailLook<'_>, now_ms: u64) -> impl IntoElement {
    div()
        .id("briefing-detail-changes")
        .debug_selector(|| "briefing-detail-changes".into())
        .role(Role::List)
        .aria_label(fl!("briefing-detail-changes-label"))
        .flex()
        .flex_col()
        .gap(px(2.))
        .children(
            list.iter()
                .enumerate()
                .map(|(index, change)| change_line(*change, index, look, now_ms)),
        )
}

/// One change the detail lists: what the source reported and when this client
/// read it.
fn change_line(
    change: Change,
    index: usize,
    look: &DetailLook<'_>,
    now_ms: u64,
) -> impl IntoElement {
    let text = change_text(change, now_ms);
    div()
        .id(("briefing-detail-change", index))
        .debug_selector(move || format!("briefing-detail-change-{index}"))
        .role(Role::ListItem)
        .aria_label(text.clone())
        .px(px(8.))
        .py(px(4.))
        .text_size(px(look.ui.size - 1.))
        .text_color(rgb(look.theme.subtext()))
        .child(text)
}

/// One change as a line: the daemon's own status word for a report, or that it
/// did not list the session, each with the time this client read it.
fn change_text(change: Change, now_ms: u64) -> String {
    match change {
        Change::Status {
            observed_at_ms,
            status,
        } => fl!(
            "briefing-detail-change",
            status = status_text(status),
            reported = age_text(Age::of(observed_at_ms, now_ms))
        ),
        Change::Unlisted { observed_at_ms } => fl!(
            "briefing-detail-change-unlisted",
            read = read_text(observed_at_ms, now_ms)
        ),
    }
}

/// When this client read an answer that did not list the session.
fn read_text(at_ms: u64, now_ms: u64) -> String {
    match Age::of(at_ms, now_ms) {
        Age::Elapsed { ms } => fl!("briefing-detail-read", age = ago::text(ms / 1_000)),
        Age::Unstated => fl!("briefing-detail-read-unstated"),
    }
}

/// The element id and sentence for a stretch the detail cannot account for.
///
/// Every reason has its own words, and none of them says nothing happened.
fn gap(reason: Unknown) -> (&'static str, String) {
    match reason {
        Unknown::NoRecord => (
            "briefing-detail-no-record",
            fl!("briefing-detail-no-record"),
        ),
        Unknown::Replaced => ("briefing-detail-replaced", fl!("briefing-detail-replaced")),
        Unknown::Lost => ("briefing-detail-lost", fl!("briefing-detail-lost")),
        Unknown::NoAnswer => (
            "briefing-detail-no-answer",
            fl!("briefing-detail-no-answer"),
        ),
        Unknown::Unrecorded => (
            "briefing-detail-unrecorded",
            fl!("briefing-detail-unrecorded"),
        ),
    }
}

/// A sentence the detail states beside its changes.
fn statement(look: &DetailLook<'_>, id: &'static str, text: String) -> impl IntoElement {
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .role(Role::Label)
        .aria_label(text.clone())
        .px(px(8.))
        .py(px(2.))
        .text_size(px(look.ui.size - 1.))
        .text_color(rgb(look.theme.subtext()))
        .child(text)
}
