// ABOUTME: Checks how `spaceport share` reads its arguments and refuses them.
// ABOUTME: One verb, one answer: a list of peers, read-only and by counts.
use super::*;
use crate::cli::CliError;
use crate::cli::control::{ControlCommand, Invocation, ShareCommand};

fn parse(args: &[&str]) -> Result<Invocation, CliError> {
    LaunchOptions::parse(args.iter().copied()).map(|options| match options.mode {
        LaunchMode::Control(invocation) => invocation,
        mode => panic!("{args:?} parsed as {mode:?}"),
    })
}

#[test]
fn list_is_the_one_verb_sharing_has() {
    assert_eq!(
        parse(&["share", "list"]).unwrap().command,
        ControlCommand::Share(ShareCommand::List)
    );
    assert!(parse(&["share", "list", "--json"]).unwrap().json);
}

#[test]
fn a_family_with_no_verb_names_the_one_it_has() {
    assert_eq!(
        parse(&["share"]).unwrap_err(),
        CliError::MissingArgument {
            command: "share",
            what: "list",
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
}
