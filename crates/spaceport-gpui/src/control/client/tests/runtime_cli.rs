//! A reader allowed only this client's help must still find the program that
//! drives a pane. `spaceport --help`, `spaceport tab --help` and
//! `spaceport skill` named `herdr` and never `hc`, so a Core terminal looked
//! like something no command could reach (A52 finding 1).
use super::*;

const SKILL: &str = include_str!("../../../../../../skills/spaceport/SKILL.md");
const CLI_DOC: &str = include_str!("../../../../../../docs/cli.md");

#[test]
fn the_help_text_names_a_core_terminal_s_cli() {
    let overview = help::usage(None);
    assert!(overview.contains("`hc`"), "{overview}");
    assert!(
        overview.contains("herdr-core (Core) terminal"),
        "{overview}"
    );
    let tab = help::usage(Some("tab"));
    assert!(tab.contains("`hc`"), "{tab}");
    // A reader is told the Herdr 1 CLI too, so neither runtime is a guess.
    assert!(tab.contains("`herdr`"), "{tab}");
}

#[test]
fn the_skill_and_the_cli_doc_name_a_core_terminal_s_cli() {
    for (name, text) in [("skill", SKILL), ("docs/cli.md", CLI_DOC)] {
        assert!(text.contains("`hc`"), "{name} names no `hc`");
        assert!(text.contains("herdr-core"), "{name} names no herdr-core");
        assert!(text.contains("`herdr`"), "{name} names no `herdr`");
    }
}
