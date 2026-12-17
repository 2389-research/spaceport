// ABOUTME: Re-read only the session whose view changed, not the whole catalog.
// ABOUTME: Show the calls one settle spends and the removals it must not lose.
use super::*;
use std::os::unix::net::UnixStream;
use tungstenite::protocol::Role;

type Peer = WebSocket<UnixStream>;
type State = Vec<(&'static str, u64)>;

// Names the event the fixture sends between two reads, so a test can split the
// calls one settle served from the calls an earlier catalog pass served.
const EVENT: &str = "<event>";

fn roster() -> Result<Roster> {
    Roster::decode(
        br#"{"account":"account","api_revision":31,
        "endpoint":"unix:///run/user/1000/rex/server.sock","host_id":"host",
        "instance_id":"instance",
        "principal":{"gid":1000,"kind":"peer","transport":"unix","uid":1000},
        "rex_version":"1.0.1","sessions":[]}"#,
    )
}

fn paired() -> Result<(Control<UnixStream>, Peer)> {
    let (local, remote) = UnixStream::pair()?;
    for socket in [&local, &remote] {
        socket.set_read_timeout(Some(Duration::from_secs(4)))?;
        socket.set_write_timeout(Some(Duration::from_secs(4)))?;
    }
    Ok((
        Control {
            inbox: Default::default(),
            limit: MAX_ROSTER_BYTES,
            request: 0,
            socket: WebSocket::from_raw_socket(local, Role::Client, None),
        },
        WebSocket::from_raw_socket(remote, Role::Server, None),
    ))
}

fn block(session: &str) -> String {
    format!("block-{session}")
}

// The fixture labels a session by its revision, so a re-read of a settled view
// is visible in the published roster.
fn view(session: &str, revision: u64) -> Value {
    let block = block(session);
    json!({
        "session_id":session, "revision":revision, "active_window_id":"window",
        "label":format!("{session}@{revision}"),
        "windows":[{"window_id":"window","label":"window","focused_block_id":block,
            "layers":[{"layer_id":"layer","bounds":[0,0,1,1],
                "layout":{"rect":[0,0,1,1],"block_id":block},
                "blocks":[{"block_id":block,"creator_name":crate::TERMINAL}]}]}]
    })
}

/// The one change the fixture announces after the first settled catalog read.
enum Next {
    Destroyed(&'static str),
    View(&'static str, u64),
}

struct Server {
    calls: Vec<Call>,
    catalogs: usize,
    events: u64,
    next: Option<Next>,
    // Refuse the re-read the announced change asks for, as a session that left does.
    refuse: bool,
    refuse_view: bool,
    sessions: State,
}

type Call = (String, Option<String>);

impl Server {
    fn new(sessions: State, next: Option<Next>) -> Self {
        Self {
            calls: Vec::new(),
            catalogs: 0,
            events: 0,
            next,
            refuse: false,
            refuse_view: false,
            sessions,
        }
    }

    fn answer(
        &mut self,
        method: &str,
        payload: &Value,
    ) -> std::result::Result<Value, &'static str> {
        let target = payload["session_id"].as_str();
        match method {
            "session.attach_all" | "session.list" => {
                self.catalogs += 1;
                let sessions: Vec<Value> = self
                    .sessions
                    .iter()
                    .map(|(id, _)| json!({"session_id":id}))
                    .collect();
                Ok(json!({"sessions":sessions}))
            }
            "session.list_clients" => Ok(json!({"clients":[]})),
            "session.list_blocks" => {
                let Some(id) = target else {
                    return Err("not_found");
                };
                Ok(json!({"blocks":[{"block_id":block(id),
                    "creator_name":crate::TERMINAL, "host_id":null, "label":"",
                    "placement":"placed", "window_id":"window"}]}))
            }
            "session.view" => {
                // A session that leaves between the event and the re-read is gone
                // from the catalog, and Rex refuses the stale target.
                if self.refuse_view {
                    self.refuse_view = false;
                    return Err("session_not_found");
                }
                let Some(id) = target else {
                    return Err("not_found");
                };
                let revision = self
                    .sessions
                    .iter()
                    .find(|(held, _)| *held == id)
                    .map(|(_, revision)| *revision)
                    .ok_or("session_not_found")?;
                Ok(view(id, revision))
            }
            crate::api::STATUS => Ok(json!({"records":[]})),
            _ => Err("method_not_found"),
        }
    }

    // Apply the scripted change and announce it between two reads, in the order
    // Rex queues an event against the reads that follow it.
    fn inject(&mut self, peer: &mut Peer) -> Result<()> {
        let Some(next) = self.next.take() else {
            return Ok(());
        };
        self.calls.push((EVENT.to_owned(), None));
        self.events += 1;
        let payload = match next {
            Next::View(session, revision) => {
                self.refuse_view = self.refuse;
                if let Some((_, held)) = self.sessions.iter_mut().find(|(id, _)| *id == session) {
                    *held = revision;
                }
                json!({"type":"session_event","payload":{"session_id":session,
                    "event":{"type":"session_view_changed","payload":{"revision":revision}}}})
            }
            Next::Destroyed(session) => {
                self.sessions.retain(|(id, _)| *id != session);
                json!({"type":"session_destroyed","payload":{"session_id":session}})
            }
        };
        let event = json!({"type":"event","seq":self.events,"payload":payload});
        peer.send(Message::text(event.to_string()))
            .map_err(Error::from)?;
        Ok(())
    }
}

// Answer every request until the client closes. Each reply carries the number of
// events already sent, which is the boundary the observer replays status above.
fn serve(mut peer: Peer, mut server: Server) -> Result<Vec<Call>> {
    loop {
        let request: Value = match peer.read() {
            Ok(packet) => serde_json::from_slice(&packet.into_data())?,
            Err(_) => return Ok(server.calls),
        };
        let Some(id) = request["id"].as_str() else {
            return Ok(server.calls);
        };
        let method = request["method"].as_str().unwrap_or_default();
        let target = request["payload"]["session_id"].as_str();
        server
            .calls
            .push((method.to_owned(), target.map(str::to_owned)));
        let seq = server.events;
        let reply = match server.answer(method, &request["payload"]) {
            Ok(payload) => json!({"type":"response","id":id,"seq":seq,"payload":payload}),
            Err(code) => {
                json!({"type":"response","id":id,"seq":seq,"error":{"code":code,"status":404}})
            }
        };
        peer.send(Message::text(reply.to_string()))
            .map_err(Error::from)?;
        // The last read of a catalog pass is its second catalog request.
        if server.catalogs == 2 {
            server.inject(&mut peer)?;
        }
    }
}

// Record every settled roster and stop after the declared count.
fn follow(control: &mut Control<UnixStream>, settled: usize) -> Result<Vec<Value>> {
    let mut frames = Vec::new();
    control.follow(roster()?, &mut |observed| {
        if let Observed::Settled(roster) = observed {
            frames.push(serde_json::to_value(roster)?);
        }
        Ok(frames.len() < settled)
    })?;
    Ok(frames)
}

fn served(server: std::thread::JoinHandle<Result<Vec<Call>>>) -> Vec<Call> {
    match server.join() {
        Ok(Ok(calls)) => calls,
        Ok(Err(error)) => panic!("the fixture server failed: {error}"),
        Err(_) => panic!("the fixture server panicked"),
    }
}

// The roster a cold client reads from this state: the independent full snapshot
// every differential refresh has to agree with.
fn full_snapshot(sessions: State) -> Result<Value> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || serve(peer, Server::new(sessions, None)));
    let mut frames = follow(&mut control, 1)?;
    drop(control);
    served(server);
    frames.pop().ok_or(crate::Error::Identity)
}

fn labels(frame: &Value) -> Vec<(String, String)> {
    let field = |session: &Value, name: &str| session[name].as_str().unwrap_or_default().to_owned();
    frame["sessions"]
        .as_array()
        .map(|sessions| {
            sessions
                .iter()
                .map(|session| (field(session, "session_id"), field(session, "label")))
                .collect()
        })
        .unwrap_or_default()
}

// Split the recorded calls at the announced event.
fn after_event(calls: &[Call]) -> Vec<Call> {
    match calls.iter().position(|(method, _)| method == EVENT) {
        Some(at) => calls[at + 1..].to_vec(),
        None => panic!("the fixture never announced its event: {calls:?}"),
    }
}

fn names(method: &str, target: &str) -> Call {
    (method.to_owned(), Some(target.to_owned()))
}

#[::std::prelude::v1::test]
fn a_view_change_re_reads_only_that_session() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || {
        serve(
            peer,
            Server::new(vec![("a", 1), ("b", 1)], Some(Next::View("a", 2))),
        )
    });
    let frames = follow(&mut control, 2)?;
    drop(control);
    let calls = served(server);
    // One attach, five calls per session and a final catalog read.
    assert_eq!(calls.len() - after_event(&calls).len(), 13);
    assert_eq!(
        labels(&frames[1]),
        [
            ("a".to_owned(), "a@2".to_owned()),
            ("b".to_owned(), "b@1".to_owned())
        ]
    );
    // The change re-reads one session where it stands: no catalog read, nothing for "b".
    assert_eq!(
        after_event(&calls),
        [
            names("session.view", "a"),
            names("session.list_clients", "a"),
            names("session.list_blocks", "a"),
            names("session.view", "a"),
            names(crate::api::STATUS, "a"),
        ]
    );
    // The differential roster is the one an independent full pass publishes.
    assert_eq!(frames[1], full_snapshot(vec![("a", 2), ("b", 1)])?);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_destroyed_session_is_removed_by_the_catalog_pass() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || {
        serve(
            peer,
            Server::new(vec![("a", 1), ("b", 1)], Some(Next::Destroyed("b"))),
        )
    });
    let frames = follow(&mut control, 2)?;
    drop(control);
    let calls = served(server);
    // An explicit removal is never a re-read: the catalog pass reports it.
    let tail = after_event(&calls);
    assert_eq!(
        tail.iter()
            .filter(|(method, _)| method == "session.list")
            .count(),
        2
    );
    assert!(!tail.contains(&names("session.view", "b")));
    assert!(tail.contains(&names("session.view", "a")));
    assert_eq!(frames[1], full_snapshot(vec![("a", 1)])?);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_vanished_session_falls_back_to_the_catalog_pass() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || {
        let mut server = Server::new(vec![("a", 1), ("b", 1)], Some(Next::View("a", 2)));
        server.refuse = true;
        serve(peer, server)
    });
    let frames = follow(&mut control, 2)?;
    drop(control);
    let calls = served(server);
    // The refused re-read leaves the roster untouched, so the catalog pass after
    // it publishes the next settled frame.
    assert_eq!(
        labels(&frames[1]),
        [
            ("a".to_owned(), "a@2".to_owned()),
            ("b".to_owned(), "b@1".to_owned())
        ]
    );
    let tail = after_event(&calls);
    assert_eq!(tail[0], names("session.view", "a"));
    assert_eq!(tail[1].0, "session.list");
    assert_eq!(frames[1], full_snapshot(vec![("a", 2), ("b", 1)])?);
    Ok(())
}

#[test]
fn policy_closure_does_not_authorize_a_reconnect() -> Result<()> {
    use tungstenite::protocol::{CloseFrame, frame::coding::CloseCode};
    for (code, retry) in [(CloseCode::Policy, false), (CloseCode::Away, true)] {
        let (mut control, mut peer) = paired()?;
        peer.close(Some(CloseFrame {
            code,
            reason: "fixture".into(),
        }))
        .map_err(Error::from)?;
        let Err(error) = control.text_until(None) else {
            panic!("a close frame supplied application text");
        };
        assert_eq!(error.retryable_transport(), retry);
    }
    Ok(())
}

#[test]
fn transport_loss_during_upgrade_is_retryable() -> Result<()> {
    let (stream, peer) = UnixStream::pair()?;
    drop(peer);
    let Err(error) = Control::open_at(stream, "unix:///fixture") else {
        panic!("closed peer opened a control connection");
    };
    assert!(error.retryable_transport());
    Ok(())
}
