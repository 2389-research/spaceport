// ABOUTME: A scripted Core on a private socket, for tests that need a real backend.
// ABOUTME: Answers only the handshake, naming the Core ID the test chose.

use serde_json::Value;
use spaceport_core_client::{
    Core, CoreBackend, Endpoint, Method,
    frame::{self, Kind},
};
use std::{
    io::{Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    time::{Duration, Instant},
};

/// Scrollback lines the backend keeps, which each attach asks it to paint.
pub(crate) const SCROLLBACK: usize = 100;

/// How long a peer waits before answering that the window sent nothing.
const QUIET: Duration = Duration::from_millis(200);

/// A backend whose handshake named `core_id`, and the scripted Core's end.
pub(crate) fn connect(core_id: &str) -> (CoreBackend, UnixStream) {
    let parent = std::env::var_os("HERDR_TEST_TMPDIR").unwrap_or_else(|| "/tmp".into());
    let dir = tempfile::Builder::new()
        .prefix("hcid")
        .tempdir_in(parent)
        .unwrap();
    let socket = dir.path().join("c.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let methods: Vec<&str> = Method::ALL.iter().map(|method| method.as_str()).collect();
    let reply = serde_json::json!({"jsonrpc": "2.0", "id": 0, "result": {
        "generation": 1, "version": "0.1.13", "framed": true, "features": [],
        "core": {"id": core_id, "name": "box"}, "methods": methods}});
    let peer = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut byte = [0];
        while byte[0] != b'\n' {
            stream.read_exact(&mut byte).unwrap();
        }
        let mut answer = serde_json::to_vec(&reply).unwrap();
        answer.push(b'\n');
        stream.write_all(&answer).unwrap();
        stream
    });
    let core = Core::connect(&Endpoint {
        socket,
        session: "identity".into(),
        // The fixture names its own socket, which starts nothing.
        explicit: true,
    })
    .unwrap();
    (CoreBackend::new(core, SCROLLBACK), peer.join().unwrap())
}

/// Drops the scripted Core's end and waits until `backend` reads as lost.
pub(crate) fn lose(backend: &CoreBackend, peer: UnixStream) {
    drop(peer);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !backend.core().is_lost() {
        assert!(Instant::now() < deadline, "the connection never dropped");
        std::thread::yield_now();
    }
}

/// The next JSON-RPC message the window sent the scripted Core.
pub(crate) fn request(peer: &mut UnixStream) -> Value {
    loop {
        let mut header = [0; frame::HEADER];
        peer.read_exact(&mut header).unwrap();
        let len = u32::from_le_bytes(header[5..9].try_into().unwrap()) as usize;
        assert!(len <= frame::MAX_PAYLOAD);
        let mut payload = vec![0; len];
        peer.read_exact(&mut payload).unwrap();
        if header[..5] == [0; 5] {
            return serde_json::from_slice(&payload).unwrap();
        }
    }
}

/// Answers `request` with `result`.
pub(crate) fn answer(peer: &mut UnixStream, request: &Value, result: Value) {
    let reply = serde_json::json!({"jsonrpc":"2.0", "id":request["id"], "result":result});
    peer.write_all(&frame::encode(0, Kind::Data, &serde_json::to_vec(&reply).unwrap()).unwrap())
        .unwrap();
}

/// Refuses `request`, so a call the test cannot answer ends instead of waiting.
pub(crate) fn refuse(peer: &mut UnixStream, request: &Value) {
    let reply = serde_json::json!({
        "jsonrpc":"2.0", "id":request["id"],
        "error":{"code":-1,"message":"fixture refusal"},
    });
    peer.write_all(&frame::encode(0, Kind::Data, &serde_json::to_vec(&reply).unwrap()).unwrap())
        .unwrap();
}

/// The Spaceport document a scripted Core holds: what its `doc.get` answers,
/// and the version its `doc.set` writes over.
pub(crate) struct Document {
    pub(crate) value: Value,
    pub(crate) version: u64,
    /// The versions the window wrote, and the values it sent, in order.
    pub(crate) writes: Vec<(u64, Value)>,
}

impl Document {
    /// A document holding `value` at `version`, which a write naming any other
    /// version is refused as a conflict against.
    pub(crate) fn new(value: Value, version: u64) -> Self {
        Self {
            value,
            version,
            writes: Vec::new(),
        }
    }
}

/// Answers the next document request the window sent, and says which method it
/// named: `doc.get` with the document, `doc.set` with the next version, and a
/// write naming another version refused as a version conflict, as one a
/// concurrent writer beat is. Anything else is refused, so a call this test
/// cannot answer ends instead of waiting.
pub(crate) fn answer_document(peer: &mut UnixStream, document: &mut Document) -> String {
    let request = request(peer);
    let called = request["method"].as_str().unwrap_or_default().to_owned();
    match called.as_str() {
        "doc.get" => answer(
            peer,
            &request,
            serde_json::json!({"value": document.value, "version": document.version}),
        ),
        "doc.set" => {
            let params = &request["params"];
            let version = params["version"].as_u64().unwrap_or_default();
            if version != document.version {
                refuse_conflict(peer, &request);
            } else {
                document.version += 1;
                document.value = params["value"].clone();
                document.writes.push((version, document.value.clone()));
                answer(
                    peer,
                    &request,
                    serde_json::json!({"version": document.version}),
                );
            }
        }
        _ => refuse(peer, &request),
    }
    called
}

/// The next JSON-RPC message the window sent, or `None` when it sent none
/// before the peer's read timeout: how a test proves a path sends nothing.
pub(crate) fn maybe_request(peer: &mut UnixStream) -> Option<Value> {
    peer.set_read_timeout(Some(QUIET)).unwrap();
    loop {
        let mut header = [0; frame::HEADER];
        peer.read_exact(&mut header).ok()?;
        let len = u32::from_le_bytes(header[5..9].try_into().unwrap()) as usize;
        assert!(len <= frame::MAX_PAYLOAD);
        let mut payload = vec![0; len];
        peer.read_exact(&mut payload).unwrap();
        if header[..5] == [0; 5] {
            return serde_json::from_slice(&payload).ok();
        }
    }
}

/// Refuses a write as a stale version: the document moved since it was read.
fn refuse_conflict(peer: &mut UnixStream, request: &Value) {
    let reply = serde_json::json!({
        "jsonrpc":"2.0", "id":request["id"],
        "error":{"code":-1,"message":"stale version","data":{"kind":"conflict"}},
    });
    peer.write_all(&frame::encode(0, Kind::Data, &serde_json::to_vec(&reply).unwrap()).unwrap())
        .unwrap();
}
