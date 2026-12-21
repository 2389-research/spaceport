// ABOUTME: Bound one connection's event flood without delaying another connection.
// ABOUTME: Wait on a full socket, never on a clock, and refuse the flooded queue.
use super::super::inbox::{Overload, RETENTION};
use super::support::{Peer, paired};
use super::*;
use nix::{
    errno::Errno,
    poll::{PollFd, PollFlags, poll},
};
use std::{io::ErrorKind, os::fd::AsFd, sync::mpsc, thread};

// The flood outlasts any one reply's retention, so the bound stops the flooded
// reader and not the end of the server's own script.
const FLOOD: u64 = 4096;
// Frames written before the quiet read starts, so the flood is provably under way.
const ACTIVE: u64 = 64;
// How long one write may wait for room. Only a stuck run reaches it.
const ROOM: u16 = 4000;

// Why a writer stopped, so that a write waiting out its deadline cannot pass
// for a socket that closed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stop {
    // The writer streamed every frame it set out to write.
    Complete,
    // The socket closed under the writer, as it does when the test drops its end.
    Closed,
    // A write waited its whole deadline for room. Only a stuck run gets here.
    Stuck,
    // The test's own signal or release went away.
    Abandoned,
}

// How one wait for room ended.
enum Room {
    Freed,
    Closed,
    Stuck,
}

fn event(seq: u64) -> String {
    json!({"type":"event","seq":seq,"payload":{"type":"fixture","payload":{}}}).to_string()
}

fn reply(id: &str) -> String {
    json!({"type":"response","seq":0,"id":id,"payload":{"sessions":[]}}).to_string()
}

// Write event frames for as long as the socket takes them, holding mid-flood at
// the given frame until the test releases the writer, and report how many were
// written. The hold reports its own frame count, so a test bounds the flood a
// second connection read through without reading a clock.
fn flood(
    mut peer: Peer,
    hold: u64,
    started: mpsc::Sender<u64>,
    held: mpsc::Receiver<()>,
) -> (u64, Stop) {
    let mut written = 0;
    for seq in 1..=FLOOD {
        match peer.send(Message::text(event(seq))) {
            Ok(()) => written = seq,
            // The frame is buffered; a flush finishes it once the reader has
            // made room, so wait for the socket instead of a timeout.
            Err(tungstenite::Error::Io(error)) if error.kind() == ErrorKind::WouldBlock => {
                written = seq;
                match flush(&mut peer) {
                    Room::Freed => {}
                    Room::Closed => return (written, Stop::Closed),
                    Room::Stuck => return (written, Stop::Stuck),
                }
            }
            Err(_) => return (written, Stop::Closed),
        }
        if seq == hold {
            if started.send(seq).is_err() {
                return (written, Stop::Abandoned);
            }
            // The flood is under way and cannot end here: it stays active,
            // mid-stream, until the test releases it after its other read.
            if held.recv().is_err() {
                return (written, Stop::Abandoned);
            }
        }
    }
    (written, Stop::Complete)
}

// Finish the buffered frame, waiting for the socket to accept it.
fn flush(peer: &mut Peer) -> Room {
    loop {
        match peer.flush() {
            Ok(()) => return Room::Freed,
            Err(tungstenite::Error::Io(error)) if error.kind() == ErrorKind::WouldBlock => {
                let mut fds = [PollFd::new(peer.get_ref().as_fd(), PollFlags::POLLOUT)];
                match poll(&mut fds, ROOM) {
                    // An interrupted wait says nothing about the socket.
                    Err(Errno::EINTR) => {}
                    Ok(ready) if ready > 0 => {}
                    // The deadline expired with no room for the frame.
                    _ => return Room::Stuck,
                }
            }
            Err(_) => return Room::Closed,
        }
    }
}

// A panicking thread still reports its own failure rather than being joined on.
fn count(writer: thread::JoinHandle<(u64, Stop)>) -> (u64, Stop) {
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
    let (release, held) = mpsc::channel();
    let writer = thread::spawn(move || flood(chatty_peer, ACTIVE, started, held));
    let reader = thread::spawn(move || {
        let outcome = chatty.call("session.list", json!({}));
        (outcome, chatty)
    });

    // The quiet connection's read is in flight while the flood streams: its
    // server end answers only once the flood has passed its first frames, and
    // the writer holds there until this read has landed, so the flood cannot
    // have ended before it.
    let frames = active
        .recv()
        .unwrap_or_else(|_| panic!("the flood never reached its first frames"));
    assert_eq!(
        frames, ACTIVE,
        "the flood held after its first frames, so it was under way"
    );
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
    assert_eq!(
        quiet.inbox.overload(),
        None,
        "a connection that never met its bound reports no overload"
    );
    // Only now may the flood run on: it was still under way throughout the
    // quiet read above, which is the overlap this test claims.
    release
        .send(())
        .unwrap_or_else(|_| panic!("the flooding thread never asked to be released"));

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
    assert!(
        chatty.inbox.depth() <= RETENTION,
        "the flooded connection retained no more than its budget of {RETENTION} event bodies"
    );
    assert_eq!(
        chatty.inbox.last, RETENTION as u64,
        "the flooded connection accepted its events in order up to the bound"
    );
    assert_eq!(
        chatty.inbox.overload(),
        Some(Overload {
            retained: RETENTION,
            last: RETENTION as u64,
        }),
        "the flooded connection reports the bound it refused at, in order"
    );

    // Closing the socket is what ends a writer waiting for room.
    drop(chatty);
    let (written, stop) = count(writer);
    assert_ne!(
        stop,
        Stop::Stuck,
        "a write waited out its whole deadline instead of the socket closing"
    );
    assert!(
        written > RETENTION as u64,
        "the flood outlasted the queue it filled"
    );
    Ok(())
}

// A quiet peer's correlated read has to land inside the noisy peer's own
// budget: while a whole retention bound of event bodies passes the flooded
// connection, another connection's read still completes. The writer holds at
// that frame and reports it, so the budget is counted in events, never in time.
#[::std::prelude::v1::test]
fn a_quiet_read_lands_inside_the_flooded_connections_retention_budget() -> Result<()> {
    let budget = RETENTION as u64;
    let (mut chatty, chatty_peer) = paired()?;
    let (mut quiet, mut quiet_peer) = paired()?;
    let (started, active) = mpsc::channel();
    let (release, held) = mpsc::channel();
    let writer = thread::spawn(move || flood(chatty_peer, budget, started, held));
    let reader = thread::spawn(move || {
        let outcome = chatty.call("session.list", json!({}));
        (outcome, chatty)
    });

    // The flood stands at its budget, mid-stream and held there, so the read
    // below happens with no more than that many event bodies behind it.
    let frames = active
        .recv()
        .unwrap_or_else(|_| panic!("the flood never reached its hold frame"));
    assert_eq!(
        frames, budget,
        "the flood held at one whole budget of event bodies"
    );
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
        "the quiet connection kept none of the flood's events"
    );
    assert_eq!(
        quiet.inbox.last, 0,
        "the quiet connection consumed no event at all"
    );

    // Only now may the flood run on, so its budget was spent behind the read.
    release
        .send(())
        .unwrap_or_else(|_| panic!("the flooding thread never asked to be released"));
    let (outcome, chatty) = match reader.join() {
        Ok(reader) => reader,
        Err(_) => panic!("the flooded thread panicked"),
    };
    assert!(
        matches!(outcome, Err(crate::Error::Control(Error::Backlog))),
        "the flooded connection stopped at the bound it was held at"
    );
    drop(chatty);
    let (written, stop) = count(writer);
    assert_ne!(
        stop,
        Stop::Stuck,
        "a write waited out its whole deadline instead of the socket closing"
    );
    assert!(
        written > budget,
        "the flood outlasted the budget the quiet read was bounded by"
    );
    Ok(())
}

// The overload report is what a UI would paint instead of stale cells, so a
// quiet connection, one that holds its bound and one that refused must all read
// differently. This drives the inbox directly: no socket, no thread, no clock.
#[::std::prelude::v1::test]
fn an_overload_report_tells_a_stalled_stream_from_an_idle_one() -> Result<()> {
    let mut idle = Inbox::default();
    let mut stalled = Inbox::default();
    idle.receive(&event(1), "")?;
    for seq in 1..=RETENTION as u64 {
        stalled.receive(&event(seq), "")?;
    }
    assert_eq!(
        stalled.depth(),
        RETENTION,
        "a queue at its bound has taken every body it may hold"
    );
    assert_eq!(
        stalled.overload(),
        None,
        "a queue that holds its bound has not refused anything yet"
    );
    assert!(
        matches!(
            stalled.receive(&event(RETENTION as u64 + 1), ""),
            Err(Error::Backlog)
        ),
        "the body past the bound is refused"
    );
    assert_eq!(
        stalled.overload(),
        Some(Overload {
            retained: RETENTION,
            last: RETENTION as u64,
        }),
        "the refusal names its bound and the order it kept"
    );
    assert_eq!(
        idle.depth(),
        1,
        "a quiet connection holds only its own event"
    );
    assert_eq!(
        idle.overload(),
        None,
        "a connection holding an event has not refused anything"
    );
    assert_ne!(
        stalled.overload(),
        idle.overload(),
        "a stalled stream and a quiet one must not read the same"
    );
    Ok(())
}

// A reconnect is a whole budget, not whatever the last connection left of one:
// a connection that refused at the bound and was dropped leaves nothing behind
// for the connection that replaces it, which starts empty and answers its own
// correlated reply.
#[::std::prelude::v1::test]
fn a_reconnected_connection_gets_its_whole_budget_back() -> Result<()> {
    for round in 0..8u32 {
        let (mut control, peer) = paired()?;
        // The writer never holds: the bound alone stops the reader, and the
        // flood's own count says how far past it the flood ran.
        let (started, _reached) = mpsc::channel();
        let (_release, held) = mpsc::channel();
        let writer = thread::spawn(move || flood(peer, u64::MAX, started, held));
        let reader = thread::spawn(move || {
            let outcome = control.call("session.list", json!({}));
            (outcome, control)
        });
        let (outcome, control) = match reader.join() {
            Ok(reader) => reader,
            Err(_) => panic!("the flooded thread panicked"),
        };
        assert!(
            matches!(outcome, Err(crate::Error::Control(Error::Backlog))),
            "round {round} did not stop at the local bound"
        );
        assert_eq!(
            control.inbox.depth(),
            RETENTION,
            "round {round} refused before it held its whole budget"
        );
        // Dropping the connection is what lets a writer waiting for room go.
        drop(control);
        let (written, stop) = count(writer);
        assert_ne!(
            stop,
            Stop::Stuck,
            "round {round} waited out its deadline instead of the socket closing"
        );
        assert!(
            written > RETENTION as u64,
            "round {round} never reached the bound it refused at"
        );
    }
    // The connection that replaces the last one holds none of the budget its
    // predecessor spent: it reads its own first correlated reply.
    let (mut fresh, mut fresh_peer) = paired()?;
    assert_eq!(
        fresh.inbox.depth(),
        0,
        "a reconnected connection retained the flood before it"
    );
    assert_eq!(
        fresh.inbox.overload(),
        None,
        "a reconnected connection refused nothing"
    );
    fresh_peer
        .send(Message::text(reply("1")))
        .map_err(Error::from)?;
    let answer = fresh.call("session.list", json!({}))?;
    assert_eq!(
        serde_json::from_str::<Value>(answer.body.get())?,
        json!({"sessions":[]})
    );
    assert_eq!(
        fresh.inbox.depth(),
        0,
        "the reconnected connection kept no event"
    );
    Ok(())
}

// One connection's flood cannot grow another connection's retained depth:
// each connection's reply keeps its own budget, so the foreground connection
// holds exactly the bodies it took for its own unanswered request while another
// connection floods past its own bound, and only its own bound stops it.
#[::std::prelude::v1::test]
fn a_second_connections_flood_cannot_grow_the_firsts_retained_depth() -> Result<()> {
    let mut foreground = Inbox::default();
    let mut flooding = Inbox::default();
    // The foreground connection holds a few bodies of its own, inside its
    // budget.
    for seq in 1..=7u64 {
        foreground.receive(&event(seq), "")?;
    }
    // The other connection floods past its own bound and is refused there.
    for seq in 1..=RETENTION as u64 {
        flooding.receive(&event(seq), "")?;
    }
    assert!(
        matches!(
            flooding.receive(&event(RETENTION as u64 + 1), ""),
            Err(Error::Backlog)
        ),
        "the flooding connection did not stop at its own bound"
    );
    assert_eq!(flooding.depth(), RETENTION);
    assert_eq!(
        flooding.overload(),
        Some(Overload {
            retained: RETENTION,
            last: RETENTION as u64,
        })
    );
    // The foreground connection's retained depth is its own seven bodies, in
    // order, with no overload: the other connection's flood never reached it.
    assert_eq!(foreground.depth(), 7);
    assert_eq!(foreground.last, 7);
    assert_eq!(foreground.overload(), None);
    // It still takes its own bodies up to its own bound, and its own bound is
    // what refuses the next one.
    for seq in 8..=RETENTION as u64 {
        foreground.receive(&event(seq), "")?;
    }
    assert_eq!(foreground.depth(), RETENTION);
    assert!(
        matches!(
            foreground.receive(&event(RETENTION as u64 + 1), ""),
            Err(Error::Backlog)
        ),
        "the foreground connection grew past its own bound"
    );
    assert_eq!(
        foreground.overload(),
        Some(Overload {
            retained: RETENTION,
            last: RETENTION as u64,
        })
    );
    Ok(())
}
