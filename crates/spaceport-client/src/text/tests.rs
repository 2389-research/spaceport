use super::*;

#[test]
fn transport_envelopes_do_not_become_titles() {
    assert_eq!(caption("<pasted_content id=\"9d74\">"), None);
    assert_eq!(caption("<pasted_content id=\"cut"), None);
    assert_eq!(
        caption("<pasted_content>\nFix the Windows connection\n</pasted_content>"),
        Some("Fix the Windows connection")
    );
    assert_eq!(caption("</pasted_content>"), None);
    assert_eq!(caption("Fix <div> rendering"), Some("Fix <div> rendering"));
    assert_eq!(caption("  My chosen tab  "), Some("  My chosen tab  "));
    assert_eq!(
        caption("<pasted_content_example>"),
        Some("<pasted_content_example>")
    );
    assert_eq!(caption("  "), None);
}

fn fixture() -> ClientShellSnapshot {
    serde_json::from_str(include_str!(
        "../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))
    .unwrap()
}

/// A tab is named by its own label, then by the label of a pane in it, then by
/// an agent's title, then by its workspace's label, and the app's own word is
/// the last fallback. Each of those is the daemon's text.
#[test]
fn a_tab_is_named_by_its_label_then_its_pane_then_its_agent_then_its_workspace() {
    let mut snapshot = fixture();
    let name = |snapshot: &ClientShellSnapshot| tab_label(snapshot, &snapshot.tabs[0]);
    assert_eq!(name(&snapshot), "main", "the daemon's own tab label");
    snapshot.tabs[0].label = "  ".into();
    assert_eq!(name(&snapshot), "shell", "a blank tab label is no label");
    snapshot.panes[0].label = None;
    assert_eq!(name(&snapshot), "Review", "the title the pane reported");
    snapshot.agents[0].title = None;
    assert_eq!(name(&snapshot), "repo", "the workspace's label");
    snapshot.workspaces[0].label = String::new();
    assert_eq!(name(&snapshot), "Terminal", "the app's own word");
}

/// A transport marker is not a name: a tab whose label is only a paste envelope
/// is named by the next text that reads as one.
#[test]
fn a_transport_envelope_does_not_name_a_tab() {
    let mut snapshot = fixture();
    snapshot.tabs[0].label = "<pasted_content id=\"9d74\">".into();
    assert_eq!(
        tab_label(&snapshot, &snapshot.tabs[0]),
        "shell",
        "the pane's label names the tab instead"
    );
}

/// A daemon tab label is untrusted text: control and direction-override
/// characters never reach the strip, and a label with nothing safe left falls
/// through to the next candidate.
#[test]
fn a_tab_label_is_one_safe_line_and_falls_through_when_nothing_safe_is_left() {
    let mut snapshot = fixture();
    snapshot.tabs[0].label = "re\u{1b}[31mlease\u{202e}".into();
    assert_eq!(
        tab_label(&snapshot, &snapshot.tabs[0]),
        "re[31mlease",
        "an escape and a direction override are dropped"
    );
    snapshot.tabs[0].label = "\u{1b}\u{202e}\u{7}".into();
    assert_eq!(
        tab_label(&snapshot, &snapshot.tabs[0]),
        "shell",
        "nothing safe is no label"
    );
    snapshot.tabs[0].label = "x\n\ny".into();
    assert_eq!(tab_label(&snapshot, &snapshot.tabs[0]), "xy", "one line");
    snapshot.tabs[0].label = "t".repeat(400);
    assert_eq!(tab_label(&snapshot, &snapshot.tabs[0]).chars().count(), 160);
    snapshot.tabs[0].label = "  My chosen tab  ".into();
    assert_eq!(
        tab_label(&snapshot, &snapshot.tabs[0]),
        "My chosen tab",
        "surrounding blanks go"
    );
}
