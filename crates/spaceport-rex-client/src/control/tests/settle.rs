// ABOUTME: Keep an observation epoch alive while a moving layout exhausts roster scans.
// ABOUTME: End it only for transport loss, sequence gaps and refusals.
use super::*;
use std::os::unix::net::UnixStream;
use tungstenite::protocol::Role;

type Peer = WebSocket<UnixStream>;

// The first three scans of one epoch read a view that changes under them. Every
// later scan reads the same revision, which is the layout that stopped moving.
const MOVING: [u64; 6] = [1, 2, 1, 2, 1, 2];
const SETTLED: u64 = 9;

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

fn view(revision: u64) -> Value {
    json!({
        "session_id":"s", "revision":revision, "active_window_id":"window",
        "windows":[{"window_id":"window","label":"window","focused_block_id":"block",
            "layers":[{"layer_id":"layer","bounds":[0,0,1,1],
                "layout":{"rect":[0,0,1,1],"block_id":"block"},
                "blocks":[{"block_id":"block","creator_name":"com.superlogical.editor"}]}]}]
    })
}

// Answer every request of one scan. The scripted revisions end in `SETTLED`, so a
// layout that stops changing converges without another epoch. Return the views served.
fn serve(mut peer: Peer, script: &'static [u64]) -> Result<usize> {
    let mut views = 0;
    loop {
        let request: Value = match peer.read() {
            Ok(packet) => serde_json::from_slice(&packet.into_data())?,
            Err(_) => return Ok(views),
        };
        let Some(id) = request["id"].as_str() else {
            return Ok(views);
        };
        let payload = match request["method"].as_str() {
            Some("session.view") => {
                let revision = script.get(views).copied().unwrap_or(SETTLED);
                views += 1;
                view(revision)
            }
            Some("session.list" | "session.attach_all") => {
                json!({"sessions":[{"session_id":"s"}]})
            }
            Some("session.list_clients") => json!({"clients":[]}),
            Some("session.list_blocks") => json!({"blocks":[{
                "block_id":"block", "creator_name":"com.superlogical.editor",
                "host_id":null, "label":"", "placement":"placed", "window_id":"window"
            }]}),
            _ => return Err(Error::Invalid.into()),
        };
        let reply = json!({"type":"response","id":id,"seq":0,"payload":payload});
        peer.send(Message::text(reply.to_string()))
            .map_err(Error::from)?;
    }
}

// Publish until the first settled roster, recording each frame. The refresh mark
// names the scans that carried no roster at all.
fn follow(control: &mut Control<UnixStream>) -> Result<(Result<()>, Vec<Option<usize>>)> {
    let mut frames = Vec::new();
    let outcome = control.follow(roster()?, &mut |observed| match observed {
        Observed::Refreshing => {
            frames.push(None);
            Ok(true)
        }
        Observed::Settled(roster) => {
            frames.push(Some(roster.sessions.len()));
            Ok(false)
        }
    });
    Ok((outcome, frames))
}

fn served(server: std::thread::JoinHandle<Result<usize>>) -> usize {
    match server.join() {
        Ok(Ok(served)) => served,
        Ok(Err(error)) => panic!("the fixture server failed: {error}"),
        Err(_) => panic!("the fixture server panicked"),
    }
}

#[::std::prelude::v1::test]
fn a_moving_layout_marks_the_roster_refreshing_and_converges() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || serve(peer, &MOVING));
    let (outcome, frames) = follow(&mut control)?;
    drop(control);
    let views = served(server);
    outcome?;
    assert_eq!(frames, [None, Some(1)]);
    // Three scans of the first epoch, then the two reads of the settled one.
    assert_eq!(views, MOVING.len() + 2);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_layout_that_settles_inside_the_scan_attempts_publishes_no_refresh() -> Result<()> {
    let (mut control, peer) = paired()?;
    let server = std::thread::spawn(move || serve(peer, &[1, 2]));
    let (outcome, frames) = follow(&mut control)?;
    drop(control);
    served(server);
    outcome?;
    assert_eq!(frames, [Some(1)]);
    Ok(())
}

#[::std::prelude::v1::test]
fn transport_loss_ends_the_epoch() -> Result<()> {
    let (mut control, peer) = paired()?;
    drop(peer);
    let outcome = control.follow(roster()?, &mut |_| Ok(true));
    assert!(matches!(
        outcome,
        Err(crate::Error::Disconnected
            | crate::Error::Control(Error::Socket(_))
            | crate::Error::Stream(_))
    ));
    Ok(())
}

#[::std::prelude::v1::test]
fn a_sequence_gap_ends_the_epoch() -> Result<()> {
    let (mut control, mut peer) = paired()?;
    let server = std::thread::spawn(move || -> Result<()> {
        let packet = peer.read().map_err(Error::from)?;
        let request: Value = serde_json::from_slice(&packet.into_data())?;
        let event = json!({"type":"event","seq":2,"payload":{"type":"session_event"}});
        peer.send(Message::text(event.to_string()))
            .map_err(Error::from)?;
        // The client ends the epoch on the gap and may close the socket before
        // this reply is written, so a write error here is expected.
        let reply = json!({"type":"response","id":request["id"],"seq":0,"payload":{"sessions":[]}});
        let _ = peer.send(Message::text(reply.to_string()));
        Ok(())
    });
    let outcome = control.follow(roster()?, &mut |_| Ok(true));
    drop(control);
    assert!(matches!(
        outcome,
        Err(crate::Error::Control(Error::Sequence))
    ));
    assert!(server.join().is_ok_and(|result| result.is_ok()));
    Ok(())
}

#[::std::prelude::v1::test]
fn a_refusal_ends_the_epoch() -> Result<()> {
    let (mut control, mut peer) = paired()?;
    let server = std::thread::spawn(move || -> Result<()> {
        let packet = peer.read().map_err(Error::from)?;
        let request: Value = serde_json::from_slice(&packet.into_data())?;
        let reply = json!({"type":"response","id":request["id"],"seq":0,
            "error":{"code":"refused","status":403}});
        peer.send(Message::text(reply.to_string()))
            .map_err(Error::from)?;
        Ok(())
    });
    let outcome = control.follow(roster()?, &mut |_| Ok(true));
    drop(control);
    assert!(matches!(outcome, Err(crate::Error::Control(Error::Denied))));
    assert!(server.join().is_ok_and(|result| result.is_ok()));
    Ok(())
}
