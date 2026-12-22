//! `share peer`: the explicit peer tickets in `share_peers`, read and changed
//! from this process's local settings file.
//!
//! A ticket is validated with the constellation transport's own codec before
//! it is stored, so a malformed or addressless ticket never reaches the
//! config. List, add and remove answer without a running app.
use super::super::Output;
use crate::cli::control::PeerCommand;
use crate::config::Config;
use crate::control::ErrorCode;
use serde_json::{Value, json};
use spaceport_constellation::{EndpointAddr, EndpointId, parse_ticket};
use std::path::Path;

pub(super) fn peer(command: PeerCommand) -> crate::Result<Output> {
    let path = Config::path()?;
    let daemon = crate::config::view_settings_path(spaceport_client::local_var);
    peer_at(command, &path, &daemon)
}

pub(super) fn peer_at(command: PeerCommand, path: &Path, daemon: &Path) -> crate::Result<Output> {
    match command {
        PeerCommand::Add(ticket) => add(path, daemon, &ticket),
        PeerCommand::Remove(ticket) => remove(path, daemon, &ticket),
        PeerCommand::List => list(path),
    }
}

/// Adds `ticket` to `share_peers` in the local overrides at `path`: validated
/// with the constellation codec, refused when its endpoint id is already
/// configured, and written in its configured order. Answers the id it added.
pub(crate) fn add_peer_at(path: &Path, daemon: &Path, ticket: &str) -> crate::Result<EndpointId> {
    let address = parsed(ticket)?;
    let (_lock, local) = Config::prepare_files(path)?;
    add_ticket(path, &local, daemon, &address)
}

fn add(path: &Path, daemon: &Path, ticket: &str) -> crate::Result<Output> {
    // The ticket is checked before anything is prepared, so a malformed one
    // leaves the settings files as they were.
    let address = parsed(ticket)?;
    let (_lock, local) = Config::prepare_files(path)?;
    let id = add_ticket(path, &local, daemon, &address)?;
    Ok(Output::message(format!(
        "Added peer {} to share_peers in {}; Spaceport polls it while sharing is on",
        short_id(&id.to_string()),
        local.display()
    )))
}

/// `ticket` as the constellation codec reads it, or why it is refused.
fn parsed(ticket: &str) -> crate::Result<EndpointAddr> {
    parse_ticket(ticket).map_err(|error| refused(error.to_string()))
}

/// The write both the CLI and the Settings window share, with the lock
/// already held, the ticket parsed, and the local overrides path resolved.
/// `path` is the settings file whose overrides `read_peers` reads.
fn add_ticket(
    path: &Path,
    local: &Path,
    daemon: &Path,
    address: &EndpointAddr,
) -> crate::Result<EndpointId> {
    let id = address.id;
    let mut peers = read_peers(path)?;
    if peers
        .iter()
        .any(|text| parse_ticket(text).is_ok_and(|configured| configured.id == id))
    {
        return Err(refused(format!(
            "Peer {} is already configured in share_peers",
            short_id(&id.to_string())
        )));
    }
    peers.push(spaceport_constellation::ticket_text(address));
    write(local, daemon, &peers)?;
    Ok(id)
}

fn remove(path: &Path, daemon: &Path, ticket: &str) -> crate::Result<Output> {
    let id = parse_ticket(ticket).ok().map(|address| address.id);
    let (_lock, local) = Config::prepare_files(path)?;
    let mut peers = read_peers(path)?;
    let before = peers.len();
    peers.retain(|text| !matches(text, ticket, id));
    if peers.len() == before {
        return Ok(
            Output::message(format!("No peer {ticket} is configured in share_peers")).nothing(),
        );
    }
    write(&local, daemon, &peers)?;
    let label = match id {
        Some(id) => short_id(&id.to_string()),
        None => ticket.to_owned(),
    };
    Ok(Output::message(format!(
        "Removed peer {label} from share_peers in {}",
        local.display()
    )))
}

fn matches(text: &str, ticket: &str, id: Option<EndpointId>) -> bool {
    match id {
        Some(id) => parse_ticket(text).is_ok_and(|configured| configured.id == id),
        None => text == ticket,
    }
}

fn list(path: &Path) -> crate::Result<Output> {
    let peers = read_peers(path)?;
    let mut rows = Vec::with_capacity(peers.len());
    let mut lines = Vec::with_capacity(peers.len());
    for ticket in &peers {
        match parse_ticket(ticket) {
            Ok(address) => {
                let id = address.id.to_string();
                let addresses: Vec<String> =
                    address.addrs.iter().map(ToString::to_string).collect();
                lines.push(format!("{}  {}", short_id(&id), addresses.join(", ")));
                rows.push(json!({ "ticket": ticket, "id": id }));
            }
            Err(_) => {
                lines.push(format!("{ticket}  (not a valid peer ticket)"));
                rows.push(json!({ "ticket": ticket, "id": Value::Null }));
            }
        }
    }
    let text = if peers.is_empty() {
        "No peers are configured in share_peers.\n\
         Add one with: spaceport share peer add TICKET"
            .to_owned()
    } else {
        format!(
            "Configured peers:\n{}\n{}",
            lines.join("\n"),
            super::peers(peers.len())
        )
    };
    let answer = Output::data(text, &json!({ "peers": rows }))?;
    Ok(if peers.is_empty() {
        answer.nothing()
    } else {
        answer
    })
}

fn read_peers(path: &Path) -> crate::Result<Vec<String>> {
    let Some((value, _layer)) = Config::effective_value_at(path, "share_peers")? else {
        return Ok(Vec::new());
    };
    let Some(array) = value.as_array() else {
        return Err(refused("share_peers must be a list of ticket texts"));
    };
    let mut peers = Vec::with_capacity(array.len());
    for value in array {
        let Some(text) = value.as_str() else {
            return Err(refused("share_peers must be a list of ticket texts"));
        };
        peers.push(text.to_owned());
    }
    Ok(peers)
}

fn write(local: &Path, daemon: &Path, peers: &[String]) -> crate::Result<()> {
    let mut array = toml_edit::Array::new();
    for peer in peers {
        array.push(peer.as_str());
    }
    Config::edit_key_at(
        local,
        daemon,
        "share_peers",
        Some(toml_edit::Value::Array(array)),
    )?;
    Ok(())
}

fn short_id(id: &str) -> String {
    let mut short: String = id.chars().take(8).collect();
    short.push('…');
    short
}

fn refused(message: impl Into<String>) -> crate::Error {
    crate::control::Error::Rejected {
        code: ErrorCode::InvalidRequest,
        message: message.into(),
    }
    .into()
}
