// ABOUTME: Exercise the adapter on paired Unix streams with real WebSocket frames.
// ABOUTME: Assert that loss ends input, and that dropping the worker releases both channels.
use super::*;
use crate::surface::tests::{RESIZE, snapshot};
use spaceport_backend::Terminal as _;
use tungstenite::protocol::Role;

mod boundaries;
mod input;
mod ownership;
mod performance;
mod refusal;
mod shared;

type Socket = WebSocket<UnixStream>;

fn pair() -> Result<(WebSocket<Channel>, Socket)> {
    let (local, peer) = UnixStream::pair()?;
    for socket in [&local, &peer] {
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        socket.set_write_timeout(Some(Duration::from_secs(1)))?;
    }
    Ok((
        WebSocket::from_raw_socket(local.into(), Role::Client, None),
        WebSocket::from_raw_socket(peer, Role::Server, None),
    ))
}

fn connection() -> Result<(Terminal, Socket, Socket)> {
    let (socket, control) = pair()?;
    let (local, data) = pair()?;
    let mut display = Stream::new(42)?;
    display.feed(&snapshot(b'A'))?;
    display.feed(RESIZE)?;
    let target = Target {
        access: Access::Exclusive(Size::new(80, 24).map_err(|_| Error::Invalid)?),
        block: "block:one".into(),
        client: "local".into(),
        control: Control {
            idle: 0,
            inbox: Default::default(),
            limit: LIMIT,
            request: 0,
            socket,
            now: std::sync::Arc::new(Instant::now),
        },
        session: "session:fixture".into(),
        window: None,
    };
    let term = Terminal {
        data: Data::new(local),
        display,
        input_yielded: false,
        keys: None,
        last_hover: None,
        mouse: None,
        sync: None,
        target,
    };
    Ok((term, control, data))
}

fn expect_detach(peer: &mut Socket) -> Result<()> {
    let packet = peer.read().map_err(Error::from)?;
    let request: Value = serde_json::from_slice(&packet.into_data())?;
    assert_eq!(request["method"], "session.detach");
    assert_eq!(request["payload"], json!({"session_id":"session:fixture"}));
    let response = json!({"type":"response","seq":0,"id":request["id"],"payload":{}});
    peer.send(Message::text(response.to_string()))
        .map_err(Error::from)?;
    Ok(())
}

#[test]
fn consecutive_sync_frames_get_separate_deadlines() -> Result<()> {
    let (mut term, _control, _data) = connection()?;
    term.updates()?;
    term.display.feed(b"\x1b[?2026hA")?;
    term.updates()?;
    term.sync = Some(Instant::now() - SYNC_TIMEOUT);
    term.display.feed(b"\x1b[?2026l\x1b[?2026hB")?;
    term.updates()?;
    assert!(term.display.emulator().is_some_and(|e| e.sync_pending()));
    term.sync = Some(Instant::now() - SYNC_TIMEOUT);
    assert!(!term.updates()?.is_empty());
    Ok(())
}

fn expect_close(peer: &mut Socket) {
    assert!(matches!(
        peer.read(),
        Ok(Message::Close(Some(CloseFrame {
            code: CloseCode::Normal,
            ..
        })))
    ));
}

#[test]
fn data_loss_before_an_input_prevents_any_control_write() -> Result<()> {
    let (mut term, mut control, data) = connection()?;
    // A concurrent child launch can hold a duplicate descriptor until exec.
    // Signal the simulated disconnect on the socket before closing our handle.
    data.get_ref().shutdown(std::net::Shutdown::Both)?;
    drop(data);
    assert!(
        term.input(&ClientPaneInputEvent::TextCommit("x".into()))
            .is_err()
    );
    drop(term);
    expect_close(&mut control);
    Ok(())
}

#[test]
fn one_column_cannot_reach_a_host_that_the_emulator_cannot_display() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let size = Size::new(1, 2).map_err(|_| Error::Invalid)?;
    assert!(term.resize(size).is_err());
    drop(term);
    expect_close(&mut control);
    expect_close(&mut data);
    Ok(())
}

#[test]
fn mode_change_applies_to_the_very_next_paste() -> Result<()> {
    paste_after_mode_change(false)?;
    paste_after_mode_change(true)
}

fn paste_after_mode_change(shared: bool) -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let clients = vec![json!({"client_id":"local"})];
    let selection = std::sync::Arc::new(());
    if shared {
        term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
        term.focus(true)?;
    }
    data.send(Message::binary(b"\x1b[?2004h".to_vec()))
        .map_err(Error::from)?;
    let server = std::thread::spawn(move || -> Result<()> {
        if shared {
            shared::expect_write(
                &mut control,
                "\x1b[200~é\x1b[201~",
                json!({"bytes_written":14}),
            )?;
            expect_detach(&mut control)?;
            expect_close(&mut control);
            return Ok(());
        }
        for (id, method, reply) in [
            ("1", "session.list_clients", json!({"clients":clients})),
            (
                "2",
                "com.superlogical.terminal.write",
                json!({"bytes_written":14}),
            ),
        ] {
            let packet = control.read().map_err(Error::from)?;
            let request: Value = serde_json::from_slice(&packet.into_data())?;
            let payload = &request["payload"];
            assert_eq!(request["id"], id);
            assert_eq!(request["method"], method);
            assert_eq!(payload["session_id"], "session:fixture");
            if id == "2" {
                assert_eq!(payload["block_id"], "block:one");
                assert_eq!(payload["args"]["data"], "\x1b[200~é\x1b[201~");
            }
            let response = json!({"type":"response","seq":0,"id":id,"payload":reply});
            control
                .send(Message::text(response.to_string()))
                .map_err(Error::from)?;
        }
        expect_close(&mut control);
        Ok(())
    });
    let sent = term.input(&ClientPaneInputEvent::Paste("é".into()));
    drop(term);
    assert!(server.join().is_ok_and(|r| r.is_ok()));
    sent?;
    expect_close(&mut data);
    Ok(())
}

#[test]
fn releasing_selection_before_dispatch_cancels_the_write() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    drop(selection);
    let server = std::thread::spawn(move || -> Result<()> {
        expect_detach(&mut control)?;
        expect_close(&mut control);
        Ok(())
    });
    let outcome = term.input(&ClientPaneInputEvent::TextCommit("x".into()));
    drop(term);
    assert!(server.join().is_ok_and(|result| result.is_ok()));
    assert!(matches!(outcome, Err(crate::Error::Disconnected)));
    expect_close(&mut data);
    Ok(())
}

#[test]
fn idle_terminal_handles_bounded_batches_without_losing_the_next_frame() -> Result<()> {
    let (mut terminal, mut peer, mut data) = connection()?;
    for seq in 1..=45 {
        let event = json!({"type":"event","seq":seq,"payload":{"type":"session_event"}});
        peer.send(Message::text(event.to_string()))
            .map_err(Error::from)?;
    }
    data.send(Message::binary(b"live".as_slice()))
        .map_err(Error::from)?;
    let initial = terminal.next(Duration::from_secs(1))?;
    assert!(initial.iter().any(|u| matches!(u, SurfaceUpdate::Frame(_))));
    assert!(!terminal.next(Duration::from_secs(1))?.is_empty());
    let gap = json!({"type":"event","seq":47,"payload":{"type":"session_event"}});
    peer.send(Message::text(gap.to_string()))
        .map_err(Error::from)?;
    assert!(matches!(
        terminal.next(Duration::from_secs(1)),
        Err(crate::Error::Control(Error::Sequence))
    ));
    Ok(())
}

#[test]
fn queued_output_reaches_the_same_paint_without_waiting_for_more() -> Result<()> {
    let (mut term, _control, mut data) = connection()?;
    term.next(Duration::from_secs(1))?;
    for packet in [b"B\x1b[".as_slice(), b"31mC", b"D"] {
        data.send(Message::binary(packet)).map_err(Error::from)?;
    }
    let updates = term.next(Duration::from_secs(1))?;
    assert!(
        updates
            .iter()
            .any(|u| matches!(u, SurfaceUpdate::Rows { .. } | SurfaceUpdate::Frame(_)))
    );
    let emulator = term.display.emulator().ok_or(Error::Invalid)?;
    assert_eq!(emulator.cursor_position(), Some((4, 0)));
    Ok(())
}

#[test]
fn shared_input_yields_to_a_program_exit() -> Result<()> {
    exit_before_command(true)
}

#[test]
fn shared_resize_yields_to_a_program_exit() -> Result<()> {
    exit_before_command(false)
}

fn exit_before_command(typing: bool) -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    term.next(Duration::ZERO)?;
    let exit = b"done\x1b_rex1;42;{\"type\":\"child_exited\",\"exit_code\":7}\x1b\\";
    data.send(Message::binary(exit.as_slice()))
        .map_err(Error::from)?;
    if typing {
        assert!(!term.try_input(&ClientPaneInputEvent::TextCommit("x".into()))?);
    } else {
        term.resize(Size::new(100, 30).map_err(|_| Error::Invalid)?)?;
    }
    let last = term.next(Duration::ZERO)?;
    assert!(
        last.iter()
            .any(|u| matches!(u, SurfaceUpdate::Rows { .. } | SurfaceUpdate::Frame(_)))
    );
    assert!(matches!(
        last.last(),
        Some(SurfaceUpdate::Ended(Exit { code: Some(7) }))
    ));
    let leaving = std::thread::spawn(move || drop(term));
    expect_detach(&mut control)?;
    assert!(leaving.join().is_ok());
    expect_close(&mut control);
    Ok(())
}

#[test]
fn continuous_output_yields_and_preserves_exit_order() -> Result<()> {
    let (mut term, _control, mut data) = connection()?;
    term.next(Duration::from_secs(1))?;
    for _ in 0..8 {
        data.send(Message::binary(b"x".as_slice()))
            .map_err(Error::from)?;
    }
    let exit = b"\x1b_rex1;42;{\"type\":\"child_exited\",\"exit_code\":7}\x1b\\";
    data.send(Message::binary(exit.as_slice()))
        .map_err(Error::from)?;
    data.close(None).map_err(Error::from)?;
    let first = term.next(Duration::from_secs(1))?;
    assert!(!first.iter().any(|u| matches!(u, SurfaceUpdate::Ended(_))));
    let last = term.next(Duration::from_secs(1))?;
    assert!(matches!(
        last.last(),
        Some(SurfaceUpdate::Ended(Exit { code: Some(7) }))
    ));
    Ok(())
}

#[test]
fn control_and_data_drains_flush_pongs_after_restoring_blocking_mode() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    term.next(Duration::from_secs(1))?;
    control
        .send(Message::Ping(b"ctrl".as_slice().into()))
        .map_err(Error::from)?;
    data.send(Message::binary(b"hi".as_slice()))
        .map_err(Error::from)?;
    data.send(Message::Ping(b"data".as_slice().into()))
        .map_err(Error::from)?;
    let updates = term.next(Duration::from_secs(1))?;
    assert!(
        updates
            .iter()
            .any(|u| matches!(u, SurfaceUpdate::Rows { .. } | SurfaceUpdate::Frame(_)))
    );
    assert!(matches!(control.read(), Ok(Message::Pong(payload)) if payload.as_ref() == b"ctrl"));
    assert!(matches!(data.read(), Ok(Message::Pong(payload)) if payload.as_ref() == b"data"));
    Ok(())
}

#[test]
fn terminal_next_skips_timeout_for_tail_caches_timeout_and_reads_exit_after_peer_close()
-> Result<()> {
    let (mut term, _control, mut data) = connection()?;
    // Drain the initial snapshot frame without touching the data socket.
    term.next(Duration::from_secs(1))?;
    assert_eq!(term.data.read_timeout, None);

    // A buffered tail packet is read without calling set_read_timeout.
    term.data.tail = Some(tungstenite::Bytes::from_static(b"tail"));
    let from_tail = term.next(Duration::from_millis(25))?;
    assert!(
        from_tail
            .iter()
            .any(|u| matches!(u, SurfaceUpdate::Rows { .. } | SurfaceUpdate::Frame(_)))
    );
    assert_eq!(term.data.read_timeout, None);

    // Reading from the socket applies and caches the timeout.
    data.send(Message::binary(b"live".as_slice()))
        .map_err(Error::from)?;
    let live = term.next(Duration::from_millis(25))?;
    assert!(
        live.iter()
            .any(|u| matches!(u, SurfaceUpdate::Rows { .. } | SurfaceUpdate::Frame(_)))
    );
    assert_eq!(term.data.read_timeout, Some(Duration::from_millis(25)));

    // Peer sends ChildExited and closes the socket before the next timeout change.
    let exit = b"\x1b_rex1;42;{\"type\":\"child_exited\",\"exit_code\":9}\x1b\\";
    data.send(Message::binary(exit.as_slice()))
        .map_err(Error::from)?;
    data.get_ref().shutdown(std::net::Shutdown::Both)?;
    drop(data);

    // Changing the timeout forces a setsockopt call on the peer-closed socket;
    // EINVAL (InvalidInput) on macOS must not hide the buffered ChildExited.
    let ended = term.next(Duration::from_millis(50))?;
    assert!(matches!(
        ended.last(),
        Some(SurfaceUpdate::Ended(Exit { code: Some(9) }))
    ));
    Ok(())
}
