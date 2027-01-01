//! The Sharing page on its own: the states it draws, the rows and alerts each
//! one shows, what its controls report, that its own instance is never a peer
//! row, and that every id it names is a message.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// This instance's key, which no peer row ever draws.
const ME: [u8; 32] = [7; 32];
/// A peer's key: its first eight hex digits are `4545…`.
const PEER: [u8; 32] = [0x45; 32];

fn key(bytes: [u8; 32]) -> InstanceKey {
    InstanceKey::from_bytes(bytes)
}

fn counts(sessions: u32, working: u32, done: u32, idle: u32) -> Counts {
    Counts {
        sessions,
        working,
        done,
        idle,
        ..Counts::default()
    }
}

/// The words without the bidi isolates Fluent wraps every placeable in.
fn plain(text: &str) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

/// The values one render draws, owned so a harness can hold them.
struct Page {
    enabled: bool,
    sharing: bool,
    instance: InstanceKey,
    ticket: Option<String>,
    connectivity: LocalNetworkAccess,
    claims: Vec<Claim>,
    lapsed: Vec<Lapsed>,
    unreachable: usize,
    refused: Option<String>,
}

impl Page {
    /// Sharing on with nothing claimed, allowed connectivity and no ticket.
    fn on() -> Self {
        Self {
            enabled: true,
            sharing: true,
            instance: key(ME),
            ticket: None,
            connectivity: LocalNetworkAccess::Allowed,
            claims: Vec::new(),
            lapsed: Vec::new(),
            unreachable: 0,
            refused: None,
        }
    }

    /// The shipped state: sharing off.
    fn off() -> Self {
        Self {
            sharing: false,
            ..Self::on()
        }
    }

    fn values(&self) -> Values<'_> {
        Values {
            enabled: self.enabled,
            sharing: self.sharing,
            instance: self.instance,
            ticket: self.ticket.as_deref(),
            connectivity: self.connectivity,
            claims: &self.claims,
            lapsed: &self.lapsed,
            unreachable: self.unreachable,
            refused: self.refused.as_deref(),
        }
    }
}

/// A page that records every report its controls make.
struct Harness {
    reports: Rc<RefCell<Vec<Report>>>,
    page: Page,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let reports = self.reports.clone();
        let values = self.page.values();
        div().size_full().p(px(20.)).child(sharing(
            look,
            values,
            Supplied {
                field: div()
                    .debug_selector(|| "sharing-paste-field".into())
                    .into_any_element(),
            },
            move |report, _, _| reports.borrow_mut().push(report),
        ))
    }
}

/// The page with `page`, drawn with accessibility on so its readable labels
/// and descriptions are read too.
fn harness(
    cx: &mut TestAppContext,
    page: Page,
) -> (Rc<RefCell<Vec<Report>>>, &mut VisualTestContext) {
    let reports = Rc::new(RefCell::new(Vec::new()));
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        page,
    });
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(960.), px(1400.)));
    drawn_tree(cx);
    (reports, cx)
}

/// The last frame's accessibility tree: every label and description the page
/// reads out, without the bidi isolates around placeables.
fn drawn_tree(cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    plain(&tree)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    cx.run_until_parked();
}

/// The last report, taken off the list.
fn reported(reports: &Rc<RefCell<Vec<Report>>>) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// Sharing off draws the switch, hides the whole peers section, and the
/// switch reports turning sharing on.
#[gpui::test]
fn the_off_page_hides_the_peers_section_and_reports_the_switch(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, Page::off());
    assert!(cx.debug_bounds("sharing-enabled").is_some());
    assert!(cx.debug_bounds("sharing-off").is_some());
    assert!(
        cx.debug_bounds("sharing-peers").is_none(),
        "off reads no peer"
    );
    assert!(cx.debug_bounds("sharing-status").is_none());
    assert!(cx.debug_bounds("sharing-ticket").is_none());
    assert!(cx.debug_bounds("sharing-read-only").is_none());
    click(cx, "sharing-enabled-toggle");
    assert_eq!(
        reported(&reports),
        Some(Report::Preference(Preference::ShareEnabled(true)))
    );
}

/// Sharing on draws the status, the ticket with Copy, the paste field with
/// Add and the read-only stance, and each control reports what it asks for.
#[gpui::test]
fn the_on_page_draws_the_ticket_field_and_controls(cx: &mut TestAppContext) {
    let page = Page {
        ticket: Some("4545c19f…7e4b@192.168.23.57:56813".into()),
        ..Page::on()
    };
    let (reports, cx) = harness(cx, page);
    assert!(cx.debug_bounds("sharing-off").is_none());
    assert!(cx.debug_bounds("sharing-read-only").is_some());
    assert!(cx.debug_bounds("sharing-paste").is_some());
    let tree = drawn_tree(cx);
    assert!(
        tree.contains(&format!(
            "Sharing · counts only · read-only · instance {}",
            short_instance(key(ME))
        )),
        "{tree}"
    );
    assert!(tree.contains("Your ticket"), "{tree}");
    assert!(tree.contains("4545c19f…7e4b@192.168.23.57:56813"), "{tree}");

    click(cx, "sharing-ticket-copy");
    assert_eq!(reported(&reports), Some(Report::CopyTicket));
    click(cx, "sharing-add");
    assert_eq!(reported(&reports), Some(Report::AddPeer));
}

/// A page sharing on turns it off through the same switch.
#[gpui::test]
fn the_switch_reports_turning_sharing_off(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, Page::on());
    click(cx, "sharing-enabled-toggle");
    assert_eq!(
        reported(&reports),
        Some(Report::Preference(Preference::ShareEnabled(false)))
    );
}

/// One standing claim is one row: its short key, the claimed chip, its counts
/// and when it renews.
#[gpui::test]
fn a_standing_claim_draws_its_counts_and_renewal(cx: &mut TestAppContext) {
    let page = Page {
        claims: vec![Claim {
            instance: key(PEER),
            counts: counts(2, 2, 1, 1),
            renews_in: 90,
        }],
        ..Page::on()
    };
    let (_, cx) = harness(cx, page);
    assert!(cx.debug_bounds("sharing-claim-0").is_some());
    assert!(cx.debug_bounds("sharing-claim-1").is_none());
    assert!(cx.debug_bounds("sharing-no-peers").is_none());
    let tree = drawn_tree(cx);
    assert!(tree.contains(&short_instance(key(PEER))), "{tree}");
    assert!(
        tree.contains("claimed presence · counts only · read-only"),
        "{tree}"
    );
    assert!(
        tree.contains("sessions 2 · agents 4 · working 2, done 1, idle 1"),
        "{tree}"
    );
    assert!(tree.contains("renews before 90 s"), "{tree}");
}

/// The instance's own record sits in the same directory poll, and is never a
/// peer row: no standing claim and no lapsed row names it.
#[gpui::test]
fn the_own_instance_is_never_a_peer_row(cx: &mut TestAppContext) {
    let page = Page {
        claims: vec![
            Claim {
                instance: key(ME),
                counts: counts(9, 9, 0, 0),
                renews_in: 60,
            },
            Claim {
                instance: key(PEER),
                counts: counts(1, 1, 0, 0),
                renews_in: 80,
            },
        ],
        lapsed: vec![Lapsed {
            instance: key(ME),
            claimed_ago: 30,
        }],
        ..Page::on()
    };
    let (_, cx) = harness(cx, page);
    assert!(cx.debug_bounds("sharing-claim-0").is_some());
    assert!(cx.debug_bounds("sharing-claim-1").is_none());
    assert!(cx.debug_bounds("sharing-lapsed-0").is_none());
    let tree = drawn_tree(cx);
    let own = short_instance(key(ME));
    assert!(
        !tree.contains(&format!("\"label\": \"{own}\"")),
        "the instance lists itself: {tree}"
    );
    assert!(!tree.contains("sessions 9 · agents 9"), "{tree}");
}

/// A lapsed claim leaves the claim rows for a muted row naming when it was
/// last seen, and the page says nothing is claiming presence now.
#[gpui::test]
fn a_lapsed_claim_says_when_it_was_last_claimed(cx: &mut TestAppContext) {
    let page = Page {
        lapsed: vec![Lapsed {
            instance: key(PEER),
            claimed_ago: 120,
        }],
        ..Page::on()
    };
    let (_, cx) = harness(cx, page);
    assert!(cx.debug_bounds("sharing-claim-0").is_none());
    assert!(cx.debug_bounds("sharing-lapsed-0").is_some());
    assert!(cx.debug_bounds("sharing-none-claiming").is_some());
    assert!(cx.debug_bounds("sharing-no-peers").is_none());
    let tree = drawn_tree(cx);
    assert!(tree.contains(&short_instance(key(PEER))), "{tree}");
    assert!(tree.contains("expired · left out"), "{tree}");
    assert!(tree.contains("last claimed 2 minutes ago"), "{tree}");
    assert!(!tree.contains("renews before"), "{tree}");
}

/// An unreachable peer is Unknown with its count, and never the quiet
/// "No peers yet." line or a zero count.
#[gpui::test]
fn an_unreachable_peer_reads_as_unknown_and_never_as_zero_peers(cx: &mut TestAppContext) {
    let page = Page {
        unreachable: 1,
        ..Page::on()
    };
    let (_, cx) = harness(cx, page);
    assert!(cx.debug_bounds("sharing-unknown").is_some());
    assert!(cx.debug_bounds("sharing-no-peers").is_none());
    let tree = drawn_tree(cx);
    assert!(
        tree.contains("Unknown — 1 peer could not be reached"),
        "{tree}"
    );
    assert!(
        tree.contains(
            "A peer that cannot be reached is not listed as zero peers. The next poll tries again on its own."
        ),
        "{tree}"
    );
    assert!(!tree.contains("0 peers"), "{tree}");
}

/// A local network check that could not run reads as Unknown too, without
/// naming zero peers.
#[gpui::test]
fn a_check_that_cannot_run_is_unknown_without_a_zero_count(cx: &mut TestAppContext) {
    let page = Page {
        connectivity: LocalNetworkAccess::Unknown,
        ..Page::on()
    };
    let (_, cx) = harness(cx, page);
    assert!(cx.debug_bounds("sharing-unknown").is_some());
    assert!(cx.debug_bounds("sharing-no-peers").is_none());
    let tree = drawn_tree(cx);
    assert!(
        tree.contains("Unknown — the local network check could not run"),
        "{tree}"
    );
    assert!(!tree.contains("0 peers"), "{tree}");
}

/// Denied local network access is its own state with the way to fix it.
#[gpui::test]
fn denied_local_network_offers_the_system_settings_button(cx: &mut TestAppContext) {
    let page = Page {
        connectivity: LocalNetworkAccess::Denied,
        ..Page::on()
    };
    let (reports, cx) = harness(cx, page);
    assert!(cx.debug_bounds("sharing-denied").is_some());
    assert!(cx.debug_bounds("sharing-unknown").is_none());
    assert!(cx.debug_bounds("sharing-no-peers").is_none());
    let tree = drawn_tree(cx);
    assert!(
        tree.contains("Local network access is off for Spaceport — Denied"),
        "{tree}"
    );
    assert!(
        tree.contains(
            "macOS is not letting Spaceport reach the local network, so no peer can be checked. The list is unknown, not empty."
        ),
        "{tree}"
    );
    if OFFERS_SETTINGS {
        click(cx, "sharing-open-settings");
        assert_eq!(reported(&reports), Some(Report::OpenLocalNetwork));
    } else {
        assert!(cx.debug_bounds("sharing-open-settings").is_none());
    }
}

/// Sharing on with nothing claimed and nothing lapsed says "No peers yet."
/// rather than a count of zero.
#[gpui::test]
fn an_empty_network_says_no_peers_yet(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, Page::on());
    assert!(cx.debug_bounds("sharing-no-peers").is_some());
    assert!(cx.debug_bounds("sharing-unknown").is_none());
    assert!(cx.debug_bounds("sharing-denied").is_none());
}

/// A refused ticket is drawn beside the field, and nothing about the controls
/// changes while the page is disabled.
#[gpui::test]
fn a_refused_ticket_shows_beside_the_field(cx: &mut TestAppContext) {
    let page = Page {
        refused: Some("Could not add peer: Invalid peer ticket".into()),
        ..Page::on()
    };
    let (reports, cx) = harness(cx, page);
    assert!(cx.debug_bounds("sharing-refused").is_some());
    click(cx, "sharing-add");
    assert_eq!(reported(&reports), Some(Report::AddPeer));

    let (reports, cx) = harness(
        cx,
        Page {
            enabled: false,
            ..Page::on()
        },
    );
    click(cx, "sharing-enabled-toggle");
    click(cx, "sharing-add");
    click(cx, "sharing-ticket-copy");
    assert_eq!(reported(&reports), None, "a disabled page reports nothing");
}

/// One claim's counts leave out every status at zero, as the CLI row does.
#[test]
fn the_counts_line_leaves_out_the_statuses_at_zero() {
    assert_eq!(
        plain(&claim_counts(counts(2, 2, 1, 1))),
        "sessions 2 · agents 4 · working 2, done 1, idle 1"
    );
    assert_eq!(
        plain(&claim_counts(Counts {
            sessions: 1,
            blocked: 1,
            ..Counts::default()
        })),
        "sessions 1 · agents 1 · blocked 1"
    );
    assert_eq!(
        plain(&claim_counts(Counts::default())),
        "sessions 0 · agents 0",
        "a quiet peer keeps its counts and names no status"
    );
}

/// Extreme untrusted counts widen to u64 and never panic on overflow.
#[test]
fn the_counts_line_widens_agent_totals_without_overflow() {
    let extreme = Counts {
        working: u32::MAX,
        blocked: 1,
        ..Counts::default()
    };
    let rendered = plain(&claim_counts(extreme));
    assert!(
        rendered.contains("4,294,967,296") || rendered.contains("4294967296"),
        "{rendered}"
    );
    assert!(rendered.contains("blocked 1"), "{rendered}");
}

/// A lapsed claim reads in seconds under a minute and whole minutes after.
#[test]
fn a_lapsed_claim_reads_in_seconds_then_minutes() {
    assert_eq!(plain(&lapsed_line(0)), "last claimed 0 s ago");
    assert_eq!(plain(&lapsed_line(45)), "last claimed 45 s ago");
    assert_eq!(plain(&lapsed_line(59)), "last claimed 59 s ago");
    assert_eq!(plain(&lapsed_line(60)), "last claimed 1 minute ago");
    assert_eq!(plain(&lapsed_line(120)), "last claimed 2 minutes ago");
}

/// The renewal and unknown lines carry the numbers they name.
#[test]
fn the_renewal_and_unknown_lines_name_their_numbers() {
    assert_eq!(plain(&renews_line(90)), "renews before 90 s");
    assert_eq!(
        plain(&unknown_title(1)),
        "Unknown — 1 peer could not be reached"
    );
    assert_eq!(
        plain(&unknown_title(3)),
        "Unknown — 3 peers could not be reached"
    );
    assert_eq!(
        plain(&unknown_title(0)),
        "Unknown — the local network check could not run"
    );
    let hex = short_instance(key(PEER));
    assert_eq!(hex, "45454545…");
    assert_eq!(hex.chars().count(), 9);
}

/// The page's fixed words are the ones the approved mockup names.
#[test]
fn the_state_notes_word_the_mockups_lines() {
    for (id, expected) in [
        (
            OFF,
            "Sharing is off. Nothing is published and no peer is read.",
        ),
        (INSTANCE, "This instance"),
        (PEERS, "Peers you dial"),
        (TICKET, "Your ticket"),
        (TICKET_NOTE, "for this launch"),
        (TICKET_NOT_READY, "This launch’s ticket is not ready yet."),
        (COPY, "Copy"),
        (ADD, "Add"),
        (CHIP_CLAIMED, "claimed presence · counts only · read-only"),
        (CHIP_EXPIRED, "expired · left out"),
        (NONE_CLAIMING, "No peer is claiming presence right now."),
        (NO_PEERS, "No peers yet."),
        (OPEN_SETTINGS, "Open System Settings"),
        (
            READ_ONLY,
            "Read-only: a peer shows the key it signed its counts with — never a name, pane, path or command. Nothing here can connect to, type into or change a peer.",
        ),
        (
            UNKNOWN_NOTE,
            "A peer that cannot be reached is not listed as zero peers. The next poll tries again on its own.",
        ),
        (
            DENIED_TITLE,
            "Local network access is off for Spaceport — Denied",
        ),
        (
            DENIED_NOTE,
            "macOS is not letting Spaceport reach the local network, so no peer can be checked. The list is unknown, not empty.",
        ),
    ] {
        assert_eq!(message(id, &[]), expected, "{id}");
    }
}

/// Every id the page names is a message in English, and the ones that carry
/// places take the ones their call sites pass.
#[test]
fn every_id_the_page_names_is_a_message() {
    for id in MESSAGE_IDS {
        assert!(spaceport_i18n::takes(id).is_some(), "{id}");
    }
    let none: &[&str] = &[];
    for id in [
        CHIP_CLAIMED,
        CHIP_EXPIRED,
        NO_PEERS,
        NONE_CLAIMING,
        READ_ONLY,
    ] {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
    for (id, variables) in [
        (STATUS, &["instance"][..]),
        (COUNTS, &["agents", "sessions"][..]),
        (COUNTS_STATES, &["agents", "sessions", "states"][..]),
        (RENEWS, &["seconds"][..]),
        (LAPSED_SECONDS, &["seconds"][..]),
        (LAPSED_MINUTES, &["minutes"][..]),
        (UNKNOWN_TITLE, &["count"][..]),
        (WORKING, &["count"][..]),
        (BLOCKED, &["count"][..]),
        (DONE, &["count"][..]),
        (IDLE, &["count"][..]),
        (UNKNOWN_AGENTS, &["count"][..]),
    ] {
        assert_eq!(spaceport_i18n::takes(id), Some(variables), "{id}");
    }
    for id in [
        catalog::SHARING_ENABLED.title,
        catalog::SHARING_ENABLED.description,
        spaceport_settings::section::Section::Sharing.message(),
        spaceport_settings::section::Section::Sharing
            .lead()
            .unwrap(),
    ] {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
}
