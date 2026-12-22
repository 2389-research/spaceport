// ABOUTME: Checks how `spaceport share` reads its arguments and refuses them.
// ABOUTME: Covers the peer list, the peer ticket commands and unknown verbs.
use super::*;
use crate::cli::CliError;
use crate::cli::control::{ControlCommand, Invocation, PeerCommand, ShareCommand};

fn parse(args: &[&str]) -> Result<Invocation, CliError> {
    LaunchOptions::parse(args.iter().copied()).map(|options| match options.mode {
        LaunchMode::Control(invocation) => invocation,
        mode => panic!("{args:?} parsed as {mode:?}"),
    })
}

#[test]
fn list_is_a_verb_sharing_has() {
    assert_eq!(
        parse(&["share", "list"]).unwrap().command,
        ControlCommand::Share(ShareCommand::List)
    );
    assert!(parse(&["share", "list", "--json"]).unwrap().json);
}

#[test]
fn peer_list_add_and_remove_parse_with_their_tickets() {
    assert_eq!(
        parse(&["share", "peer", "list"]).unwrap().command,
        ControlCommand::Share(ShareCommand::Peer(PeerCommand::List))
    );
    assert_eq!(
        parse(&["share", "peer", "add", "{\"id\":\"a\"}"])
            .unwrap()
            .command,
        ControlCommand::Share(ShareCommand::Peer(PeerCommand::Add(
            "{\"id\":\"a\"}".into()
        )))
    );
    assert_eq!(
        parse(&["share", "peer", "remove", "junk"]).unwrap().command,
        ControlCommand::Share(ShareCommand::Peer(PeerCommand::Remove("junk".into())))
    );
    assert_eq!(
        parse(&["share", "peer"]).unwrap_err(),
        CliError::MissingArgument {
            command: "share peer",
            what: "add, remove, or list",
        }
    );
    assert_eq!(
        parse(&["share", "peer", "add"]).unwrap_err(),
        CliError::MissingArgument {
            command: "share",
            what: "TICKET",
        }
    );
}

#[test]
fn a_family_with_no_verb_names_the_ones_it_has() {
    assert_eq!(
        parse(&["share"]).unwrap_err(),
        CliError::MissingArgument {
            command: "share",
            what: "list or peer",
        }
    );
}

#[test]
fn a_verb_sharing_does_not_have_is_refused() {
    assert_eq!(
        parse(&["share", "publish"]).unwrap_err(),
        CliError::UnknownCommand {
            family: "share",
            command: "publish".into(),
        }
    );
    assert_eq!(
        parse(&["share", "peer", "publish"]).unwrap_err(),
        CliError::UnknownCommand {
            family: "share peer",
            command: "publish".into(),
        }
    );
}
