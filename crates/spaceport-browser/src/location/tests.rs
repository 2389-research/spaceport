#![allow(clippy::unwrap_used)]
use super::*;
use spaceport_backend::TerminalId;

#[test]
fn a_mirror_tab_saves_that_it_only_watches() {
    let mirror = Location::CoreTerminal {
        panes: Panes::single(TerminalId::try_from("t4".to_owned()).unwrap()),
        observe: true,
        name: None,
    };
    let saved = serde_json::to_string(&mirror).unwrap();
    assert!(saved.contains("\"observe\":true"), "{saved}");
    assert_eq!(serde_json::from_str::<Location>(&saved).unwrap(), mirror);
    // A tab that types saves no flag at all.
    let typing = Location::CoreTerminal {
        panes: Panes::single(TerminalId::try_from("t4".to_owned()).unwrap()),
        observe: false,
        name: None,
    };
    assert!(!serde_json::to_string(&typing).unwrap().contains("observe"));
}

#[test]
fn a_tab_saved_before_splits_reads_back_as_one_pane() {
    let saved = r#"{"kind":"core_terminal","terminal":"t4"}"#;
    let location: Location = serde_json::from_str(saved).unwrap();
    assert_eq!(
        location,
        Location::CoreTerminal {
            panes: Panes::single(TerminalId::try_from("t4".to_owned()).unwrap()),
            observe: false,
            name: None,
        }
    );
    let again = serde_json::to_string(&location).unwrap();
    assert_eq!(serde_json::from_str::<Location>(&again).unwrap(), location);
}

#[test]
fn a_named_tab_saves_its_name_and_an_unnamed_one_saves_none() {
    let named = Location::CoreTerminal {
        panes: Panes::single(TerminalId::try_from("t4".to_owned()).unwrap()),
        observe: false,
        name: Some("Build".to_owned()),
    };
    let saved = serde_json::to_string(&named).unwrap();
    assert!(saved.contains("\"name\":\"Build\""), "{saved}");
    assert_eq!(serde_json::from_str::<Location>(&saved).unwrap(), named);
    assert_eq!(named.name(), Some("Build"));
    let unnamed = Location::CoreTerminal {
        panes: Panes::single(TerminalId::try_from("t4".to_owned()).unwrap()),
        observe: false,
        name: None,
    };
    assert!(!serde_json::to_string(&unnamed).unwrap().contains("name"));
    assert_eq!(unnamed.name(), None);
}
