//! `spaceport --help` is the control overview from `help::usage(None)`: the
//! commands, the shared `--json` and `--window` options and the exit
//! statuses, then the options that launch the app itself.
use super::*;
use crate::control::help;

/// Where the overview ends and the app's own launch options begin.
const LAUNCH: &str = "spaceport [--socket CLIENT_SOCKET]";

/// The launch part of the help text, which follows the control overview.
fn launch_part(text: &str) -> &str {
    let at = text
        .find(LAUNCH)
        .unwrap_or_else(|| panic!("no launch options in {text}"));
    &text[at..]
}

#[test]
fn help_text_starts_with_the_control_overview() {
    let text = help_text();
    assert!(text.starts_with(&help::usage(None)), "{text}");
}

#[test]
fn launch_options_follow_the_exit_statuses() {
    let text = help_text();
    let statuses = text
        .find("Exit status:")
        .unwrap_or_else(|| panic!("no exit statuses in {text}"));
    let launch = text
        .find(LAUNCH)
        .unwrap_or_else(|| panic!("no launch options in {text}"));
    assert!(statuses < launch, "{text}");
    for option in ["--socket CLIENT_SOCKET", "--help", "--build-info"] {
        assert!(
            launch_part(&text).contains(option),
            "the launch options miss {option}: {text}"
        );
    }
    // One exit status table, so an agent reads the same statuses once.
    assert_eq!(text.matches("Exit status:").count(), 1, "{text}");
}

#[test]
fn the_socket_option_names_the_client_socket_it_attaches_to() {
    let text = help_text();
    let launch = launch_part(&text);
    // `herdr status server` prints `herdr.sock`, which the app cannot attach
    // to; the launch options have to name the socket that works (issue #1178).
    assert!(launch.contains("herdr-client.sock"), "{launch}");
    assert!(launch.contains("herdr.sock"), "{launch}");
}

#[test]
fn the_launch_options_do_not_list_the_commands_again() {
    let text = help_text();
    let launch = launch_part(&text);
    assert!(!launch.contains("Commands for the running app"), "{launch}");
    for family in control::FAMILIES {
        assert!(
            !launch.contains(&format!("  {:<14}", family.name)),
            "`{}` is listed outside the overview: {launch}",
            family.name
        );
    }
}
