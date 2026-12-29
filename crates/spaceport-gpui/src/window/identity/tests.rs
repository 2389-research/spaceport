// ABOUTME: Pins AX-01/AX-03 wording: the accessible name, safe tooltip lines and locales.
//! The identity's words, driven without a window: the action label changes with
//! the density, every field stays bounded and safe, and the pseudo and right to
//! left locales keep whole text through Fluent's isolation.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::wording;
use crate::identity::allocator::{Assignment, Owner};
use crate::identity::display::{Density, Display};
use crate::identity::label::Label;
use crate::identity::measure::{Placement, Rect};
use crate::identity::state::{Art, Commit};
use spaceport_i18n::{Locale, Pseudo};

/// The placement of one commit with `headline` at `density`.
fn placement(headline: &str, density: Density) -> Placement {
    let owner = Owner::new("spaceport-demo", "pane-k7");
    let slot = Assignment::of(0);
    let commit = Commit {
        art: Art::of(&owner, slot, spaceport_settings::Treatment::CALLSIGN),
        label: Label {
            compact: "SI".to_owned(),
            headline: headline.to_owned(),
            host: "tinyboi".to_owned(),
            tab: Some(7),
            unnamed: false,
        },
        owner,
        slot,
        suffix: Some("K7".to_owned()),
    };
    Placement {
        display: Display::of(&commit, density, false),
        mask: Rect::new(519., 26.5, 49., 49.),
        rect: Rect::new(505., 12., 283., 78.),
    }
}

/// The text without the bidi isolates Fluent adds around placeables.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .collect()
}

#[test]
fn the_accessible_name_states_the_action_and_the_safe_facts() {
    let expanded = wording::accessible_name(
        &placement("agent-tubes", Density::Expanded),
        Some("working"),
    );
    let tab = wording::accessible_name(&placement("agent-tubes", Density::Tab), Some("working"));
    assert_eq!(
        plain(&expanded),
        "Minimize session identity, agent-tubes, host tinyboi, tab 7, pane K7, working."
    );
    assert_eq!(
        plain(&tab),
        "Expand session identity, agent-tubes, host tinyboi, tab 7, pane K7, working."
    );
    // Host and ordinal keep their own direction inside isolates.
    assert!(expanded.contains("\u{2068}tinyboi\u{2069}"), "{expanded:?}");
    assert!(expanded.contains("\u{2068}7\u{2069}"), "{expanded:?}");
}

#[test]
fn malformed_fields_stay_bounded_safe_and_out_of_the_tooltip_lines() {
    let hostile = format!("Fix\u{202e}\u{2066}\u{1b}]0;t\u{7} {}", "long ".repeat(120));
    let placed = placement(&hostile, Density::Tab);
    let status = format!("busy\u{202e}\u{7}{}", "x".repeat(200));
    let name = wording::accessible_name(&placed, Some(&status));
    let lines = wording::tooltip_lines(&placed, Some(&status));
    let visible = plain(&name);
    for text in std::iter::once(&name).chain(lines.iter()) {
        assert!(
            !text
                .chars()
                .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
                .any(spaceport_client::text::unsafe_char),
            "controls or bidi overrides reached {text:?}"
        );
    }
    assert!(
        visible.chars().count() < 512,
        "bounded: {}",
        visible.chars().count()
    );
    assert!(!visible.contains("://") && !visible.contains("secret"));
    assert!(visible.contains("long"), "{visible:?}");
    // The status word is bounded to Herdr's own state-label cap.
    assert!(
        lines.iter().all(|line| line.chars().count() <= 160),
        "{lines:?}"
    );
    let status_line = lines
        .iter()
        .find(|line| line.starts_with("Status "))
        .expect("the status line");
    assert!(plain(status_line).chars().count() <= "Status ".len() + 80 + 2);
    // A host alias at its longest bound still leaves every tooltip line
    // within the caption bound once the "Host " word is prefixed.
    let mut long_host = placement("agent-tubes", Density::Tab);
    long_host.display.commit.label.host = format!("host\u{202e}{}", "h".repeat(300));
    let long_lines = wording::tooltip_lines(&long_host, Some(&status));
    assert!(
        long_lines.iter().all(|line| line.chars().count() <= 160),
        "a long host overflowed a tooltip line: {long_lines:?}"
    );
}

#[test]
fn pseudo_and_bidi_locales_keep_the_whole_text() {
    let placed = placement("端末のアイデンティティを書き直す", Density::Expanded);
    for pseudo in [Pseudo::Accented, Pseudo::Bidi] {
        crate::i18n::show(&pseudo.locale());
        let name = wording::accessible_name(&placed, Some("working"));
        let lines = wording::tooltip_lines(&placed, Some("working"));
        assert!(!name.is_empty());
        assert!(
            name.contains("端末のアイデンティティを書き直す"),
            "{name:?}"
        );
        assert!(name.contains("K7"));
        assert!(
            lines
                .iter()
                .any(|line| line.contains("端末のアイデンティティを書き直す"))
        );
        // Whole grapheme clusters survive: no replacement or split cluster.
        assert!(!name.contains('\u{fffd}'), "{name:?}");
    }
    crate::i18n::show(&Locale::FALLBACK);
}
