//! Sharing: this instance's presence switch and ticket, and the peer claims a
//! poll stands on. Counts only: nothing here is a name, a pane, a path or a
//! command, and nothing here can connect to, type into or change a peer.
//!
//! The page draws the values it is handed and reports what a control asks
//! for through `on_report`; the window that owns the peer snapshot, the paste
//! field and every save answers it. The ticket field arrives as an element
//! because its caret and its text belong to the window.

use crate::look::SettingsLook;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_client::LocalNetworkAccess;
use spaceport_control_protocol::presence::{Counts, InstanceKey};
use spaceport_i18n::{FluentValue, message};
use spaceport_settings::catalog;
use spaceport_settings::corners;
use spaceport_settings::preferences::Preference;
use spaceport_widgets::direction::Logical;
use std::rc::Rc;

/// The message naming each section, control and state the page draws.
const INSTANCE: &str = "settings-sharing-section-instance";
const PEERS: &str = "settings-sharing-section-peers";
const OFF: &str = "settings-sharing-off";
const STATUS: &str = "settings-sharing-status";
const TICKET: &str = "settings-sharing-ticket";
const TICKET_NOTE: &str = "settings-sharing-ticket-note";
const TICKET_NOT_READY: &str = "settings-sharing-ticket-not-ready";
const COPY: &str = "settings-sharing-copy";
const ADD: &str = "settings-sharing-add";
const READ_ONLY: &str = "settings-sharing-read-only";
const CHIP_CLAIMED: &str = "settings-sharing-chip-claimed";
const COUNTS: &str = "settings-sharing-counts";
const COUNTS_STATES: &str = "settings-sharing-counts-states";
const WORKING: &str = "settings-sharing-working";
const BLOCKED: &str = "settings-sharing-blocked";
const DONE: &str = "settings-sharing-done";
const IDLE: &str = "settings-sharing-idle";
const UNKNOWN_AGENTS: &str = "settings-sharing-unknown-agents";
const RENEWS: &str = "settings-sharing-renews";
const CHIP_EXPIRED: &str = "settings-sharing-chip-expired";
const LAPSED_SECONDS: &str = "settings-sharing-lapsed-seconds";
const LAPSED_MINUTES: &str = "settings-sharing-lapsed-minutes";
const NONE_CLAIMING: &str = "settings-sharing-none-claiming";
const UNKNOWN_TITLE: &str = "settings-sharing-unknown-title";
const UNKNOWN_NOTE: &str = "settings-sharing-unknown-note";
const DENIED_TITLE: &str = "settings-sharing-denied-title";
const DENIED_NOTE: &str = "settings-sharing-denied-note";
const OPEN_SETTINGS: &str = "settings-sharing-open-settings";
const NO_PEERS: &str = "settings-sharing-no-peers";

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[
    ADD,
    BLOCKED,
    CHIP_CLAIMED,
    CHIP_EXPIRED,
    COPY,
    COUNTS,
    COUNTS_STATES,
    DENIED_NOTE,
    DENIED_TITLE,
    DONE,
    IDLE,
    INSTANCE,
    LAPSED_MINUTES,
    LAPSED_SECONDS,
    NO_PEERS,
    NONE_CLAIMING,
    OFF,
    OPEN_SETTINGS,
    PEERS,
    READ_ONLY,
    RENEWS,
    STATUS,
    TICKET,
    TICKET_NOTE,
    TICKET_NOT_READY,
    UNKNOWN_AGENTS,
    UNKNOWN_NOTE,
    UNKNOWN_TITLE,
    WORKING,
];

/// Whether this build offers the button that opens the system's Local Network
/// settings: only macOS asks for that permission, so only macOS has the pane.
const OFFERS_SETTINGS: bool = cfg!(target_os = "macos");

/// One peer's standing claim, as one row draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Claim {
    pub instance: InstanceKey,
    pub counts: Counts,
    pub renews_in: u64,
}

/// One peer's claim that lapsed, as one muted row draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lapsed {
    pub instance: InstanceKey,
    pub claimed_ago: u64,
}

/// What a control on the Sharing page asks the window to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Report {
    /// The switch turned this instance's presence sharing on or off.
    Preference(Preference),
    /// The paste field's text changed.
    Paste(String),
    /// The Add button asked for the field's ticket to be written to
    /// `share_peers`.
    AddPeer,
    /// Copy this launch's whole ticket text.
    CopyTicket,
    /// Open the system's Local Network settings (macOS).
    OpenLocalNetwork,
}

/// The values one render of the page draws.
#[derive(Clone, Copy)]
pub struct Values<'a> {
    /// Whether the controls may act now: the window is not saving, closing or
    /// quitting.
    pub enabled: bool,
    /// Whether this instance publishes its record and reads peers.
    pub sharing: bool,
    /// This instance's key, which names it in the status line and is skipped
    /// among the peer rows.
    pub instance: InstanceKey,
    /// This launch's ticket as the row shows it, shortened; the window holds
    /// the whole text the Copy control puts on the clipboard.
    pub ticket: Option<&'a str>,
    /// What the system said about the local network.
    pub connectivity: LocalNetworkAccess,
    /// The peer claims standing now.
    pub claims: &'a [Claim],
    /// The peer claims that lapsed since the last poll.
    pub lapsed: &'a [Lapsed],
    /// How many peers the last poll could not reach.
    pub unreachable: usize,
    /// Why the last Add was refused, in the window's words, if it was.
    pub refused: Option<&'a str>,
}

/// The rows the window draws itself, which the page places among its own.
pub struct Supplied {
    /// The ticket field the window keeps, with its placeholder and caret.
    pub field: AnyElement,
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// An instance key's first eight hex digits, as the page names it.
pub fn short_instance(instance: InstanceKey) -> String {
    let hex = instance.to_string();
    let mut short: String = hex.chars().take(8).collect();
    short.push('…');
    short
}

/// One claim's counts, as the CLI's own row writes them: every status at zero
/// is left out so a quiet peer reads short.
pub fn claim_counts(counts: Counts) -> String {
    let sessions = FluentValue::from(u64::from(counts.sessions));
    let agents = FluentValue::from(u64::from(
        counts.working + counts.blocked + counts.done + counts.idle + counts.unknown,
    ));
    let states: Vec<String> = [
        (counts.working, WORKING),
        (counts.blocked, BLOCKED),
        (counts.done, DONE),
        (counts.idle, IDLE),
        (counts.unknown, UNKNOWN_AGENTS),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, id)| message(id, &[("count", FluentValue::from(u64::from(count)))]))
    .collect();
    if states.is_empty() {
        message(COUNTS, &[("sessions", sessions), ("agents", agents)])
    } else {
        message(
            COUNTS_STATES,
            &[
                ("sessions", sessions),
                ("agents", agents),
                ("states", FluentValue::from(states.join(", "))),
            ],
        )
    }
}

/// How long before now a lapsed claim was last seen: seconds under a minute,
/// whole minutes after.
pub fn lapsed_line(claimed_ago: u64) -> String {
    if claimed_ago < 60 {
        message(
            LAPSED_SECONDS,
            &[("seconds", FluentValue::from(claimed_ago))],
        )
    } else {
        message(
            LAPSED_MINUTES,
            &[("minutes", FluentValue::from(claimed_ago / 60))],
        )
    }
}

/// When a standing claim lapses unless its peer renews it.
pub fn renews_line(renews_in: u64) -> String {
    message(RENEWS, &[("seconds", FluentValue::from(renews_in))])
}

/// The Unknown alert's line: how many peers the poll could not reach, or none
/// when the local network check itself could not run.
pub fn unknown_title(unreachable: usize) -> String {
    message(
        UNKNOWN_TITLE,
        &[("count", FluentValue::from(unreachable as u64))],
    )
}

/// The Sharing page: the switch, and while it is on the status line, this
/// launch's ticket and the peers this instance dials.
pub fn sharing(
    look: SettingsLook<'_>,
    values: Values<'_>,
    supplied: Supplied,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let page = div()
        .debug_selector(|| "settings-sharing".into())
        .flex()
        .flex_col()
        .min_w_0()
        .child(ui::section(look, &message(INSTANCE, &[]), None))
        .child(switch_row(look, &values, &on_report));
    if !values.sharing {
        return page
            .child(ui::note(look, message(OFF, &[])).debug_selector(|| "sharing-off".into()));
    }
    page.child(
        ui::note(look, status_line(values.instance))
            .id(ElementId::Name("sharing-status".into()))
            .debug_selector(|| "sharing-status".into())
            .role(Role::Group)
            .aria_label(status_line(values.instance)),
    )
    .child(ticket_row(look, &values, &on_report))
    .child(peers_section(look, &values, supplied, &on_report))
}

/// The line above the controls: sharing on says counts only, read-only, and
/// names this instance by its shortened key.
fn status_line(instance: InstanceKey) -> String {
    message(
        STATUS,
        &[("instance", FluentValue::from(short_instance(instance)))],
    )
}

/// Share this instance's presence: a switch, off until a person turns it on.
fn switch_row(
    look: SettingsLook<'_>,
    values: &Values<'_>,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let on_report = on_report.clone();
    let sharing = values.sharing;
    let enabled = values.enabled;
    ui::row(look, &catalog::SHARING_ENABLED).switch(
        ui::toggle(&look, "sharing-enabled-toggle", sharing, enabled).when(enabled, |toggle| {
            toggle.on_click(move |_, window, cx| {
                on_report(
                    Report::Preference(Preference::ShareEnabled(!sharing)),
                    window,
                    cx,
                );
            })
        }),
    )
}

/// This launch's ticket, with the Copy control that copies the whole text.
fn ticket_row(
    look: SettingsLook<'_>,
    values: &Values<'_>,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let on_report = on_report.clone();
    let shown = values
        .ticket
        .map_or_else(|| message(TICKET_NOT_READY, &[]), str::to_owned);
    let can_copy = values.enabled && values.ticket.is_some();
    let copy = ui::button(&look, "sharing-ticket-copy", message(COPY, &[]), can_copy).when(
        can_copy,
        |button| {
            button.on_click(move |_, window, cx| {
                on_report(Report::CopyTicket, window, cx);
            })
        },
    );
    ui::data_row(look, "sharing-ticket", message(TICKET, &[]))
        .description(shown)
        .control(copy)
        .control(ui::note(look, message(TICKET_NOTE, &[])))
}

/// Peers you dial: the paste field and Add button, the alerts and rows of the
/// state the poll is in, then the read-only stance.
fn peers_section(
    look: SettingsLook<'_>,
    values: &Values<'_>,
    supplied: Supplied,
    on_report: &Rc<OnReport>,
) -> Div {
    let claims: Vec<&Claim> = values
        .claims
        .iter()
        .filter(|claim| claim.instance != values.instance)
        .collect();
    let lapsed: Vec<&Lapsed> = values
        .lapsed
        .iter()
        .filter(|row| row.instance != values.instance)
        .collect();
    let denied = values.connectivity == LocalNetworkAccess::Denied;
    let unknown =
        !denied && (values.unreachable > 0 || values.connectivity == LocalNetworkAccess::Unknown);
    let quiet = !denied
        && !unknown
        && values.connectivity == LocalNetworkAccess::Allowed
        && values.unreachable == 0
        && claims.is_empty()
        && lapsed.is_empty();
    let mut section = div()
        .debug_selector(|| "sharing-peers".into())
        .flex()
        .flex_col()
        .min_w_0()
        .child(ui::section(look, &message(PEERS, &[]), None))
        .child(paste_row(look, values, supplied, on_report));
    if let Some(refused) = values.refused {
        section = section
            .child(ui::note(look, refused.to_owned()).debug_selector(|| "sharing-refused".into()));
    }
    if denied {
        section = section.child(denied_alert(look, values, on_report));
    } else if unknown {
        section = section.child(unknown_alert(look, values.unreachable));
    }
    if claims.is_empty() && !lapsed.is_empty() {
        section = section.child(
            ui::note(look, message(NONE_CLAIMING, &[]))
                .debug_selector(|| "sharing-none-claiming".into()),
        );
    }
    for (index, claim) in claims.iter().enumerate() {
        section = section.child(claim_row(look, index, claim));
    }
    for (index, row) in lapsed.iter().enumerate() {
        section = section.child(lapsed_row(look, index, row));
    }
    if quiet {
        section = section.child(
            ui::note(look, message(NO_PEERS, &[])).debug_selector(|| "sharing-no-peers".into()),
        );
    }
    section.child(
        ui::note(look, message(READ_ONLY, &[])).debug_selector(|| "sharing-read-only".into()),
    )
}

/// The paste field the window keeps and the Add button that writes its ticket.
fn paste_row(
    look: SettingsLook<'_>,
    values: &Values<'_>,
    supplied: Supplied,
    on_report: &Rc<OnReport>,
) -> Div {
    let on_report = on_report.clone();
    let enabled = values.enabled;
    div()
        .row()
        .items_center()
        .gap(px(8.))
        .py(px(8.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .debug_selector(|| "sharing-paste".into())
                .child(supplied.field),
        )
        .child(
            ui::button(&look, "sharing-add", message(ADD, &[]), enabled).when(enabled, |button| {
                button.on_click(move |_, window, cx| on_report(Report::AddPeer, window, cx))
            }),
        )
}

/// A peer's standing claim: a green dot, its short key and chip, its counts
/// and when it lapses.
fn claim_row(look: SettingsLook<'_>, index: usize, claim: &Claim) -> Stateful<Div> {
    let key = short_instance(claim.instance);
    let selector = format!("sharing-claim-{index}");
    let description = format!(
        "{} · {} · {}",
        message(CHIP_CLAIMED, &[]),
        claim_counts(claim.counts),
        renews_line(claim.renews_in),
    );
    let tracked = selector.clone();
    div()
        .id(ElementId::Name(selector.into()))
        .debug_selector(move || tracked.clone())
        .role(Role::Group)
        .aria_label(key.clone())
        .aria_description(description)
        .row()
        .items_start()
        .gap(px(8.))
        .py(px(8.))
        .border_b_1()
        .border_color(rgb(look.active))
        .child(dot(look, true))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .row()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_size(look.text(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(key),
                        )
                        .child(chip(look, message(CHIP_CLAIMED, &[]))),
                )
                .child(
                    div()
                        .text_size(look.text(11.))
                        .text_color(rgb(look.subtext()))
                        .child(claim_counts(claim.counts)),
                )
                .child(
                    div()
                        .text_size(look.text(11.))
                        .text_color(rgb(look.muted))
                        .child(renews_line(claim.renews_in)),
                ),
        )
}

/// A lapsed claim: a hollow dot, its short key and chip, and how long ago it
/// was last claimed.
fn lapsed_row(look: SettingsLook<'_>, index: usize, row: &Lapsed) -> Stateful<Div> {
    let key = short_instance(row.instance);
    let selector = format!("sharing-lapsed-{index}");
    let description = format!(
        "{} · {}",
        message(CHIP_EXPIRED, &[]),
        lapsed_line(row.claimed_ago),
    );
    let tracked = selector.clone();
    div()
        .id(ElementId::Name(selector.into()))
        .debug_selector(move || tracked.clone())
        .role(Role::Group)
        .aria_label(key.clone())
        .aria_description(description)
        .row()
        .items_start()
        .gap(px(8.))
        .py(px(8.))
        .border_b_1()
        .border_color(rgb(look.active))
        .child(dot(look, false))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .row()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_size(look.text(12.))
                                .text_color(rgb(look.muted))
                                .child(key),
                        )
                        .child(chip(look, message(CHIP_EXPIRED, &[]))),
                )
                .child(
                    div()
                        .text_size(look.text(11.))
                        .text_color(rgb(look.muted))
                        .child(lapsed_line(row.claimed_ago)),
                ),
        )
}

/// The dot a claim row starts with: filled green for a claim that stands,
/// hollow for one that lapsed.
fn dot(look: SettingsLook<'_>, filled: bool) -> Div {
    let dot = div().size(px(7.)).mt(px(5.)).rounded_full().border_1();
    if filled {
        let green = look.ink(look.palette[2]);
        dot.border_color(rgb(green)).bg(rgb(green))
    } else {
        dot.border_color(rgb(look.muted))
    }
}

/// A short inline badge beside a peer's key.
fn chip(look: SettingsLook<'_>, text: String) -> Div {
    div()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(corners::SMALL))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.background))
        .text_size(look.text(10.))
        .text_color(rgb(look.subtext()))
        .child(text)
}

/// The frame both alerts draw in: a group a screen reader reads as its title,
/// with its note as the help after it.
fn alert(look: SettingsLook<'_>, id: &'static str, title: String, note: String) -> Stateful<Div> {
    div()
        .id(ElementId::Name(id.into()))
        .debug_selector(move || id.to_owned())
        .role(Role::Group)
        .aria_label(title)
        .aria_description(note)
        .flex()
        .flex_col()
        .gap(px(4.))
        .mt(px(8.))
        .p(px(10.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
}

/// A poll that could not reach its peers or could not run: never an empty
/// list, and never a zero count.
fn unknown_alert(look: SettingsLook<'_>, unreachable: usize) -> Stateful<Div> {
    let title = unknown_title(unreachable);
    let note = message(UNKNOWN_NOTE, &[]);
    alert(look, "sharing-unknown", title.clone(), note.clone())
        .child(
            div()
                .text_size(look.text(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(ui::note(look, note))
}

/// macOS refused the local network: its own state with the way to fix it.
fn denied_alert(
    look: SettingsLook<'_>,
    values: &Values<'_>,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let title = message(DENIED_TITLE, &[]);
    let note = message(DENIED_NOTE, &[]);
    let alert = alert(look, "sharing-denied", title.clone(), note.clone())
        .child(
            div()
                .text_size(look.text(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(ui::note(look, note));
    if !OFFERS_SETTINGS {
        return alert;
    }
    let on_report = on_report.clone();
    let enabled = values.enabled;
    alert.child(
        ui::button(
            &look,
            "sharing-open-settings",
            message(OPEN_SETTINGS, &[]),
            enabled,
        )
        .when(enabled, |button| {
            button.on_click(move |_, window, cx| {
                on_report(Report::OpenLocalNetwork, window, cx);
            })
        }),
    )
}

#[cfg(test)]
mod tests;
