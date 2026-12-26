// ABOUTME: Checks the directory on built-in agent rows, including titles that name it.
// ABOUTME: Keeps the app icon even when a partial snapshot has no working directory.
use super::*;

fn row(title: &str, folder: &str) -> TerminalRow {
    TerminalRow {
        title: Some(title.into()),
        tab_number: Some("#1".into()),
        directory: Some(folder.into()),
    }
}

#[test]
fn the_directory_stays_beside_the_icon_regardless_of_the_title() {
    for title in [
        "Review layout | spaceport",
        "π - spaceport - spaceport",
        "π - atlas - spaceport",
        "π - atlas - notes",
        "fix flaky rex probe",
    ] {
        let lines = row(title, "spaceport").lines("π");
        assert_eq!(
            lines[0],
            [
                token(TokenKind::StateIcon),
                text(title, TextRole::Workspace)
            ]
        );
        assert_eq!(
            lines[1],
            [
                text("π", TextRole::Agent),
                text("spaceport", TextRole::Directory)
            ]
        );
    }
}

#[test]
fn a_missing_directory_leaves_the_icon_without_a_placeholder() {
    let mut row = row("Review", "spaceport");
    row.directory = None;
    let lines = row.lines("Codex");
    assert_eq!(lines[1], [text("Codex", TextRole::Agent)]);
}
