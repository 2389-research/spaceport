// ABOUTME: Re-read only the session whose view changed, not the whole catalog.
// ABOUTME: Show the calls one settle spends and the removals it must not lose.
use super::support::{Peer, paired};
use super::*;
use std::os::unix::net::UnixStream;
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

fn block(session: &str) -> String {
    format!("block-{session}")
}

fn second_block(session: &str) -> String {
    format!("block-{session}-second")
}

// The fixture labels a session by its revision, so a re-read of a settled view
// is visible in the published roster. A session with a second tab carries one
// more window, layer and terminal block.
fn view(session: &str, revision: u64, tabs: usize) -> Value {
    let block = block(session);
    let mut windows = vec![json!({
        "window_id":"window","label":"window","focused_block_id":block,
        "layers":[{"layer_id":"layer","bounds":[0,0,1,1],
            "layout":{"rect":[0,0,1,1],"block_id":block},
            "blocks":[{"block_id":block,"creator_name":crate::TERMINAL}]}]
    })];
    if tabs > 1 {
        let second = second_block(session);
        windows.push(json!({
            "window_id":"window-second","label":"second","focused_block_id":second,
            "layers":[{"layer_id":"layer-second","bounds":[0,0,1,1],
                "layout":{"rect":[0,0,1,1],"block_id":second},
                "blocks":[{"block_id":second,"creator_name":crate::TERMINAL}]}]
        }));
    }
    json!({
        "session_id":session, "revision":revision, "active_window_id":"window",
        "label":format!("{session}@{revision}"),
        "windows":windows
    })
}

/// The one change the fixture announces after the first settled catalog read.
enum Next {
    Destroyed(&'static str),
    View(&'static str, u64),
    /// A session created outside this client.
    Created(&'static str),
    /// Two sessions swapped by a move outside this client.
    Reordered(&'static str, &'static str),
    /// A second tab (window) added to a session; its revision moves with it.
    Tab(&'static str),
    /// The server dropped events, so the stream cannot be trusted any more.
    Dropped,
    /// One session's view moves, then it leaves and returns under its old ID at
    /// a revision below the one the rescan published.
    Rewind(&'static str),
}

struct Server {
    calls: Vec<Call>,
    catalogs: usize,
    events: u64,
    next: Option<Next>,
    // Refuse the re-read the announced change asks for, as a session that left does.
    refuse: bool,
    refuse_view: bool,
    // The session to restore under a lower revision once its rescan is read.
    rewind: Option<&'static str>,
    sessions: State,
    // Sessions holding a second tab: one window, layer and terminal more.
    tabs: Vec<&'static str>,
}

type Call = (String, Option<String>);

impl Server {
    fn new(sessions: State, next: Option<Next>) -> Self {
        Self::with(sessions, next, &[])
    }

    fn with(sessions: State, next: Option<Next>, tabs: &'static [&'static str]) -> Self {
        Self {
            calls: Vec::new(),
            catalogs: 0,
            events: 0,
            next,
            refuse: false,
            refuse_view: false,
            rewind: None,
            sessions,
            tabs: tabs.to_vec(),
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
                let mut blocks = vec![json!({"block_id":block(id),
                    "creator_name":crate::TERMINAL, "host_id":null, "label":"",
                    "placement":"placed", "window_id":"window"})];
                if self.tabs.contains(&id) {
                    blocks.push(json!({"block_id":second_block(id),
                        "creator_name":crate::TERMINAL, "host_id":null, "label":"",
                        "placement":"placed", "window_id":"window-second"}));
                }
                Ok(json!({"blocks":blocks}))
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
                let tabs = if self.tabs.contains(&id) { 2 } else { 1 };
                Ok(view(id, revision, tabs))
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
            Next::Created(session) => {
                self.sessions.push((session, 1));
                json!({"type":"session_created","payload":{"session":{"session_id":session}}})
            }
            Next::Reordered(first, second) => {
                let at =
                    |sessions: &State, id: &str| sessions.iter().position(|(held, _)| *held == id);
                if let (Some(first), Some(second)) =
                    (at(&self.sessions, first), at(&self.sessions, second))
                {
                    self.sessions.swap(first, second);
                }
                json!({"type":"session_moved","payload":{"session_id":first}})
            }
            Next::Tab(session) => {
                self.tabs.push(session);
                let revision = self
                    .sessions
                    .iter_mut()
                    .find(|(id, _)| *id == session)
                    .map(|(_, held)| {
                        *held += 1;
                        *held
                    })
                    .unwrap_or(1);
                json!({"type":"session_event","payload":{"session_id":session,
                    "event":{"type":"session_view_changed","payload":{"revision":revision}}}})
            }
            Next::Dropped => json!({"type":"event_dropped","payload":{}}),
            Next::Rewind(session) => {
                let revision = self
                    .sessions
                    .iter_mut()
                    .find(|(id, _)| *id == session)
                    .map(|(_, held)| {
                        *held += 1;
                        *held
                    })
                    .unwrap_or(1);
                self.rewind = Some(session);
                json!({"type":"session_event","payload":{"session_id":session,
                    "event":{"type":"session_view_changed","payload":{"revision":revision}}}})
            }
        };
        let event = json!({"type":"event","seq":self.events,"payload":payload});
        peer.send(Message::text(event.to_string()))
            .map_err(Error::from)?;
        Ok(())
    }

    // Once the rescan has read the bumped revision, the session leaves and
    // returns under its old ID at revision 1. The connection already published
    // the higher revision, so the observer must refuse the rewind.
    fn rewind(&mut self, method: &str, target: Option<&str>, peer: &mut Peer) -> Result<()> {
        let Some(session) = self.rewind else {
            return Ok(());
        };
        if method != crate::api::STATUS || target != Some(session) {
            return Ok(());
        }
        self.rewind = None;
        self.sessions.retain(|(id, _)| *id != session);
        self.sessions.push((session, 1));
        for payload in [
            json!({"type":"session_destroyed","payload":{"session_id":session}}),
            json!({"type":"session_created","payload":{"session":{"session_id":session}}}),
        ] {
            self.events += 1;
            let event = json!({"type":"event","seq":self.events,"payload":payload});
            peer.send(Message::text(event.to_string()))
                .map_err(Error::from)?;
        }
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
        server.rewind(method, target, &mut peer)?;
    }
}

// A server whose view change arrives while the first pass's final catalog read
// is in flight: the session read already returned revision 1, and the notice is
// queued at the boundary of that catalog reply.
fn serve_racing(mut peer: Peer) -> Result<Vec<Call>> {
    let mut calls = Vec::new();
    let mut catalogs = 0;
    let mut events = 0;
    let mut revision = 1;
    loop {
        let request: Value = match peer.read() {
            Ok(packet) => serde_json::from_slice(&packet.into_data())?,
            Err(_) => return Ok(calls),
        };
        let Some(id) = request["id"].as_str() else {
            return Ok(calls);
        };
        let method = request["method"].as_str().unwrap_or_default();
        let target = request["payload"]["session_id"].as_str();
        calls.push((method.to_owned(), target.map(str::to_owned)));
        if matches!(method, "session.attach_all" | "session.list") {
            catalogs += 1;
        }
        // The session's read is done and only the catalog's closing read is
        // unsettled: another client moves its view before that reply is sent.
        if method == "session.list" && catalogs == 2 && events == 0 {
            revision = 2;
            events += 1;
            let event = json!({"type":"event","seq":events,
                "payload":{"type":"session_event","payload":{"session_id":"a",
                    "event":{"type":"session_view_changed","payload":{"revision":revision}}}}});
            peer.send(Message::text(event.to_string()))
                .map_err(Error::from)?;
        }
        let seq = events;
        let payload = match method {
            "session.attach_all" | "session.list" => json!({"sessions":[{"session_id":"a"}]}),
            "session.list_clients" => json!({"clients":[]}),
            "session.list_blocks" => json!({"blocks":[{"block_id":block("a"),
                "creator_name":crate::TERMINAL, "host_id":null, "label":"",
                "placement":"placed", "window_id":"window"}]}),
            "session.view" => view("a", revision, 1),
            crate::api::STATUS => json!({"records":[]}),
            _ => return Err(Error::Invalid.into()),
        };
        let reply = json!({"type":"response","id":id,"seq":seq,"payload":payload});
        peer.send(Message::text(reply.to_string()))
            .map_err(Error::from)?;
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
// every differential refresh has to agree with. `first_frame` also hands back
// the calls that connection spent, so a reconnect can prove it read them all.
fn first_frame(sessions: State, tabs: &'static [&'static str]) -> Result<(Value, Vec<Call>)> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || serve(peer, Server::with(sessions, None, tabs)));
    let mut frames = follow(&mut control, 1)?;
    drop(control);
    let calls = served(server);
    Ok((frames.pop().ok_or(crate::Error::Identity)?, calls))
}

fn full_snapshot(sessions: State) -> Result<Value> {
    Ok(first_frame(sessions, &[])?.0)
}

fn full_snapshot_with(sessions: State, tabs: &'static [&'static str]) -> Result<Value> {
    Ok(first_frame(sessions, tabs)?.0)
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

#[::std::prelude::v1::test]
fn a_view_change_racing_the_catalog_tail_lands_in_the_same_pass() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || serve_racing(peer));
    let frames = follow(&mut control, 1)?;
    drop(control);
    let calls = served(server);
    // The notice arrived after the session's read and before the closing catalog
    // reply: the pass re-reads that session and publishes the new revision.
    assert_eq!(labels(&frames[0]), [("a".to_owned(), "a@2".to_owned())]);
    assert_eq!(frames[0], full_snapshot(vec![("a", 2)])?);
    // One attach, the session read, the closing catalog read and one rescan.
    assert_eq!(calls.len(), 1 + 5 + 1 + 5);
    assert_eq!(calls[6].0, "session.list");
    assert_eq!(
        calls[7..].to_vec(),
        [
            names("session.view", "a"),
            names("session.list_clients", "a"),
            names("session.list_blocks", "a"),
            names("session.view", "a"),
            names(crate::api::STATUS, "a"),
        ]
    );
    Ok(())
}

#[::std::prelude::v1::test]
fn an_external_creation_reconciles_through_the_catalog_pass() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || {
        serve(
            peer,
            Server::new(vec![("a", 1), ("b", 1)], Some(Next::Created("c"))),
        )
    });
    let frames = follow(&mut control, 2)?;
    drop(control);
    let calls = served(server);
    // A created session is read by a whole catalog pass, never a partial one.
    let tail = after_event(&calls);
    assert_eq!(
        tail.iter()
            .filter(|(method, _)| method == "session.list")
            .count(),
        2
    );
    assert!(tail.contains(&names("session.view", "c")));
    assert_eq!(
        frames[1],
        full_snapshot(vec![("a", 1), ("b", 1), ("c", 1)])?
    );
    Ok(())
}

#[::std::prelude::v1::test]
fn a_reordered_roster_reconciles_through_the_catalog_pass() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || {
        serve(
            peer,
            Server::new(vec![("a", 1), ("b", 1)], Some(Next::Reordered("a", "b"))),
        )
    });
    let frames = follow(&mut control, 2)?;
    drop(control);
    let calls = served(server);
    let tail = after_event(&calls);
    assert!(tail.iter().any(|(method, _)| method == "session.list"));
    assert_eq!(
        labels(&frames[1]),
        [
            ("b".to_owned(), "b@1".to_owned()),
            ("a".to_owned(), "a@1".to_owned())
        ]
    );
    assert_eq!(frames[1], full_snapshot(vec![("b", 1), ("a", 1)])?);
    Ok(())
}

#[::std::prelude::v1::test]
fn an_external_tab_re_reads_only_its_session() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || {
        serve(
            peer,
            Server::new(vec![("a", 1), ("b", 1)], Some(Next::Tab("a"))),
        )
    });
    let frames = follow(&mut control, 2)?;
    drop(control);
    let calls = served(server);
    // A second tab moves one session's view: re-read it where it stands, one
    // status per terminal, and nothing for the untouched session.
    assert_eq!(
        after_event(&calls),
        [
            names("session.view", "a"),
            names("session.list_clients", "a"),
            names("session.list_blocks", "a"),
            names("session.view", "a"),
            names(crate::api::STATUS, "a"),
            names(crate::api::STATUS, "a"),
        ]
    );
    assert_eq!(
        frames[1],
        full_snapshot_with(vec![("a", 2), ("b", 1)], &["a"])?
    );
    Ok(())
}

#[::std::prelude::v1::test]
fn a_dropped_event_ends_the_epoch_and_a_new_connection_converges() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server =
        std::thread::spawn(move || serve(peer, Server::new(vec![("a", 1)], Some(Next::Dropped))));
    let mut frames = 0;
    let outcome = control.follow(roster()?, &mut |observed| {
        if let Observed::Settled(_) = observed {
            frames += 1;
        }
        Ok(true)
    });
    drop(control);
    let calls = served(server);
    assert!(matches!(
        outcome,
        Err(crate::Error::Control(Error::Sequence))
    ));
    assert_eq!(frames, 1, "no frame follows a dropped event");
    assert!(after_event(&calls).is_empty(), "a drop reads nothing more");
    // A fresh connection starts a new generation and converges on the state the
    // independent catalog pass publishes, with every session read again.
    let (frame, calls) = first_frame(vec![("a", 1)], &[])?;
    assert_eq!(frame, full_snapshot(vec![("a", 1)])?);
    assert_eq!(
        calls.len(),
        2 + 5,
        "one attach, five reads and one catalog read"
    );
    Ok(())
}

#[::std::prelude::v1::test]
fn a_reconnect_reads_every_session_and_converges() -> Result<()> {
    let (first, _) = first_frame(vec![("a", 1)], &[])?;
    assert_eq!(first, full_snapshot(vec![("a", 1)])?);
    // The same device reconnects as a new generation after another client
    // created a session: nothing is carried over from the epoch that ended.
    let (next, calls) = first_frame(vec![("a", 1), ("b", 2)], &[])?;
    assert_eq!(next, full_snapshot(vec![("a", 1), ("b", 2)])?);
    assert_eq!(calls.len(), 2 + 5 * 2);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_restored_session_cannot_rewind_past_a_rescanned_revision() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || {
        serve(peer, Server::new(vec![("a", 1)], Some(Next::Rewind("a"))))
    });
    let mut frames = 0;
    let outcome = control.follow(roster()?, &mut |observed| {
        if let Observed::Settled(_) = observed {
            frames += 1;
        }
        Ok(true)
    });
    drop(control);
    let calls = served(server);
    // The rescan published revision 2, so the session that came back under its
    // old ID at revision 1 cannot replace it: the epoch ends on the rewind.
    assert!(matches!(outcome, Err(crate::Error::StaleView)));
    assert_eq!(frames, 2, "the initial roster and the rescanned one stood");
    assert_eq!(after_event(&calls)[0], names("session.view", "a"));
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
