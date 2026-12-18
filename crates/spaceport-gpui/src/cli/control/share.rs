//! `share`: the peers this instance can see, read-only and by counts alone.
use super::{Args, CliError, unknown};

/// `share list`: what peers left in this instance's directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareCommand {
    /// Every instance sharing this machine's directory, by its counts.
    List,
}

pub(super) const SHARE_USAGE: &str = "spaceport share list\n    The Spaceport instances sharing this machine, each by its session and\n    agent counts and nothing else: signed presence records read from this\n    instance's own directory. Read-only, and answered by this process: no\n    Spaceport has to run, no socket is opened, and nothing is typed into,\n    focused or changed. Sharing is off until `share_enabled` is set, and\n    while it is off nothing is read: turn it on with\n    `spaceport config set share_enabled true`. A record whose window\n    has passed is counted and left out: silence at expiry is revocation.\n    Exits 4 when no peer is left there, and 1 when the directory cannot be\n    read.";

pub(super) fn share(args: &mut Args) -> Result<ShareCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::MissingArgument {
            command: "share",
            what: "list",
        });
    };
    match verb.to_str() {
        Some("list") => Ok(ShareCommand::List),
        _ => Err(unknown("share", verb)),
    }
}
