// ABOUTME: Bound one connection's event flood without delaying another connection.
// ABOUTME: Wait on a full socket, never on a clock, and refuse the flooded queue.
use super::super::inbox::RETENTION;
use super::support::{Peer, paired};
use super::*;
use nix::poll::{PollFd, PollFlags, poll};
use std::{io::ErrorKind, os::fd::AsFd, sync::mpsc, thread};

// The flood outlasts any one reply's retention, so the bound stops the flooded
// reader and not the end of the server's own script.
const FLOOD: u64 = 4096;
// Frames written before the quiet read starts, so the flood is provably under way.
const ACTIVE: u64 = 64;
// How long one write may wait for room. Only a stuck run reaches it.
const ROOM: u16 = 4000;

fn event(seq: u64) -> String {
    json!({"type":"event","seq":seq,"payload":{"type":"fixture","payload":{}}}).to_string()
}

fn reply(id: &str) -> String {
    json!({"type":"response","seq":0,"id":id,"payload":{"sessions":[]}}).to_string()
}

// Write event frames for as long as the socket takes them, signalling once the
// flood is under way, and report how many were written.
fn flood(mut peer: Peer, started: mpsc::Sender<()>) -> u64 {
    let mut written = 0;
    for seq in 1..=FLOOD {
        match peer.send(Message::text(event(seq))) {
            Ok(()) => written = seq,
            // The frame is buffered; a flush finishes it once the reader has
            // made room, so wait for the socket instead of a timeout.
            Err(tungstenite::Error::Io(error)) if error.kind() == ErrorKind::WouldBlock => {
                written = seq;
                if !flush(&mut peer) {
                    return written;
                }
            }
            Err(_) => return written,
        }
        if seq == ACTIVE && started.send(()).is_err() {
            return written;
        }
    }
    written
}

// Finish the buffered frame, waiting for the socket to accept it.
fn flush(peer: &mut Peer) -> bool {
    loop {
        match peer.flush() {
            Ok(()) => return true,
            Err(tungstenite::Error::Io(error)) if error.kind() == ErrorKind::WouldBlock => {
                let mut fds = [PollFd::new(peer.get_ref().as_fd(), PollFlags::POLLOUT)];
                if !matches!(poll(&mut fds, ROOM), Ok(ready) if ready > 0) {
                    return false;
                }
            }
            Err(_) => return false,
        }
    }
}

// A panicking thread still reports its own failure rather than being joined on.
fn count(writer: thread::JoinHandle<u64>) -> u64 {
    match writer.join() {
        Ok(written) => written,
        Err(_) => panic!("the flooding thread panicked"),
    }
}

#[::std::prelude::v1::test]
fn a_flooded_connection_cannot_delay_another_connections_read() -> Result<()> {
    let (mut chatty, chatty_peer) = paired()?;
    let (mut quiet, mut quiet_peer) = paired()?;
    let (started, active) = mpsc::channel();
    let writer = thread::spawn(move || flood(chatty_peer, started));
    let reader = thread::spawn(move || {
        let outcome = chatty.call("session.list", json!({}));
        (outcome, chatty)
    });

    // The quiet connection's read is in flight while the flood streams: its
    // server end answers only once the flood has passed its first frames.
    active
        .recv()
        .unwrap_or_else(|_| panic!("the flood never reached its first frames"));
    quiet_peer
        .send(Message::text(reply("1")))
        .map_err(Error::from)?;
    let answer = quiet.call("session.list", json!({}))?;
    assert_eq!(
        serde_json::from_str::<Value>(answer.body.get())?,
        json!({"sessions":[]})
    );
    assert_eq!(
        quiet.inbox.depth(),
        0,
        "the quiet connection retained none of the flood's events"
    );
    assert_eq!(
        quiet.inbox.last, 0,
        "the quiet connection consumed no event at all"
    );

    // The flooded connection refuses at the local bound instead of growing
    // without limit behind its own unanswered request.
    let (outcome, chatty) = match reader.join() {
        Ok(reader) => reader,
        Err(_) => panic!("the flooded thread panicked"),
    };
    assert!(
        matches!(outcome, Err(crate::Error::Control(Error::Backlog))),
        "the flooded connection must stop at the local bound"
    );
    assert_eq!(
        chatty.inbox.depth(),
        RETENTION,
        "the flooded queue holds its bound and no more"
    );
    assert_eq!(
        chatty.inbox.last, RETENTION as u64,
        "the flooded connection accepted its events in order up to the bound"
    );

    // Closing the socket is what ends a writer waiting for room.
    drop(chatty);
    assert!(
        count(writer) > RETENTION as u64,
        "the flood outlasted the queue it filled"
    );
    Ok(())
}
