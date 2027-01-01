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

fn shrink_socket_buffers(local: &Channel, peer: &UnixStream) -> Result<()> {
    let Channel::Unix(local) = local else {
        return Err(Error::Invalid.into());
    };
    for stream in [local, peer] {
        let sock = socket2::SockRef::from(stream);
        sock.set_send_buffer_size(4096)?;
        sock.set_recv_buffer_size(4096)?;
    }
    Ok(())
}

fn saturate_send_buffer<S>(
    ws: &mut WebSocket<S>,
    set_nonblocking: impl Fn(&S, bool) -> std::io::Result<()>,
    mut next_frame: impl FnMut(usize) -> Message,
) -> Result<usize>
where
    S: std::io::Read + std::io::Write,
{
    set_nonblocking(ws.get_ref(), true)?;
    let mut queued = 0usize;
    let mut blocked = false;
    for index in 0..512 {
        match ws.send(next_frame(index)) {
            Ok(()) => queued += 1,
            Err(tungstenite::Error::Io(err))
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                blocked = true;
                break;
            }
            Err(err) => {
                let _ = set_nonblocking(ws.get_ref(), false);
                return Err(Error::from(err).into());
            }
        }
    }
    set_nonblocking(ws.get_ref(), false)?;
    assert!(blocked, "send buffer never saturated after {queued} frames");
    Ok(queued)
}

fn pair_with_small_read_buffer() -> Result<(WebSocket<Channel>, Socket)> {
    let (local, peer) = UnixStream::pair()?;
    for socket in [&local, &peer] {
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        socket.set_write_timeout(Some(Duration::from_secs(1)))?;
    }
    let config = tungstenite::protocol::WebSocketConfig::default().read_buffer_size(64);
    Ok((
        WebSocket::from_raw_socket(local.into(), Role::Client, Some(config)),
        WebSocket::from_raw_socket(peer, Role::Server, None),
    ))
}

fn wait_for_pong_after_drain(mut peer: Socket, expected: &'static [u8]) -> Result<()> {
    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
    use std::os::fd::AsFd as _;

    // Wait until the client reads past the Ping into the following filler frames
    // and frees peer send-buffer space. A buggy non-blocking flush on Ping runs
    // before those filler frames are read and hits WouldBlock immediately.
    let mut fds = [PollFd::new(peer.get_ref().as_fd(), PollFlags::POLLOUT)];
    let ready = poll(&mut fds, PollTimeout::from(1500u16))
        .map_err(|err| std::io::Error::from_raw_os_error(err as i32))?;
    assert!(ready > 0, "client never drained past Ping before flushing");
    assert!(
        fds[0]
            .revents()
            .is_some_and(|flags| flags.contains(PollFlags::POLLOUT)),
        "peer socket closed before client drained past Ping"
    );

    loop {
        match peer.read().map_err(Error::from)? {
            Message::Binary(_) => {}
            Message::Pong(payload) if payload.as_ref() == expected => return Ok(()),
            other => panic!("unexpected frame while waiting for Pong({expected:?}): {other:?}"),
        }
    }
}

#[test]
fn control_and_data_drains_flush_pongs_after_restoring_blocking_mode() -> Result<()> {
    let (mut term, _, _) = connection()?;
    let (control_local, mut control) = pair_with_small_read_buffer()?;
    let (data_local, mut data) = pair_with_small_read_buffer()?;
    term.target.control.socket = control_local;
    term.data = Data::new(data_local);
    term.next(Duration::from_secs(1))?;

    shrink_socket_buffers(term.target.control.socket.get_ref(), control.get_ref())?;
    shrink_socket_buffers(term.data.socket.get_ref(), data.get_ref())?;

    // Saturate both client -> server send buffers so any non-blocking flush
    // hits WouldBlock while the peer is not yet draining.
    saturate_send_buffer(
        &mut term.target.control.socket,
        Channel::set_nonblocking,
        |_| Message::binary(vec![b'c'; 2048]),
    )?;
    saturate_send_buffer(&mut term.data.socket, Channel::set_nonblocking, |_| {
        Message::binary(vec![b'd'; 2048])
    })?;

    // Queue Ping followed by filler frames that saturate server -> client so
    // the peer thread only begins draining once the client has read past Ping.
    control
        .send(Message::Ping(b"ctrl".as_slice().into()))
        .map_err(Error::from)?;
    let pad = "a".repeat(8 * 1024);
    let ctrl_fillers = saturate_send_buffer(&mut control, UnixStream::set_nonblocking, |i| {
        let event =
            json!({"type":"event","seq":i + 1,"payload":{"type":"session_event","pad":pad}});
        Message::text(event.to_string())
    })?;
    assert!(ctrl_fillers < 30);

    data.send(Message::binary(b"hi".as_slice()))
        .map_err(Error::from)?;
    data.send(Message::Ping(b"data".as_slice().into()))
        .map_err(Error::from)?;
    let data_fillers = saturate_send_buffer(&mut data, UnixStream::set_nonblocking, |_| {
        Message::binary(vec![b' '; 8 * 1024])
    })?;
    assert!(data_fillers < PAINT_BATCH - 1);

    let ready = std::sync::Arc::new(std::sync::Barrier::new(3));
    let ctrl_ready = std::sync::Arc::clone(&ready);
    let data_ready = std::sync::Arc::clone(&ready);
    let ctrl_server = std::thread::spawn(move || -> Result<()> {
        ctrl_ready.wait();
        wait_for_pong_after_drain(control, b"ctrl")
    });
    let data_server = std::thread::spawn(move || -> Result<()> {
        data_ready.wait();
        wait_for_pong_after_drain(data, b"data")
    });

    ready.wait();
    let updates = term.next(Duration::from_secs(1))?;
    assert!(
        updates
            .iter()
            .any(|u| matches!(u, SurfaceUpdate::Rows { .. } | SurfaceUpdate::Frame(_)))
    );
    assert!(
        ctrl_server.join().is_ok_and(|res| res.is_ok()),
        "control peer did not receive Pong after blocking flush"
    );
    assert!(
        data_server.join().is_ok_and(|res| res.is_ok()),
        "data peer did not receive Pong after blocking flush"
    );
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
