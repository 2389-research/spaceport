//! `share`: the peers this instance can see, and the explicit peer tickets it
//! polls. Answered from this process's files alone.
use super::{Args, CliError, unknown};

/// What `share` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareCommand {
    /// Every instance sharing this machine's directory, by its counts.
    List,
    /// The explicit peer tickets configured in `share_peers`.
    Peer(PeerCommand),
}

/// What `share peer` does to the configured tickets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeerCommand {
    /// Add one validated ticket to `share_peers`.
    Add(String),
    /// Remove a ticket, by its parsed endpoint id or exact text.
    Remove(String),
    /// List the configured tickets.
    List,
}

pub(super) const SHARE_USAGE: &str = "spaceport share list\n    The Spaceport instances sharing this machine, each by its session and\n    agent counts and nothing else: signed presence records read from this\n    instance's own directory. Read-only, and answered by this process: no\n    Spaceport has to run, no socket is opened, and nothing is typed into,\n    focused or changed. Sharing is off until `share_enabled` is set, and\n    while it is off nothing is read: turn it on with\n    `spaceport config set share_enabled true`. A record whose window\n    has passed is counted and left out: silence at expiry is revocation.\n    Exits 4 when no peer is left there, and 1 when the directory cannot be\n    read.\nspaceport share peer list\n    The explicit peer tickets configured in `share_peers`, each with its\n    shortened endpoint id and addresses. Answers from this process's own\n    settings file; no Spaceport has to run. --json answers with peers, each\n    a ticket and its endpoint id. Exits 4 when none is configured.\nspaceport share peer add TICKET\n    Validate TICKET with the constellation transport and add it to\n    share_peers in spaceport/config.local.toml. A malformed or addressless\n    ticket, or one whose endpoint id is already configured, is refused (exit\n    1, `invalid_request`) and the file left as it was. Spaceport polls it\n    while sharing is on.\nspaceport share peer remove TICKET\n    Remove TICKET from share_peers: by its parsed endpoint id when it parses,\n    else by its exact text. Exits 4 when it is not configured.";

pub(super) fn share(args: &mut Args) -> Result<ShareCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::MissingArgument {
            command: "share",
            what: "list or peer",
        });
    };
    match verb.to_str() {
        Some("list") => Ok(ShareCommand::List),
        Some("peer") => peer(args).map(ShareCommand::Peer),
        _ => Err(unknown("share", verb)),
    }
}

fn peer(args: &mut Args) -> Result<PeerCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::MissingArgument {
            command: "share peer",
            what: "add, remove, or list",
        });
    };
    Ok(match verb.to_str() {
        Some("list") => PeerCommand::List,
        Some("add") => PeerCommand::Add(args.required_text("TICKET")?),
        Some("remove") => PeerCommand::Remove(args.required_text("TICKET")?),
        _ => return Err(unknown("share peer", verb)),
    })
}
