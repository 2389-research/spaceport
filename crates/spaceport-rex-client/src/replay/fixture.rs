// ABOUTME: Describe one recorded Rex control exchange, versioned by protocol and transport.
// ABOUTME: Name checkpoints so a replay can inject a fault at a frame boundary.
use super::error::{Error, Result};
use crate::Roster;
use crate::control::Pin;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The fixture walk this crate reads. Bumping it changes how an older capture replays.
pub const FORMAT: u8 = 1;
/// Limit one capture read. A capture is a single exchange, not a transcript.
const MAX_FIXTURE_BYTES: usize = 1024 * 1024;
/// The handshake refuses a welcome below this, so a capture must not accept one either.
const MIN_MESSAGE_BYTES: u64 = 65536;

/// One recorded exchange between a Rex client and a disposable server.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub api_revision: u32,
    /// The server's own roster, recorded beside the exchange it was taken from.
    pub expected: Snapshot,
    pub format: u8,
    /// The exchange in wire order, client first.
    pub frames: Vec<Frame>,
    pub name: String,
    pub protocol: String,
    /// The identity the client verified before this exchange.
    pub target: Pin,
    pub transport: Transport,
}

/// One WebSocket text message as it crossed the wire.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    /// Milliseconds after the previous frame (or after the capture begins, for
    /// the first) that this frame crossed the wire. A replay reads its clock
    /// from these, so a capture that omits one cannot carry its own time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_ms: Option<u64>,
    /// The checkpoint name a replay may inject a fault at, just before this frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    pub direction: Direction,
    pub text: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    /// Server to client.
    In,
    /// Client to server.
    Out,
}

/// How the captured stream was carried. The target endpoint must agree with it.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Transport {
    Ssh,
    Tailscale,
    Unix,
}

impl std::fmt::Display for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Ssh => "ssh",
            Self::Tailscale => "tailscale",
            Self::Unix => "unix",
        })
    }
}

/// What an independent read of the server showed, so convergence is not circular.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub sessions: Vec<SessionSnapshot>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SessionSnapshot {
    pub blocks: Vec<String>,
    pub revision: u64,
    pub session_id: String,
}

impl Snapshot {
    /// The identities and revisions one projection carries.
    pub(crate) fn of(roster: &Roster) -> Self {
        Self {
            sessions: roster
                .sessions
                .iter()
                .map(|session| SessionSnapshot {
                    blocks: session
                        .blocks
                        .iter()
                        .map(|block| block.block_id.clone())
                        .collect(),
                    revision: session.revision,
                    session_id: session.session_id.clone(),
                })
                .collect(),
        }
    }
}

impl Fixture {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_FIXTURE_BYTES {
            return Err(Error::TooLarge);
        }
        let fixture: Self = serde_json::from_slice(bytes)?;
        fixture.validate()?;
        Ok(fixture)
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec_pretty(self)?)
    }

    /// The frame a plan names, or none when the capture has no such checkpoint.
    pub fn checkpoint(&self, name: &str) -> Option<usize> {
        self.frames
            .iter()
            .position(|frame| frame.at.as_deref() == Some(name))
    }

    /// Every named checkpoint in wire order.
    pub fn checkpoints(&self) -> Vec<&str> {
        self.frames
            .iter()
            .filter_map(|frame| frame.at.as_deref())
            .collect()
    }

    /// The request methods the capture holds, in the order the client sent them.
    pub fn methods(&self) -> Vec<String> {
        self.frames
            .iter()
            .filter(|frame| frame.direction == Direction::Out)
            .filter_map(|frame| message(&frame.text))
            // The opening hello carries no method.
            .map(|fields| field(&fields, "method").unwrap_or("hello").to_owned())
            .collect()
    }

    fn validate(&self) -> Result<()> {
        if self.format != FORMAT {
            return Err(Error::Format(self.format));
        }
        if self.protocol != crate::control::PROTOCOL {
            return Err(Error::Protocol(self.protocol.clone()));
        }
        if self.name.trim().is_empty() || self.name.contains(char::is_control) {
            return Err(Error::Named(self.name.clone()));
        }
        self.validate_target()?;
        self.validate_frames()?;
        self.validate_welcome()
    }

    // The transport is part of a capture's identity: an SSH capture names a forwarded
    // unix socket, and a Tailscale capture names the HTTPS origin it was reached at.
    fn validate_target(&self) -> Result<()> {
        let endpoint = self.target.endpoint.as_str();
        let forwarded = endpoint.starts_with("unix:///");
        let https = endpoint.starts_with("https://");
        let carried = match self.transport {
            Transport::Unix | Transport::Ssh => forwarded,
            Transport::Tailscale => https,
        };
        if !carried {
            return Err(Error::Transport(self.transport));
        }
        if self.target.api_revision != self.api_revision {
            return Err(Error::Target);
        }
        Pin::decode(&serde_json::to_vec(&self.target)?).map_err(|_| Error::Target)?;
        Ok(())
    }

    fn validate_frames(&self) -> Result<()> {
        let mut named: Vec<&str> = Vec::new();
        for (index, frame) in self.frames.iter().enumerate() {
            let opens = frame.direction == Direction::Out;
            let kind =
                message(&frame.text).and_then(|fields| field(&fields, "type").map(str::to_owned));
            let known = matches!(
                (opens, kind.as_deref()),
                (true, Some("hello" | "request")) | (false, Some("welcome" | "response" | "event"))
            );
            // The client opens the exchange: a capture that starts with the server
            // recorded the wrong side of the duplex.
            let first = index == 0;
            if !known || (first && (!opens || kind.as_deref() != Some("hello"))) {
                return Err(Error::Frame {
                    expected: expectation(frame.direction, first),
                    index,
                });
            }
            if frame.after_ms.is_none() {
                return Err(Error::Untimed(index));
            }
            if let Some(name) = frame.at.as_deref() {
                if name.trim().is_empty() || named.contains(&name) {
                    return Err(Error::Named(name.to_owned()));
                }
                named.push(name);
            }
        }
        Ok(())
    }

    // The welcome is the server's half of the version: a capture recorded against
    // another protocol or API revision cannot replay against this client.
    fn validate_welcome(&self) -> Result<()> {
        let Some((index, fields)) =
            self.frames.iter().enumerate().find_map(|(index, frame)| {
                match (frame.direction, message(&frame.text)) {
                    (Direction::In, Some(fields)) => Some((index, fields)),
                    _ => None,
                }
            })
        else {
            return Err(Error::Frame {
                expected: "welcome",
                index: 0,
            });
        };
        let limits = fields.get("limits").and_then(Value::as_object);
        let recorded = field(&fields, "protocol") == Some(self.protocol.as_str())
            && fields.get("api_revision").and_then(Value::as_u64)
                == Some(u64::from(self.api_revision))
            && limits
                .and_then(|limits| limits.get("max_message_bytes"))
                .and_then(Value::as_u64)
                .is_some_and(|bytes| bytes >= MIN_MESSAGE_BYTES);
        if recorded {
            Ok(())
        } else {
            Err(Error::Frame {
                expected: "welcome",
                index,
            })
        }
    }
}

fn expectation(direction: Direction, first: bool) -> &'static str {
    match (direction, first) {
        (_, true) => "hello",
        (Direction::Out, false) => "request",
        (Direction::In, false) => "response",
    }
}

fn field<'a>(fields: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    fields.get(key).and_then(Value::as_str)
}

// Every captured frame is a JSON object; anything else is not a Rex message.
fn message(text: &str) -> Option<Map<String, Value>> {
    match serde_json::from_str(text).ok()? {
        Value::Object(fields) => Some(fields),
        _ => None,
    }
}
