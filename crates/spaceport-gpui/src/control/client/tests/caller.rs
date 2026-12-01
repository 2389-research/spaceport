use super::*;

/// An environment holding exactly these variables, read as [`env_id`] reads a
/// real one: an empty value is no value.
fn environment(vars: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |name| {
        vars.iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned())
            .filter(|value| !value.is_empty())
    }
}

#[test]
fn a_core_terminal_names_the_caller_when_no_herdr_pane_does() {
    // herdr-core sets HC_TERMINAL_ID in every terminal it runs, as a terminal
    // address: bare here, and `box/t7` for one on a machine the core added.
    assert_eq!(
        caller_pane(environment(&[("HC_TERMINAL_ID", "t7")])),
        Some("t7".to_owned())
    );
    assert_eq!(
        caller_pane(environment(&[("HC_TERMINAL_ID", "box/t7")])),
        Some("box/t7".to_owned())
    );
}

#[test]
fn a_herdr_pane_wins_over_a_core_terminal() {
    assert_eq!(
        caller_pane(environment(&[
            ("HERDR_PANE_ID", "w_1:p1"),
            ("HC_TERMINAL_ID", "t7"),
        ])),
        Some("w_1:p1".to_owned())
    );
}

#[test]
fn an_empty_herdr_pane_falls_through_to_the_core_terminal() {
    assert_eq!(
        caller_pane(environment(&[
            ("HERDR_PANE_ID", ""),
            ("HC_TERMINAL_ID", "t7"),
        ])),
        Some("t7".to_owned())
    );
}

#[test]
fn neither_variable_names_no_caller() {
    assert_eq!(caller_pane(environment(&[])), None);
}
