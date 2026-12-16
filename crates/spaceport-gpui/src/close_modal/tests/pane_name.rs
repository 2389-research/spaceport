use super::*;

fn snapshot() -> ClientShellSnapshot {
    serde_json::from_str(include_str!(
        "../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))
    .unwrap()
}

/// A pane without a label is named by what the user would recognise, never by
/// the ID only Herdr uses.
#[test]
fn an_unnamed_pane_is_named_by_its_title_then_program_then_untitled() {
    let mut snapshot = snapshot();
    let name = |snapshot: &ClientShellSnapshot| {
        CloseConfirmation::capture_pane(snapshot, "w1:p1")
            .unwrap()
            .label
    };
    assert_eq!(name(&snapshot), "shell", "the label Rename set");
    snapshot.panes[0].label = None;
    assert_eq!(name(&snapshot), "Review", "the title the pane reported");
    snapshot.panes[0].label = Some(" \u{2003} ".into());
    assert_eq!(name(&snapshot), "Review", "a blank label is no label");
    snapshot.agents[0].title = None;
    assert_eq!(
        name(&snapshot),
        "Claude Review",
        "the terminal title the program set"
    );
    snapshot.agents[0].terminal_title_stripped = None;
    assert_eq!(name(&snapshot), "Claude", "the program running in it");
    snapshot.agents[0].display_agent = None;
    assert_eq!(name(&snapshot), "claude", "the program's own name");
    snapshot.agents[0].agent = None;
    assert_eq!(name(&snapshot), "Untitled pane");
    // Closing the focused pane names it the same way.
    let close = CloseConfirmation::capture_tab(&snapshot, "w1:t1").unwrap();
    assert_eq!(close.label, "main", "a tab names its own label");
}

/// Daemon and terminal text is untrusted: controls and direction overrides
/// are dropped, and the name is bounded.
#[test]
fn a_pane_name_drops_controls_and_is_bounded() {
    let mut snapshot = snapshot();
    snapshot.panes[0].label = Some("ap\u{7}i\u{202e}bew".into());
    let close = CloseConfirmation::capture_pane(&snapshot, "w1:p1").unwrap();
    assert_eq!(close.label, "apibew");
}
