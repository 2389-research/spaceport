//! The identity two rows share, and the filter a row answers to, for the rows
//! that reach a herdr-core tab or pane.

use crate::{Action, Filter, Identity};

/// A herdr-core row's destination: `terminal` is the pane a row names, and
/// `None` names the tab itself.
fn core(endpoint: &str, tab: u64, terminal: Option<&str>) -> Action {
    Action::Core {
        endpoint: endpoint.to_owned(),
        tab,
        terminal: terminal.map(str::to_owned),
    }
}

#[test]
fn a_core_tab_and_pane_row_are_two_destinations() {
    let tab = core("local", 7, None);
    let pane = core("local", 7, Some("t1"));
    assert_eq!(tab.identity(), Identity::Core("local".into(), 7, None));
    assert!(tab.identity() != pane.identity());
    assert!(pane.identity() != core("local", 8, Some("t1")).identity());
    assert!(pane.identity() != core("local", 7, Some("t2")).identity());
}

#[test]
fn rows_of_one_core_tab_or_pane_share_an_identity() {
    let cases = [
        core("local", 7, None),
        core("local", 7, Some("t1")),
        core("ssh:box", 1, None),
    ];
    for case in cases {
        let identity = case.identity();
        assert_eq!(case.identity(), identity, "{identity:?}");
    }
}

#[test]
fn a_core_row_is_a_navigation_row_only() {
    for action in [core("local", 7, None), core("local", 7, Some("t1"))] {
        let identity = action.identity();
        assert!(Filter::Navigation.accepts(&action), "{identity:?}");
        for filter in [Filter::Commands, Filter::Projects, Filter::Notes] {
            assert!(!filter.accepts(&action), "{filter:?} {identity:?}");
        }
        assert!(Filter::All.accepts(&action), "{identity:?}");
    }
}
