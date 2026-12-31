// ABOUTME: Checks how `spaceport deck` reads its arguments and refuses them.
// ABOUTME: Covers preview, install, uninstall, the two path options and the shared --window.
use super::*;
use crate::cli::CliError;
use crate::cli::control::{ControlCommand, DeckCommand, DeckOptions, Invocation};

fn parse(args: &[&str]) -> Result<Invocation, CliError> {
    LaunchOptions::parse(args.iter().copied()).map(|options| match options.mode {
        LaunchMode::Control(invocation) => invocation,
        mode => panic!("{args:?} parsed as {mode:?}"),
    })
}

#[test]
fn preview_install_and_uninstall_parse_with_their_paths() {
    let plain = DeckOptions {
        app: Some("/opt/spaceport/bin/spaceport".into()),
        config: Some("/tmp/decker/config.toml".into()),
    };
    assert_eq!(
        parse(&[
            "deck",
            "preview",
            "--config",
            "/tmp/decker/config.toml",
            "--app",
            "/opt/spaceport/bin/spaceport",
        ])
        .unwrap()
        .command,
        ControlCommand::Deck(DeckCommand::Preview(plain.clone()))
    );
    assert_eq!(
        parse(&[
            "deck",
            "install",
            "--config",
            "/tmp/decker/config.toml",
            "--app",
            "/opt/spaceport/bin/spaceport",
            "--window",
            "7",
            "--json",
        ])
        .map(|invocation| (invocation.command, invocation.json, invocation.window))
        .unwrap(),
        (
            ControlCommand::Deck(DeckCommand::Install(plain)),
            true,
            Some(7)
        )
    );
    assert_eq!(
        parse(&["deck", "uninstall", "--config", "/tmp/decker/config.toml"])
            .unwrap()
            .command,
        ControlCommand::Deck(DeckCommand::Uninstall {
            config: Some("/tmp/decker/config.toml".into()),
        })
    );
    assert_eq!(
        parse(&["deck", "uninstall"]).unwrap().command,
        ControlCommand::Deck(DeckCommand::Uninstall { config: None })
    );
}

#[test]
fn a_deck_verb_or_option_that_is_not_one_is_refused() {
    assert_eq!(
        parse(&["deck"]).unwrap_err(),
        CliError::MissingArgument {
            command: "deck",
            what: "preview, install, or uninstall",
        }
    );
    assert!(matches!(
        parse(&["deck", "remove"]).unwrap_err(),
        CliError::UnknownCommand { family: "deck", .. }
    ));
    assert_eq!(
        parse(&["deck", "preview", "--config"]).unwrap_err(),
        CliError::MissingValue("--config")
    );
    assert!(matches!(
        parse(&["deck", "preview", "--spaceport", "/x"]).unwrap_err(),
        CliError::Unexpected {
            command: "deck",
            ..
        }
    ));
    assert!(matches!(
        parse(&["deck", "preview", "--window", "seven"]).unwrap_err(),
        CliError::InvalidValue("--window")
    ));
}

#[test]
fn deck_help_lists_its_three_verbs() {
    let invocation = parse(&["deck", "--help"]).unwrap();
    assert_eq!(
        invocation.command,
        ControlCommand::Help("deck"),
        "--help answers the family's own usage"
    );
    let usage = crate::control::client::help::usage(Some("deck"));
    for verb in ["deck preview", "deck install", "deck uninstall"] {
        assert!(usage.contains(verb), "the usage misses `{verb}`");
    }
    for option in ["--config PATH", "--app PATH", "--window ID"] {
        assert!(usage.contains(option), "the usage misses `{option}`");
    }
}
