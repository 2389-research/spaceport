//! Row 2 drops the folder the title already names, and keeps it when the title
//! names another session or a longer name.
use super::*;

fn row(title: &str, folder: &str) -> TerminalRow {
    TerminalRow {
        title: Some(title.into()),
        tab_number: Some("#1".into()),
        directory: Some(folder.into()),
    }
}

#[test]
fn a_title_that_names_the_folder_drops_the_directory_token() {
    let lines = row("π - spaceport - spaceport", "spaceport").lines("π", "Relay", None);
    assert_eq!(
        lines[1],
        [
            text("π", TextRole::Agent),
            text("#1", TextRole::Secondary),
            text("Relay", TextRole::Secondary),
        ]
    );
}

#[test]
fn a_titled_session_that_still_names_the_folder_drops_the_directory_token() {
    let lines = row("π - atlas - spaceport", "spaceport").lines("π", "Relay", None);
    assert_eq!(
        lines[1],
        [
            text("π", TextRole::Agent),
            text("#1", TextRole::Secondary),
            text("Relay", TextRole::Secondary),
        ]
    );
}

#[test]
fn a_title_that_names_only_another_session_keeps_the_directory_token() {
    let lines = row("π - atlas - notes", "spaceport").lines("π", "Relay", None);
    assert_eq!(
        lines[1],
        [
            text("π", TextRole::Agent),
            text("#1", TextRole::Secondary),
            text("spaceport", TextRole::Directory),
            text("Relay", TextRole::Secondary),
        ]
    );
}

#[test]
fn a_renamed_title_keeps_the_directory_token() {
    let lines = row("fix flaky rex probe", "spaceport").lines("π", "Relay", Some("blocked"));
    assert_eq!(
        lines[1],
        [
            text("π", TextRole::Agent),
            text("#1", TextRole::Secondary),
            text("spaceport", TextRole::Directory),
            text("Relay", TextRole::Secondary),
            text("blocked", TextRole::Status),
        ]
    );
}

#[test]
fn a_longer_name_is_not_the_folder() {
    assert!(!title_names_folder(
        "π - spaceports - spaceports",
        "spaceport"
    ));
    assert!(title_names_folder(
        "π - spaceports - spaceports",
        "spaceports"
    ));
    assert!(!title_names_folder("spaceport", "spaceport-agent-row"));
    assert!(!title_names_folder("", "spaceport"));
    assert!(!title_names_folder("π - spaceport", ""));
}

#[test]
fn a_hyphenated_folder_matches_the_run_of_words_the_title_carries() {
    assert!(title_names_folder(
        "π - spaceport-agent-row - spaceport-agent-row",
        "spaceport-agent-row"
    ));
    assert!(!title_names_folder(
        "π - spaceport-agent-row - spaceport-agent-row",
        "spaceport-agent-rows"
    ));
}

#[test]
fn the_folder_matches_without_case() {
    assert!(title_names_folder("π - Spaceport - Spaceport", "spaceport"));
    assert!(title_names_folder("π - spaceport", "SPACEPORT"));
}
