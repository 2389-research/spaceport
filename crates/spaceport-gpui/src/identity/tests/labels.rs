// ABOUTME: Pins ID-01's precedence: the headline rungs, the host, the tab and the compact name.
// ABOUTME: Every word is the caller's, so the fixtures below pass their own.
use super::*;

use crate::sidebar::layout_tests::snapshot;
use collision::SHORTEST;
use label::{Host, Label, Source, Words, compact};
use spaceport_client::protocol::{ClientShellAgent, ClientShellPane, ClientShellSnapshot};
use spaceport_endpoint::LOCAL;
use spaceport_sidebar::agents::PANE_CAPTION_LIMIT;

/// The words a label is built from, as the app would pass them.
const WORDS: Words<'static> = Words {
    agent: "Agent",
    local: "Local",
    unknown_host: "Unknown host",
};

/// This machine's daemon, listed under the alias `AT`.
fn local() -> Host<'static> {
    Host {
        alias: Some("AT"),
        endpoint_id: LOCAL,
        local: true,
        machine: None,
    }
}

/// `endpoint_id`'s daemon, which nothing names.
fn nameless(endpoint_id: &'static str) -> Host<'static> {
    Host {
        alias: None,
        endpoint_id,
        local: false,
        machine: None,
    }
}

/// Herdr 1's record for the pane `pane_id` in tab `tab_id`, named and titled
/// so one headline rung is read at a time.
fn agent(listing: &ClientShellSnapshot, pane_id: &str, tab_id: &str) -> ClientShellAgent {
    ClientShellAgent {
        agent: Some("claude".to_owned()),
        display_agent: Some("Claude Code".to_owned()),
        name: Some("review".to_owned()),
        pane_id: pane_id.to_owned(),
        tab_id: tab_id.to_owned(),
        title: None,
        ..listing.agents[0].clone()
    }
}

/// The same record with every name cleared, so only the project can name it.
fn unnamed(listing: &ClientShellSnapshot, pane_id: &str, tab_id: &str) -> ClientShellAgent {
    ClientShellAgent {
        agent: None,
        display_agent: None,
        name: None,
        title: None,
        ..agent(listing, pane_id, tab_id)
    }
}

/// One pane of `workspace` with the explicit rename `rename`.
fn pane(pane_id: &str, rename: &str) -> ClientShellPane {
    ClientShellPane {
        focused: false,
        foreground_cwd: None,
        cwd: None,
        label: Some(rename.to_owned()),
        pane_id: pane_id.to_owned(),
        right_click_passthrough: false,
        tab_id: "t0".to_owned(),
        workspace_id: "w0".to_owned(),
    }
}

/// The label `agent` shows on `host`, with no short alias.
fn label(listing: &ClientShellSnapshot, agent: &ClientShellAgent, host: Host<'_>) -> Label {
    Source {
        agent,
        host,
        short: None,
        snapshot: listing,
        words: WORDS,
    }
    .label()
}

#[test]
fn the_headline_is_the_explicit_pane_rename() {
    let mut listing = snapshot(1);
    listing.panes = vec![pane("p0", "tinyboi")];
    let agent = agent(&listing, "p0", "t0");
    assert_eq!(label(&listing, &agent, local()).headline, "tinyboi");
}

#[test]
fn the_headline_is_the_sanitized_agent_title_without_a_rename() {
    let listing = snapshot(1);
    let mut agent = agent(&listing, "p0", "t0");
    agent.title = Some("Fix\u{202e} the sidebar\u{1}".to_owned());
    assert_eq!(label(&listing, &agent, local()).headline, "Fix the sidebar");
}

/// A rename and a title that say nothing are no headline: the next rung names
/// the pane.
#[test]
fn a_blank_rename_and_a_blank_title_fall_through_to_the_canonical_name() {
    let mut listing = snapshot(1);
    listing.panes = vec![pane("p0", "   ")];
    let mut agent = agent(&listing, "p0", "t0");
    agent.title = Some(" \t ".to_owned());
    assert_eq!(label(&listing, &agent, local()).headline, "Claude Code");
}

/// A rename the canonical name already says reads once, not twice.
#[test]
fn a_rename_that_repeats_the_canonical_name_reads_once() {
    let mut listing = snapshot(1);
    listing.panes = vec![pane("p0", "Claude Code")];
    let agent = agent(&listing, "p0", "t0");
    assert_eq!(label(&listing, &agent, local()).headline, "Claude Code");
}

/// A runaway title is bounded, and a bounded headline still names the pane.
#[test]
fn a_headline_past_the_caption_limit_is_bounded_not_dropped() {
    let listing = snapshot(1);
    let mut agent = agent(&listing, "p0", "t0");
    agent.title = Some("sidebar ".repeat(60));
    let headline = label(&listing, &agent, local()).headline;
    assert!(!headline.is_empty());
    assert!(
        headline.chars().count() <= PANE_CAPTION_LIMIT,
        "{} characters",
        headline.chars().count()
    );
}

#[test]
fn the_headline_is_the_canonical_agent_name_without_a_title() {
    let listing = snapshot(1);
    let agent = agent(&listing, "p0", "t0");
    assert_eq!(label(&listing, &agent, local()).headline, "Claude Code");
}

#[test]
fn the_headline_is_the_project_without_a_name() {
    let listing = snapshot(1);
    let agent = unnamed(&listing, "p0", "t0");
    assert_eq!(label(&listing, &agent, local()).headline, "herdr");
}

#[test]
fn a_token_a_name_has_already_said_is_suppressed() {
    let listing = snapshot(1);
    let mut titled = agent(&listing, "p0", "t0");
    titled.title = Some("Claude Code Claude".to_owned());
    assert_eq!(label(&listing, &titled, local()).headline, "Claude Code");
    let mut renamed = snapshot(1);
    renamed.panes = vec![pane("p0", "tinyboi Tinyboi")];
    let agent = agent(&renamed, "p0", "t0");
    assert_eq!(label(&renamed, &agent, local()).headline, "tinyboi");
}

/// The last resort takes the caller's own word, and says so, so the window
/// gives the label a suffix even when nothing else reads alike.
#[test]
fn a_pane_nothing_names_falls_back_to_the_callers_word() {
    let mut listing = snapshot(1);
    listing.workspaces.clear();
    let agent = unnamed(&listing, "p0", "t0");
    let fallback = label(&listing, &agent, local());
    assert_eq!(fallback.headline, "Agent");
    assert!(fallback.unnamed);
    assert_eq!(fallback.compact, "AG");
}

#[test]
fn the_host_is_the_configured_alias() {
    let listing = snapshot(1);
    let agent = agent(&listing, "p0", "t0");
    assert_eq!(label(&listing, &agent, local()).host, "AT");
}

#[test]
fn this_machine_reads_local_only_when_locality_is_confirmed() {
    let listing = snapshot(1);
    let agent = agent(&listing, "p0", "t0");
    let aliasless = Host {
        alias: None,
        ..local()
    };
    assert_eq!(label(&listing, &agent, aliasless).host, "Local");
    let unconfirmed = Host {
        local: false,
        ..aliasless
    };
    assert_ne!(label(&listing, &agent, unconfirmed).host, "Local");
}

#[test]
fn a_missing_alias_names_the_machine_or_an_unknown_host_and_its_code() {
    let listing = snapshot(1);
    let agent = agent(&listing, "p0", "t0");
    let named = Host {
        alias: None,
        local: false,
        machine: Some("build-01"),
        ..nameless("ssh:build")
    };
    assert_eq!(label(&listing, &agent, named).host, "build-01");
    let unknown = Host {
        machine: None,
        ..named
    };
    let host = label(&listing, &agent, unknown).host;
    let code = host
        .strip_prefix("Unknown host ")
        .expect("an unknown host is its word and its code");
    assert_eq!(code.chars().count(), SHORTEST);
    // The same endpoint always carries the same code, another endpoint another.
    assert_eq!(label(&listing, &agent, unknown).host, host);
    assert_ne!(label(&listing, &agent, nameless("ssh:other")).host, host);
}

#[test]
fn the_tab_is_the_number_the_sidebar_shows() {
    let listing = snapshot(1);
    let agent = agent(&listing, "p0", "t0");
    let shown = label(&listing, &agent, local());
    assert_eq!(shown.tab, Some(1));
    assert_eq!(shown.shown(None), "AT Claude Code #1");
}

/// A tab the sidebar does not show omits the number rather than inventing a
/// first one, and the label asks for the suffix that stands in its place.
#[test]
fn a_tab_the_sidebar_omits_takes_no_number() {
    let mut listing = snapshot(1);
    let agent = agent(&listing, "p1", "none");
    let omitted = label(&listing, &agent, local());
    assert_eq!(omitted.tab, None);
    assert!(!omitted.shown(None).contains('#'));
    assert!(omitted.needs_suffix());
    // Its place gone, the agent has no tab either.
    listing.workspaces.clear();
    assert_eq!(label(&listing, &agent, local()).tab, None);
}

/// A tab ID reused in another workspace is not this agent's tab: the sidebar's
/// row matches on both, so the badge reads the same record.
#[test]
fn a_tab_of_another_workspace_is_not_this_agents() {
    let mut listing = snapshot(1);
    listing.tabs[0].workspace_id = "another-workspace".to_owned();
    let agent = agent(&listing, "p0", "t0");
    assert_eq!(label(&listing, &agent, local()).tab, None);
}

/// A label that names its pane and shows a tab number reads on its own; one
/// without a number has to carry a suffix.
#[test]
fn only_a_named_label_with_a_tab_number_reads_without_a_suffix() {
    let listing = snapshot(1);
    let tabbed = label(&listing, &agent(&listing, "p0", "t0"), local());
    assert_eq!(tabbed.tab, Some(1));
    assert!(!tabbed.needs_suffix());
    let tabless = label(&listing, &agent(&listing, "p1", "none"), local());
    assert_eq!(tabless.tab, None);
    assert!(tabless.needs_suffix());
}

#[test]
fn the_compact_name_is_two_initials_or_two_graphemes() {
    assert_eq!(compact("Claude Code", None), "CC");
    assert_eq!(compact("tinyboi", None), "TI");
    assert_eq!(compact("日本語", None), "日本");
}

#[test]
fn an_explicit_short_alias_wins_the_compact_name() {
    assert_eq!(compact("Claude Code", Some("KP")), "KP");
}

#[test]
fn the_whole_headline_stays_in_the_label() {
    let listing = snapshot(1);
    let mut agent = agent(&listing, "p0", "t0");
    agent.title = Some("Fix the sidebar".to_owned());
    let shown = label(&listing, &agent, local());
    assert_eq!(shown.compact, "FT");
    assert_eq!(shown.shown(None), "AT Fix the sidebar #1");
}

#[test]
fn the_normalized_text_holds_no_ornament_and_no_capital() {
    let listing = snapshot(1);
    let mut agent = agent(&listing, "p0", "t0");
    agent.title = Some("Fix   the Sidebar".to_owned());
    assert_eq!(
        label(&listing, &agent, local()).normalized(),
        "at fix the sidebar #1"
    );
}

/// A suffix is appended after the middle dot, so the text ID-02 compares is
/// still the label the reader recognises.
#[test]
fn a_suffix_is_annotated_after_a_middle_dot() {
    let listing = snapshot(1);
    let agent = agent(&listing, "p0", "t0");
    let suffixed = label(&listing, &agent, local());
    assert_eq!(suffixed.shown(Some("K7")), "AT Claude Code #1 \u{b7} K7");
    assert_eq!(suffixed.normalized(), suffixed.shown(None).to_lowercase());
}
