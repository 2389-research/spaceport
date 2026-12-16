//! A bounded, redacted trace of one scripted conversation.
//!
//! The journeys in `contract.rs` drive the real session and the real client
//! half over channels, so a fault can be read back afterwards as well as
//! asserted. Provider lines are actual bytes. Commands and deliveries cross
//! channels as typed messages; the trace re-encodes them for comparison.
//! Two bounds keep that affordable: the trace
//! keeps the last [`TRACE_EVENTS`] events, and at most [`TRACE_BYTES`] of each
//! frame, with the frame's true length beside it. Export filters known fixture
//! markers only. Never use traces for live sessions or personal data.
//!
//! Fixtures invent their pane ids, agent names, prompts and session ids. A
//! frame is recorded where the harness hands it over: a client's command
//! before it is written, a delivery a pump returned, a provider line before the
//! session reads it. The greeting a reconnect applies is the one frame the
//! harness keeps to itself, so a journey that traces a reconnect signals it
//! rather than reaching behind the client.

use serde::Serialize;
use spaceport_chat_protocol::encode_frame;

use super::*;

/// The most events a trace keeps. A longer conversation keeps its tail and
/// counts what fell off the front.
pub(super) const TRACE_EVENTS: usize = 24;

/// The most bytes of one frame a trace keeps. A longer frame keeps its exact
/// length and the head of its bytes; its export says it was truncated.
pub(super) const TRACE_BYTES: usize = 1024;

/// Hard limit after JSON escaping. Replace oversized payloads, never slice JSON.
pub(super) const EXPORT_LINE: usize = 4 * TRACE_BYTES + 128;

/// One direction of one wire, so a trace keeps each wire's exact framing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Wire {
    /// A client half's commands to the program: one length-prefixed frame.
    Command,
    /// The program's messages to the provider: one JSON-RPC line each.
    Request,
    /// The provider's scripted messages to the program: one line each.
    Answer,
    /// The program's frames to a client: one length-prefixed frame.
    Delivery,
}

impl Wire {
    /// The name an export uses for this wire.
    fn name(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Request => "request",
            Self::Answer => "answer",
            Self::Delivery => "delivery",
        }
    }

    /// What one frame of this wire carries besides its framing.
    fn payload(self, bytes: &[u8]) -> &[u8] {
        match self {
            Self::Command | Self::Delivery => bytes.get(4..).unwrap_or_default(),
            Self::Request | Self::Answer => bytes.strip_suffix(b"\n").unwrap_or(bytes),
        }
    }
}

/// A fault the fixtures inject, named so a trace says why the frames around it
/// look the way they do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Signal {
    /// The provider refused the sign-in.
    AuthRefused,
    /// A connection ended, with whatever it had not delivered.
    Disconnect,
    /// A command whose acknowledgement never arrived.
    LostAcknowledgement,
    /// A provider line that stopped partway through.
    PartialWrite,
    /// A command composed on a conversation that has since been replaced.
    StaleEpoch,
}

impl Signal {
    /// The name an export uses for this fault.
    fn name(self) -> &'static str {
        match self {
            Self::AuthRefused => "auth_refused",
            Self::Disconnect => "disconnect",
            Self::LostAcknowledgement => "lost_acknowledgement",
            Self::PartialWrite => "partial_write",
            Self::StaleEpoch => "stale_epoch",
        }
    }
}

/// One thing that happened, in the order it did.
#[derive(Debug)]
enum Event {
    Frame {
        wire: Wire,
        /// The frame's whole length on its wire, however little was kept.
        len: usize,
        kept: Vec<u8>,
    },
    Dispatch {
        id: CommandId,
        rejected: Option<Rejection>,
    },
    Signal(Signal),
}

/// One scripted conversation, in order and within bounds.
#[derive(Debug, Default)]
pub(super) struct Trace {
    dropped: usize,
    events: VecDeque<Event>,
    last_dispatch: Option<CommandId>,
}

impl Trace {
    /// Records one frame as its wire carried it, keeping at most
    /// [`TRACE_BYTES`] of it.
    pub(super) fn frame(&mut self, wire: Wire, bytes: &[u8]) {
        let kept = bytes[..bytes.len().min(TRACE_BYTES)].to_vec();
        self.push(Event::Frame {
            wire,
            len: bytes.len(),
            kept,
        });
    }

    /// Records one command the program handled, as its own ledger does.
    fn dispatch(&mut self, id: CommandId, rejected: Option<Rejection>) {
        self.push(Event::Dispatch { id, rejected });
    }

    /// Records a fault a fixture injected.
    pub(super) fn signal(&mut self, signal: Signal) {
        self.push(Event::Signal(signal));
    }

    fn push(&mut self, event: Event) {
        if self.events.len() == TRACE_EVENTS {
            self.events.pop_front();
            self.dropped += 1;
        }
        self.events.push_back(event);
    }

    /// The bytes kept of each frame `wire` carried, in order.
    pub(super) fn frames(&self, wire: Wire) -> Vec<Vec<u8>> {
        self.events
            .iter()
            .filter_map(|event| match event {
                Event::Frame {
                    wire: carried,
                    kept,
                    ..
                } if *carried == wire => Some(kept.clone()),
                _ => None,
            })
            .collect()
    }

    /// The exact length of each frame `wire` carried, in order: for a frame
    /// past [`TRACE_BYTES`], the only measure of it the trace keeps.
    pub(super) fn lengths(&self, wire: Wire) -> Vec<usize> {
        self.events
            .iter()
            .filter_map(|event| match event {
                Event::Frame {
                    wire: carried, len, ..
                } if *carried == wire => Some(*len),
                _ => None,
            })
            .collect()
    }

    /// The commands the program handled, in the order it did.
    pub(super) fn dispatches(&self) -> Vec<(CommandId, Option<Rejection>)> {
        self.events
            .iter()
            .filter_map(|event| match event {
                Event::Dispatch { id, rejected } => Some((*id, *rejected)),
                _ => None,
            })
            .collect()
    }

    /// The faults injected, in order.
    pub(super) fn signals(&self) -> Vec<Signal> {
        self.events
            .iter()
            .filter_map(|event| match event {
                Event::Signal(signal) => Some(*signal),
                _ => None,
            })
            .collect()
    }

    /// How many events fell off the front because the trace was full.
    pub(super) fn dropped(&self) -> usize {
        self.dropped
    }

    /// One bounded JSON object per event, preceded by a drop count if needed.
    pub(super) fn export(&self) -> String {
        let mut lines = Vec::with_capacity(self.events.len() + 1);
        if self.dropped > 0 {
            let dropped = json!({"dropped": self.dropped, "event": "dropped"});
            lines.push(serde_json::to_string(&dropped).expect("a trace line is JSON"));
        }
        lines.extend(self.events.iter().map(line_of));
        lines.join("\n")
    }
}

/// One event of an export.
fn line_of(event: &Event) -> String {
    let fields = match event {
        Event::Frame { wire, len, kept } => json!({
            "bytes": payload(*wire, *len, kept),
            "event": "frame",
            "len": len,
            "wire": wire.name(),
        }),
        Event::Dispatch { id, rejected } => json!({
            "event": "dispatch",
            "id": id.0.to_string(),
            "rejected": rejected.map(|rejected| rejected.to_string()),
        }),
        Event::Signal(signal) => json!({"event": "signal", "signal": signal.name()}),
    };
    let encoded = fields.to_string();
    if encoded.len() <= EXPORT_LINE {
        return encoded;
    }
    let mut summary = fields;
    summary["bytes"] = json!("[truncated]");
    summary.to_string()
}

/// One frame's payload as redacted JSON text, or a marker when the trace kept
/// only the head of a longer frame and so holds no whole message.
fn payload(wire: Wire, len: usize, kept: &[u8]) -> String {
    if len > kept.len() {
        return "[truncated]".to_owned();
    }
    let Ok(mut value) = serde_json::from_slice::<Value>(wire.payload(kept)) else {
        return "[unreadable]".to_owned();
    };
    redact(&mut value);
    value.to_string()
}

/// The fields whose value never leaves a fixture, whatever a journey put
/// there.
const SECRET_FIELDS: [&str; 7] = [
    "x-api-key",
    "apiKey",
    "api_key",
    "authorization",
    "password",
    "secret",
    "token",
];

const SECRET_MARKERS: [&str; 4] = ["/users/", "/home/", "bearer ", "sk-"];

/// Suppress known fixture fields and markers, including those in diagnostics.
fn redact(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(redact),
        Value::Object(fields) => {
            for (field, value) in fields {
                if SECRET_FIELDS
                    .iter()
                    .any(|name| field.eq_ignore_ascii_case(name))
                {
                    *value = json!("[redacted]");
                } else {
                    redact(value);
                }
            }
        }
        Value::String(text) => {
            let lower = text.to_ascii_lowercase();
            if SECRET_MARKERS.iter().any(|marker| lower.contains(marker)) {
                *text = "[redacted]".to_owned();
            }
        }
        _ => {}
    }
}

/// The exact bytes of one attached frame, as a socket carries it.
pub(super) fn framed(message: &impl Serialize) -> Vec<u8> {
    encode_frame(message).expect("a fixture frame fits one frame")
}

/// The exact bytes of one provider message, as its pipes carry it.
pub(super) fn line(message: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(message).expect("a fixture line is JSON");
    bytes.push(b'\n');
    bytes
}

/// Records the command frame a client's session wants written.
pub(super) fn record_client(trace: &mut Trace, message: &ClientMessage) {
    trace.frame(Wire::Command, &framed(message));
}

/// Records the frames one pump delivered to a client.
pub(super) fn record_delivered(trace: &mut Trace, delivered: &[ServerMessage]) {
    for message in delivered {
        trace.frame(Wire::Delivery, &framed(message));
    }
}

/// Records the messages the program wrote to its provider since the last call,
/// exactly as its writer queued them.
pub(super) fn record_provider(trace: &mut Trace, host: &Harness) {
    let Some(provider) = &host.agent else {
        return;
    };
    for bytes in provider.try_iter() {
        trace.frame(Wire::Request, &bytes);
    }
}

/// Follow the session ledger independently of the trace's shorter event window.
pub(super) fn record_dispatched(trace: &mut Trace, host: &Harness) {
    let ledger = &host.session.handled;
    // The ledger evicts oldest first. If it has already evicted our cursor,
    // all surviving entries are newer; skipping them would lose dispatches.
    let start = trace
        .last_dispatch
        .and_then(|last| ledger.iter().rposition(|(id, _)| *id == last))
        .map_or(0, |index| index + 1);
    for (id, rejected) in ledger.iter().skip(start) {
        trace.dispatch(*id, *rejected);
        trace.last_dispatch = Some(*id);
    }
}

/// Feeds the program one scripted provider message, recording the bytes the
/// fixture supplied before the session reads them.
pub(super) fn script(trace: &mut Trace, host: &mut Harness, message: &Value) {
    let bytes = line(message);
    trace.frame(Wire::Answer, &bytes);
    let inbound = rpc::classify(&bytes).expect("a scripted line is a JSON-RPC message");
    host.input(Input::Agent(inbound));
}

/// The id of the last recorded request for `method`, read from the trace's own
/// bytes rather than a second copy of a handshake fixture.
pub(super) fn request_id(trace: &Trace, method: &str) -> i64 {
    trace
        .frames(Wire::Request)
        .into_iter()
        .rev()
        .filter_map(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .find(|message| message["method"] == method)
        .and_then(|message| message["id"].as_i64())
        .unwrap_or_else(|| panic!("no recorded {method} request"))
}
