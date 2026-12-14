// ABOUTME: Exercise the adapter on paired Unix streams with real WebSocket frames.
// ABOUTME: Assert that loss ends input, and that dropping the worker releases both channels.
use super::*;
use crate::surface::tests::{RESIZE, snapshot};
use spaceport_backend::Terminal as _;
use tungstenite::protocol::Role;

type Socket = WebSocket<UnixStream>;

fn pair() -> Result<(Socket, Socket)> {
    let (local, peer) = UnixStream::pair()?;
    for socket in [&local, &peer] {
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        socket.set_write_timeout(Some(Duration::from_secs(1)))?;
    }
    Ok((
        WebSocket::from_raw_socket(local, Role::Client, None),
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
        block: "block:one".into(),
        client: "local".into(),
        control: Control {
            inbox: Default::default(),
            limit: LIMIT,
            request: 0,
            socket,
        },
        session: "session:fixture".into(),
    };
    let term = Terminal {
        data: Data(local),
        display,
        keys: None,
        mouse: None,
        sync: None,
        target,
    };
    Ok((term, control, data))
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
    let (mut term, mut control, mut data) = connection()?;
    data.send(Message::binary(b"\x1b[?2004h".to_vec()))
        .map_err(Error::from)?;
    let server = std::thread::spawn(move || -> Result<()> {
        for (id, method, reply) in [
            (
                "1",
                "session.list_clients",
                json!({"clients":[{"client_id":"local"}]}),
            ),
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
