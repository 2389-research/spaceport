// ABOUTME: Bind the control connection to a verified peer before subscribing.
// ABOUTME: Gather placements and terminal records, including unplaced terminals.
use super::{Control, Error, Reply};
use crate::{
    Block, MAX_ROSTER_BYTES, Object, Principal, Result, Roster, Session, Status, TERMINAL,
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::json;
use std::collections::HashMap;
use std::io::{Read, Write};

mod layout;

#[cfg(test)]
mod tests;

#[derive(Debug, Deserialize, PartialEq, serde::Serialize)]
pub struct Pin {
    pub account: String,
    pub api_revision: u32,
    pub endpoint: String,
    pub host_id: String,
    pub instance_id: String,
    #[serde(deserialize_with = "crate::object")]
    pub principal: Principal,
    pub rex_version: String,
}

impl Pin {
    /// Validate the direct whoami response. The caller must still verify the login.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_ROSTER_BYTES {
            return Err(crate::Error::TooLarge);
        }
        let Object(pin): Object<Self> = serde_json::from_slice(bytes)?;
        pin.validate()?;
        Ok(pin)
    }

    fn validate(&self) -> Result<()> {
        self.principal.validate(
            &self.account,
            self.api_revision,
            &self.endpoint,
            &self.host_id,
            &self.instance_id,
            &self.rex_version,
        )
    }
}

#[derive(Deserialize)]
struct Server {
    api_revision: u32,
    host_id: String,
    instance_id: String,
    listeners: Vec<Object<Listener>>,
    tailscale: Option<Object<Tailscale>>,
}
#[derive(Deserialize)]
struct Tailscale {
    https: Option<Object<Https>>,
}
#[derive(Deserialize)]
struct Https {
    state: String,
    url: Option<String>,
}

#[derive(Deserialize)]
struct Listener {
    admission: String,
    endpoint: Option<String>,
    #[serde(default)]
    primary: bool,
    transport: String,
}
#[derive(Deserialize)]
struct Peer {
    account: String,
    principal: Object<Principal>,
}
#[derive(Deserialize)]
struct Version {
    api_revision: u32,
    rex_version: String,
}
#[derive(Deserialize)]
struct Catalog {
    #[serde(deserialize_with = "Option::deserialize")]
    sessions: Option<Vec<Object<Entry>>>,
}
#[derive(Deserialize)]
struct Entry {
    session_id: String,
}
#[derive(Deserialize)]
struct View {
    active_window_id: Option<String>,
    session_id: String,
    #[serde(default)]
    label: String,
    revision: u64,
    windows: Option<Vec<Object<Window>>>,
}
#[derive(Deserialize)]
struct Window {
    focused_block_id: Option<String>,
    #[serde(default)]
    label: String,
    window_id: String,
    layers: Vec<Object<Layer>>,
}
#[derive(Deserialize)]
struct Layer {
    bounds: [f32; 4],
    layout: Option<Object<layout::Node>>,
    layer_id: String,
    #[serde(deserialize_with = "Option::deserialize")]
    blocks: Option<Vec<Object<Placed>>>,
}
#[derive(Deserialize)]
struct Placed {
    block_id: String,
    creator_name: Option<String>,
}
#[derive(Deserialize)]
struct Members {
    #[serde(deserialize_with = "Option::deserialize")]
    clients: Option<Vec<serde::de::IgnoredAny>>,
}
#[derive(Deserialize)]
struct Listing {
    #[serde(deserialize_with = "Option::deserialize")]
    blocks: Option<Vec<Object<Listed>>>,
}
#[derive(Deserialize)]
struct Listed {
    block_id: String,
    creator_name: Option<String>,
    host_id: Option<String>,
    label: String,
    placement: String,
    window_id: Option<String>,
}

impl Reply {
    pub(super) fn decode<T: DeserializeOwned>(&self) -> Result<T> {
        let Object(body): Object<T> = serde_json::from_str(self.body.get())?;
        Ok(body)
    }
}

#[derive(Default)]
struct Scan {
    bytes: usize,
    marks: HashMap<String, u64>,
}

/// What one targeted re-read of a session found.
pub(super) enum Rescanned {
    Changed,
    /// The read could not settle for this session alone. Fall back to the catalog.
    Refresh,
    Unchanged,
}

impl Scan {
    fn read<T: DeserializeOwned>(&mut self, reply: Reply) -> Result<T> {
        self.bytes += reply.body.get().len();
        if self.bytes > MAX_ROSTER_BYTES {
            return Err(crate::Error::TooLarge);
        }
        reply.decode()
    }
}

impl<S: Read + Write> Control<S> {
    pub(crate) fn authenticate(&mut self, pin: &[u8]) -> Result<Roster> {
        let pin = Pin::decode(pin)?;
        let actual = self.identify(&pin.endpoint)?;
        if actual != pin {
            return Err(crate::Error::Identity);
        }
        Ok(Roster {
            account: pin.account,
            api_revision: pin.api_revision,
            endpoint: pin.endpoint,
            host_id: pin.host_id,
            instance_id: pin.instance_id,
            principal: pin.principal,
            rex_version: pin.rex_version,
            sessions: Vec::new(),
        })
    }

    // Discover only identity, never sessions. The local caller also compares
    // the returned socket with the path and kernel credentials it verified.
    pub(crate) fn identify(&mut self, endpoint: &str) -> Result<Pin> {
        let server: Server = self.call("server.status", json!({}))?.decode()?;
        let version: Version = self.call("server.version", json!({}))?.decode()?;
        let peer: Peer = self.call("server.whoami", json!({}))?.decode()?;
        let mut primary = None;
        for Object(listener) in server.listeners {
            if listener.transport != "unix" {
                return Err(crate::Error::Untrusted);
            }
            if listener.primary {
                if listener.admission != "peer_credentials" || primary.is_some() {
                    return Err(crate::Error::Untrusted);
                }
                primary = Some(listener.endpoint.ok_or(crate::Error::Untrusted)?);
            } else if listener.admission != "login_server" {
                return Err(crate::Error::Untrusted);
            }
        }
        let mut address = primary.ok_or(crate::Error::Untrusted)?;
        if crate::tailnet_host(endpoint).is_some() {
            let https = server
                .tailscale
                .and_then(|t| t.0.https)
                .ok_or(crate::Error::Untrusted)?
                .0;
            if https.state != "available" || https.url.as_deref() != Some(endpoint) {
                return Err(crate::Error::Identity);
            }
            address = endpoint.to_owned();
        }
        if version.api_revision != server.api_revision {
            return Err(crate::Error::Identity);
        }
        let pin = Pin {
            account: peer.account,
            api_revision: server.api_revision,
            endpoint: address,
            host_id: server.host_id,
            instance_id: server.instance_id,
            principal: peer.principal.0,
            rex_version: version.rex_version,
        };
        pin.validate()?;
        Ok(pin)
    }

    // Request the event subscription on the first scan of an epoch. A retry
    // re-reads the roster and never replays that request.
    pub(super) fn refresh(
        &mut self,
        roster: &mut Roster,
        subscribe: bool,
    ) -> Result<(u64, HashMap<String, u64>)> {
        'scan: for attempt in 0..3 {
            let first = if subscribe && attempt == 0 {
                self.call("session.attach_all", json!({"event_scope":"all"}))?
            } else {
                self.call("session.list", json!({}))?
            };
            let start = first.seq;
            let mut scan = Scan::default();
            let catalog: Catalog = scan.read(first)?;
            roster.sessions.clear();
            for Object(entry) in catalog.sessions.unwrap_or_default() {
                match self.session(entry.session_id, &mut scan) {
                    Err(crate::Error::Control(Error::Moving)) => continue 'scan,
                    result => roster.sessions.push(result?),
                }
            }
            roster.validate()?;
            // A reply may overtake an event already queued by Rex. Drain through a
            // final read before projecting status changes over their own snapshots.
            let end = self.call("session.list", json!({}))?;
            let latest: Catalog = end.decode()?;
            let deadline = (self.now)() + super::REQUEST_DEADLINE;
            while self.inbox.last < end.seq {
                let text = self.text_until(Some(deadline))?;
                self.inbox.receive(&text, "")?;
            }
            // Apply what the drain caught up with inside this pass. A view change
            // names its session, so re-read that session here instead of leaving
            // the consumed notice for the next cadence; a catalog change, a layout
            // that keeps moving or a spent rescan burst repeats the whole scan.
            let mut rescans = 0;
            loop {
                match self.inbox.reconcile(roster, start, &scan.marks)? {
                    super::Outcome::Refresh => continue 'scan,
                    super::Outcome::Unchanged | super::Outcome::Changed => break,
                    super::Outcome::Rescan(session) => {
                        if rescans >= super::RESCANS_PER_SETTLE {
                            continue 'scan;
                        }
                        rescans += 1;
                        match self.rescan(roster, &session, &mut scan.marks)? {
                            Rescanned::Refresh => continue 'scan,
                            Rescanned::Unchanged | Rescanned::Changed => {}
                        }
                    }
                }
            }
            if latest
                .sessions
                .unwrap_or_default()
                .iter()
                .map(|Object(s)| &s.session_id)
                .eq(roster.sessions.iter().map(|s| &s.session_id))
            {
                return Ok((start, scan.marks));
            }
        }
        Err(Error::Moving.into())
    }

    // Re-read only the session whose view changed and keep its catalog position.
    // A layout that keeps moving, or a session the server no longer holds, needs
    // the catalog pass that owns creation, removal and ordering.
    pub(super) fn rescan(
        &mut self,
        roster: &mut Roster,
        session: &str,
        marks: &mut HashMap<String, u64>,
    ) -> Result<Rescanned> {
        let Some(index) = roster.sessions.iter().position(|s| s.session_id == session) else {
            return Ok(Rescanned::Refresh);
        };
        let mut scan = Scan::default();
        let next = match self.session(session.to_owned(), &mut scan) {
            Err(crate::Error::Control(Error::Moving)) => return Ok(Rescanned::Refresh),
            result => result?,
        };
        next.validate()?;
        let previous = &roster.sessions[index];
        // A session can return under its old ID but never behind a revision this
        // roster already published.
        if next.revision < previous.revision {
            return Err(crate::Error::StaleView);
        }
        let changed = *previous != next;
        // Retire the marks of blocks this session dropped, then adopt the reply
        // boundaries read above so later status events still apply in order.
        for block in &previous.blocks {
            marks.remove(&block.block_id);
        }
        for (block, seq) in scan.marks {
            if marks.insert(block, seq).is_some() {
                return Err(crate::Error::Identity);
            }
        }
        roster.sessions[index] = next;
        roster.validate()?;
        Ok(if changed {
            Rescanned::Changed
        } else {
            Rescanned::Unchanged
        })
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) fn verify_target(&mut self, session: &str, block: &str) -> Result<Session> {
        // The caller subscribes before reading the view. Never broaden the subscription here.
        let view = self.session(session.to_owned(), &mut Scan::default())?;
        view.validate()?;
        if !view.blocks.iter().any(|b| {
            b.block_id == block
                && b.status.is_some()
                && b.window_id.is_some()
                && b.layer_id.is_some()
        }) {
            return Err(crate::Error::Identity);
        }
        Ok(view)
    }

    fn session(&mut self, session_id: String, scan: &mut Scan) -> Result<Session> {
        let target = json!({"session_id":session_id});
        let view: View = scan.read(self.call("session.view", target.clone())?)?;
        if view.session_id != session_id {
            return Err(crate::Error::Identity);
        }
        let mut placed = view.placements(scan)?;
        let members: Members = scan.read(self.call("session.list_clients", target.clone())?)?;
        let listing: Listing = scan.read(self.call("session.list_blocks", target.clone())?)?;
        // A transfer changes the source and destination separately. Reject a split
        // view/list read before binding a block to a layer or requesting its status.
        let latest: View = self.call("session.view", target)?.decode()?;
        if latest.session_id != session_id {
            return Err(crate::Error::Identity);
        }
        if latest.revision < view.revision {
            return Err(crate::Error::StaleView);
        }
        if latest.revision > view.revision {
            return Err(Error::Moving.into());
        }
        let mut blocks = Vec::new();
        for Object(item) in listing.blocks.unwrap_or_default() {
            let (layer_id, placement) = match (
                item.placement.as_str(),
                placed.remove(item.block_id.as_str()),
            ) {
                ("placed", Some(location))
                    if Some(location.window) == item.window_id.as_deref()
                        && location.creator == item.creator_name.as_deref() =>
                {
                    (Some(location.layer.to_owned()), Some(location.placement))
                }
                ("detached", None) if item.window_id.is_none() => (None, None),
                _ => return Err(crate::Error::Identity),
            };
            let status = if item.creator_name.as_deref() == Some(TERMINAL) {
                let reply = self.call(
                    crate::api::STATUS,
                    json!({"session_id":session_id,"block_id":item.block_id,"args":{}}),
                )?;
                if scan
                    .marks
                    .insert(item.block_id.clone(), reply.seq)
                    .is_some()
                {
                    return Err(crate::Error::Identity);
                }
                Some(scan.read::<Status>(reply)?)
            } else {
                None
            };
            blocks.push(Block {
                block_id: item.block_id,
                creator_name: item.creator_name,
                host_id: item.host_id,
                label: item.label,
                layer_id,
                placement,
                status,
                window_id: item.window_id,
            });
        }
        if !placed.is_empty() {
            return Err(crate::Error::Identity);
        }
        Ok(Session {
            blocks,
            label: view.label,
            member_count: members.clients.unwrap_or_default().len(),
            revision: view.revision,
            session_id,
        })
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) fn check_screen(reply: &Reply, session: &str, block: &str, revision: u64) -> Result<()> {
    let view: View = reply.decode()?;
    if view.session_id != session {
        return Err(crate::Error::Identity);
    }
    if view.revision != revision {
        return Err(Error::Moving.into());
    }
    let placements = view.placements(&mut Scan::default())?;
    if placements.get(block).ok_or(Error::Moving)?.creator != Some(TERMINAL) {
        return Err(crate::Error::Identity);
    }
    Ok(())
}
