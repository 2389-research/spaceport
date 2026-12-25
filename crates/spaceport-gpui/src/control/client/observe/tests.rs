// ABOUTME: Checks what observe prints for a person and what its JSON carries.
// ABOUTME: Pins that a host no row came from is stated rather than left out.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::control::protocol::observe::{Coverage, Host, Session, Target, Unread};
use spaceport_client::protocol::AgentStatus;

#[test]
fn agent_text_distinguishes_a_gap_from_a_live_completion() {
    let row: Agent = serde_json::from_value(serde_json::json!({
        "target":"ff","window":3,"revision":4,"status":"done","section":"agents-done",
        "sequence":8,"confirmed_ms":3000,"idle":{"first_observed_ms":1000,"onset_observed":false},
        "change":{"previous":{"status":"idle","sequence":8,"across_gap":true},
                  "observed_ms":2000,"idle_restored":true}
    }))
    .unwrap();
    let text = agent_page(&[row], Some(1));
    assert!(text.contains("idle #8 (gap) -> done #8"), "{text}");
    assert!(text.contains("agents-done"), "{text}");
    assert!(text.contains(">=2s restored"), "{text}");
    assert!(text.contains("--offset 1"), "{text}");
}

/// One row of a page, in the `spaceport` workspace's `build` tab.
fn session() -> Session {
    Session {
        target: Target::issued(0x00ff),
        window: 7,
        host: "local".into(),
        host_label: "Local".into(),
        boot: "boot-v1".into(),
        revision: 3,
        pane: "w0:p1".into(),
        workspace: Some("spaceport".into()),
        tab: Some("build".into()),
        agent: Some("Claude Code".into()),
        status: Some(AgentStatus::Blocked),
        observed_ms: Some(1_700_000_000_000),
    }
}

/// A host this app looked at, and what it could not read.
fn coverage(host: Option<Host>, unread: Option<Unread>) -> Coverage {
    Coverage {
        window: 7,
        host,
        sessions: 0,
        unread,
    }
}

#[test]
fn a_row_names_its_target_host_place_agent_and_status() {
    assert_eq!(
        line(&session()),
        "00000000000000ff  Local  spaceport/build  Claude Code  blocked"
    );
}

#[test]
fn a_row_of_a_pane_with_no_agent_or_label_says_so() {
    let row = Session {
        workspace: None,
        tab: None,
        agent: None,
        status: None,
        ..session()
    };
    assert_eq!(
        line(&row),
        "00000000000000ff  Local  -  -  no agent",
        "a missing label is not filled with an invented one"
    );
}

#[test]
fn a_page_states_the_rest_of_the_walk() {
    let text = page(&[session()], 3, Some(1), &[coverage(None, None)]);
    assert!(
        text.contains("1 of 3 sessions shown; --offset 1 asks for the rest"),
        "{text}"
    );
    assert!(
        !text.contains("read"),
        "a host that was read needs no line of its own: {text}"
    );
}

#[test]
fn an_empty_page_says_which_hosts_it_could_not_read() {
    let text = page(
        &[],
        usize::default(),
        None,
        &[
            coverage(
                Some(Host {
                    id: "studio".into(),
                    label: "Studio".into(),
                }),
                Some(Unread::Disabled),
            ),
            coverage(
                Some(Host {
                    id: "local".into(),
                    label: "Local".into(),
                }),
                Some(Unread::NoSnapshot),
            ),
            coverage(None, Some(Unread::NoHost)),
        ],
    );
    assert!(text.contains("No observed session matches"), "{text}");
    assert!(
        text.contains("Studio  is turned off, so it was not read"),
        "a page never reports a host it did not read as one with no sessions: {text}"
    );
    assert!(
        text.contains("Local  has not been read yet, so its sessions are unknown"),
        "{text}"
    );
    assert!(
        text.contains("window 7  shows no Herdr 1 host, so it has no sessions to read"),
        "{text}"
    );
}
