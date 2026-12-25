// ABOUTME: Read Rex observations over local sockets, Tailscale HTTPS or SSH.
// ABOUTME: Keep terminal status independent from process and connection state.
//! Passive Rex control observations and independent Lua samples.
//! The observer never joins a session. The desktop terminal worker attaches to
//! the selected device pane for shared input. Only fixtures claim size ownership.

mod api;
pub mod control;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod device;
mod error;
mod events;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod local;
mod object;
#[cfg(test)]
mod replay;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod ssh;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod surface;
mod watch;

use std::collections::{BTreeMap, HashSet};

pub use api::RosterApi;
pub use error::{Error, Result};
pub use events::trace_status;
pub use object::Object;
use object::{object, optional_object};
use serde::{Deserialize, Deserializer, Serialize, de::IntoDeserializer};
pub use watch::watch;

/// Limit one diagnostic read, independently of the server's event buffering.
pub const MAX_ROSTER_BYTES: usize = 1024 * 1024;
/// The one control API revision this client speaks. The handshake asks for exactly
/// this one, and a server that no longer serves it refuses the connection.
const API_REVISION: u32 = 31;
const MAX_RECORDS: usize = 256;
const TERMINAL: &str = "com.superlogical.terminal";

#[derive(Deserialize, PartialEq, Serialize)]
pub struct Roster {
    pub account: String,
    pub api_revision: u32,
    pub endpoint: String,
    pub host_id: String,
    pub instance_id: String,
    #[serde(deserialize_with = "object")]
    pub principal: Principal,
    pub rex_version: String,
    #[serde(deserialize_with = "lua_list")]
    pub sessions: Vec<Session>,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct Principal {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gid: Option<u32>,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tags: Option<Vec<String>>,
    pub transport: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

#[derive(Deserialize, PartialEq, Serialize)]
pub struct Session {
    #[serde(deserialize_with = "lua_list")]
    pub blocks: Vec<Block>,
    pub label: String,
    pub member_count: usize,
    pub revision: u64,
    pub session_id: String,
}

#[derive(Deserialize, PartialEq, Serialize)]
pub struct Block {
    pub block_id: String,
    pub creator_name: Option<String>,
    pub host_id: Option<String>,
    pub label: String,
    pub layer_id: Option<String>,
    /// Only native views include the split tree. Diagnostic rosters keep their wire format.
    #[serde(skip)]
    pub placement: Option<Placement>,
    #[serde(default, deserialize_with = "optional_object")]
    pub status: Option<Status>,
    pub window_id: Option<String>,
}

/// Window order and window-relative geometry from the same revision as the block.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    pub active_window: bool,
    pub focused: bool,
    pub layer_index: usize,
    /// Left, top, width and height, each as a fraction of the full window.
    pub rect: [f32; 4],
    pub window_index: usize,
    pub window_label: String,
}

#[derive(Deserialize, PartialEq, Serialize)]
pub struct Status {
    #[serde(deserialize_with = "lua_list")]
    pub records: Vec<Record>,
}

/// The most unknown record fields one report keeps, and the most serialized
/// bytes each may take, so a newer server cannot grow a fleet answer without
/// bound. Parsing itself allocates no more than the message frame caps
/// (`MAX_ROSTER_BYTES` and the control reply bound); only these bounded fields
/// survive into the answer. Extra fields are dropped; the known record still
/// decodes.
const MAX_UNKNOWN_FIELDS: usize = 8;
const MAX_UNKNOWN_BYTES: usize = 256;
const MAX_UNKNOWN_KEY_CHARS: usize = 64;

/// Record fields this client does not know, kept as bounded JSON data so a
/// newer Rex does not lose them, and never read as instructions.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Unknown(pub BTreeMap<String, serde_json::Value>);

impl Unknown {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<'de> Deserialize<'de> for Unknown {
    fn deserialize<D: Deserializer<'de>>(input: D) -> std::result::Result<Self, D::Error> {
        let all = BTreeMap::<String, serde_json::Value>::deserialize(input)?;
        Ok(Self(
            all.into_iter()
                .filter(|(key, value)| {
                    !key.is_empty()
                        && key.chars().count() <= MAX_UNKNOWN_KEY_CHARS
                        && !key.chars().any(char::is_control)
                        && serde_json::to_vec(value)
                            .is_ok_and(|bytes| bytes.len() <= MAX_UNKNOWN_BYTES)
                })
                .take(MAX_UNKNOWN_FIELDS)
                .collect(),
        ))
    }
}

/// The process a status record names as its owner, when it names one.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Owner {
    pub name: String,
    pub pid: u32,
}

#[derive(Deserialize, PartialEq, Serialize)]
pub struct Record {
    /// The program the terminal names for this record, when it names one.
    pub app: Option<String>,
    pub effective_app: Option<String>,
    #[serde(default)]
    pub id: String,
    pub kind: Option<String>,
    /// Why the terminal holds this state, when it gives a reason.
    pub msg: Option<String>,
    /// The process that owns the terminal, when the server names one.
    pub owner: Option<Owner>,
    /// A bounded progress reading, when the server sends one.
    pub progress: Option<u8>,
    #[serde(deserialize_with = "state_name")]
    pub state: State,
    /// What the terminal says it is doing, when it says.
    pub title: Option<String>,
    /// Fields a newer server sent that this client does not know, bounded.
    #[serde(flatten)]
    pub unknown: Unknown,
    pub updated_at: String,
}

/// Most urgent first. Keep each child for attribution.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Blocked,
    Error,
    Working,
    Done,
    Idle,
    #[serde(other)]
    Unknown,
}

impl Roster {
    /// Reject the whole observation on ambiguity. This read grants no authority to act.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_ROSTER_BYTES {
            return Err(Error::TooLarge);
        }
        let Object(roster): Object<Self> = serde_json::from_slice(bytes)?;
        roster.validate()?;
        Ok(roster)
    }

    fn validate(&self) -> Result<()> {
        self.principal.validate(
            &self.account,
            self.api_revision,
            &self.endpoint,
            &self.host_id,
            &self.instance_id,
            &self.rex_version,
        )?;
        let mut ids = HashSet::new();
        for session in &self.sessions {
            if !valid_id(&session.session_id) || !ids.insert(&session.session_id) {
                return Err(Error::Identity);
            }
            session.validate()?;
        }
        Ok(())
    }
}

impl Principal {
    fn validate(
        &self,
        account: &str,
        revision: u32,
        endpoint: &str,
        host: &str,
        instance: &str,
        version: &str,
    ) -> Result<()> {
        // This is the newest revision the server speaks, so a higher one is not
        // a refusal. The control handshake agrees on ours exactly. A roster
        // sampled through Rex's own CLI has no such handshake, so there this
        // proves only the lower bound. The version only names the build.
        if revision < API_REVISION {
            return Err(Error::Incompatible(revision));
        }
        let trusted = match (self.kind.as_str(), self.transport.as_str()) {
            ("peer", "unix") => {
                self.uid.is_some()
                    && self.gid.is_some()
                    && self.user_id.is_none()
                    && endpoint.strip_prefix("unix:///").is_some_and(valid_id)
            }
            ("tailscale", "tailscale") => {
                self.uid.is_none()
                    && self.gid.is_none()
                    && self.user_id.as_deref().is_some_and(valid_id)
                    && tailnet_host(endpoint).is_some()
            }
            _ => false,
        };
        if !trusted || self.tags.as_ref().is_some_and(|tags| !tags.is_empty()) {
            return Err(Error::Untrusted);
        }
        if ![account, host, instance, version].into_iter().all(valid_id) {
            return Err(Error::Identity);
        }
        Ok(())
    }
}

impl Session {
    fn validate(&self) -> Result<()> {
        let mut ids = HashSet::new();
        for block in &self.blocks {
            if !valid_id(&block.block_id)
                || !ids.insert(&block.block_id)
                || block.host_id.as_deref().is_some_and(|id| !valid_id(id))
                || block.window_id.is_some() != block.layer_id.is_some()
                || block.layer_id.as_deref().is_some_and(|id| !valid_id(id))
                || block.window_id.as_deref().is_some_and(|id| !valid_id(id))
            {
                return Err(Error::Identity);
            }
            if (block.creator_name.as_deref() == Some(TERMINAL)) != block.status.is_some() {
                return Err(Error::Status);
            }
            if let Some(status) = &block.status {
                if status.records.len() > MAX_RECORDS {
                    return Err(Error::Status);
                }
                let mut records = HashSet::new();
                for record in &status.records {
                    if !records.insert(&record.id) || !record.valid() {
                        return Err(Error::Status);
                    }
                }
            }
        }
        Ok(())
    }
}

impl Block {
    /// A nonterminal has no attention state. A silent terminal has unknown status.
    pub fn attention(&self) -> Option<State> {
        self.status.as_ref().map(Status::attention)
    }
}

impl Status {
    pub fn attention(&self) -> State {
        self.records
            .iter()
            .map(|record| record.state)
            .min()
            .unwrap_or(State::Unknown)
    }
}

impl Record {
    fn valid(&self) -> bool {
        valid_record_id(&self.id) && !self.updated_at.is_empty()
    }
}

// OSC 7501 allows an unnamed root and up to eight nonempty ASCII segments.
fn valid_record_id(id: &str) -> bool {
    id.is_empty()
        || (id.len() <= 128
            && id.split('/').count() <= 8
            && id.split('/').all(|part| {
                (1..=32).contains(&part.len())
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
            }))
}

/// Built-in Rex HTTPS uses the node's complete MagicDNS name on port 443.
fn tailnet_host(endpoint: &str) -> Option<&str> {
    let host = endpoint.strip_prefix("https://")?;
    let name = host.strip_suffix(".ts.net")?;
    (host.len() <= 253
        && name.contains('.')
        && name.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        }))
    .then_some(host)
}

fn valid_id(id: &str) -> bool {
    !id.trim().is_empty() && !id.chars().any(char::is_control)
}

// The method schema accepts only strings. Serde also accepts tagged objects for enums.
fn state_name<'de, D: Deserializer<'de>>(input: D) -> std::result::Result<State, D::Error> {
    State::deserialize(String::deserialize(input)?.into_deserializer())
}

/// Rex Lua serializes an empty table as {} even for list-valued fields.
fn lua_list<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    input: D,
) -> std::result::Result<Vec<T>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged, deny_unknown_fields)]
    enum List<T> {
        Items(Vec<Object<T>>),
        Empty {},
    }
    Ok(match List::deserialize(input)? {
        List::Items(items) => items.into_iter().map(|Object(value)| value).collect(),
        List::Empty {} => Vec::new(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // 2026-12-13: invalid test fixtures should fail the test.
mod tests;
