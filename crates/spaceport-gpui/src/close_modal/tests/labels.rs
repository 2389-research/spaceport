//! Checks that a Herdr close's dialog names its tab by the snapshot's label
//! and its pane by the label, title or program CMD-097 gives it.
use super::*;

fn snapshot() -> ClientShellSnapshot {
    serde_json::from_str(include_str!(
        "../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))
    .unwrap()
}

#[::std::prelude::v1::test]
fn a_herdr_tab_or_pane_is_named_by_its_label() {
    let snapshot = snapshot();
    let tab = CloseConfirmation::capture_tab(&snapshot, "w1:t1").unwrap();
    assert_eq!(tab.label, "main", "the tab's label, not its id");
    let pane = CloseConfirmation::capture_pane(&snapshot, "w1:p1").unwrap();
    assert_eq!(pane.label, "shell", "the pane's label, not its id");
}
