// ABOUTME: Exercise one membership-checked action per shared terminal write.
// ABOUTME: Cover Pi editing, cancellation and receipts on actual WebSocket frames.
use super::*;
use spaceport_backend::{ClientKeyCode, ClientKeyKind};

pub(super) fn expect_write(peer: &mut Socket, text: &str, result: Value) -> Result<()> {
    expect_action(
        peer,
        "com.superlogical.terminal.write",
        json!({"data":text}),
        result,
    )
}

fn expect_action(peer: &mut Socket, action: &str, args: Value, result: Value) -> Result<()> {
    let packet = peer.read().map_err(Error::from)?;
    let request: Value = serde_json::from_slice(&packet.into_data())?;
    assert_eq!(request["method"], "client.action");
    assert_eq!(
        request["payload"],
        json!({
            "session_id":"session:fixture","block_id":"block:one",
            "action":action,"args":args
        })
    );
    let reply = json!({"type":"response","seq":0,"id":request["id"],"payload":{"result":result}});
    peer.send(Message::text(reply.to_string()))
        .map_err(Error::from)?;
    Ok(())
}

#[test]
fn resize_only_unowned_shared_terminals() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    // Size queries do not encode keys. A busy terminal must survive a drag.
    for _ in 0..32 {
        data.send(Message::binary(b"x".to_vec()))
            .map_err(Error::from)?;
    }
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    let server = std::thread::spawn(move || -> Result<()> {
        for dimensions in [json!({"owner":"other"}), json!({}), json!({"owner":null})] {
            expect_action(
                &mut control,
                "com.superlogical.terminal.size",
                json!({}),
                dimensions,
            )?;
        }
        expect_action(
            &mut control,
            "com.superlogical.terminal.resize",
            json!({"columns":99,"rows":25}),
            json!({}),
        )?;
        expect_detach(&mut control)?;
        expect_close(&mut control);
        Ok(())
    });
    for cols in [97, 98, 99] {
        term.resize(Size::new(cols, 25).map_err(|_| Error::Invalid)?)?;
    }
    drop(term);
    assert!(server.join().is_ok_and(|r| r.is_ok()));
    expect_close(&mut data);
    Ok(())
}

#[test]
fn typing_then_backspace_takes_one_action_each() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    let server = std::thread::spawn(move || -> Result<()> {
        for text in ["pi", "\x7f", "\x7f"] {
            expect_write(&mut control, text, json!({"bytes_written":text.len()}))?;
        }
        expect_detach(&mut control)?;
        expect_close(&mut control);
        Ok(())
    });
    term.input(&ClientPaneInputEvent::TextCommit("pi".into()))?;
    for kind in [ClientKeyKind::Press, ClientKeyKind::Repeat] {
        term.input(&ClientPaneInputEvent::Key {
            code: ClientKeyCode::Backspace,
            modifiers: 0,
            kind,
            repeat_count: 1,
            shifted_codepoint: None,
            generated_text: None,
            tracks_release: false,
            physical_key_id: None,
            windows_record: None,
        })?;
    }
    drop(term);
    assert!(server.join().is_ok_and(|r| r.is_ok()));
    expect_close(&mut data);
    Ok(())
}

#[test]
fn short_or_missing_receipts_fail_without_retry() -> Result<()> {
    for result in [json!({"bytes_written":1}), json!({})] {
        let (mut term, mut control, mut data) = connection()?;
        let selection = std::sync::Arc::new(());
        term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
        let server = std::thread::spawn(move || -> Result<()> {
            expect_write(&mut control, "é", result)?;
            expect_detach(&mut control)?;
            expect_close(&mut control);
            Ok(())
        });
        let outcome = term.try_input(&ClientPaneInputEvent::TextCommit("é".into()));
        drop(term);
        assert!(server.join().is_ok_and(|r| r.is_ok()));
        assert!(matches!(
            outcome,
            Err(crate::Error::Control(Error::Invalid))
        ));
        expect_close(&mut data);
    }
    Ok(())
}

#[test]
#[ignore = "requires the isolated probe-rex-macos.sh --terminal server"]
fn detaching_revokes_the_write_action() -> Result<()> {
    let root = std::env::var_os("SPACEPORT_REX_FIXTURE").ok_or(Error::Invalid)?;
    let root = std::path::Path::new(&root);
    assert!(
        root.parent() == Some(std::path::Path::new("/private/tmp"))
            && root
                .file_name()
                .is_some_and(|n| n.as_encoded_bytes().starts_with(b"rx."))
    );
    let pin = std::fs::read(root.join("identity.json"))?;
    let created: Value = serde_json::from_slice(&std::fs::read(root.join("created.json"))?)?;
    let connect = || -> Result<UnixStream> {
        let stream = UnixStream::connect(root.join("fixture.sock"))?;
        let timeout = Some(Duration::from_secs(4));
        stream.set_read_timeout(timeout)?;
        stream.set_write_timeout(timeout)?;
        Ok(stream)
    };
    let sid = created["session_id"].as_str().ok_or(Error::Invalid)?;
    let bid = created["initial_windows"][0]["block_ids"][0]
        .as_str()
        .ok_or(Error::Invalid)?;
    let selection = std::sync::Arc::new(());
    let attach = || {
        Terminal::attach_shared(
            connect()?,
            connect()?,
            &pin,
            sid,
            bid,
            std::sync::Arc::downgrade(&selection),
        )
    };
    let mut term = attach()?;
    let window = term.target.window.clone().ok_or(crate::Error::Identity)?;
    assert!(term.check_window(&window).is_ok());
    assert!(matches!(
        term.check_window("different"),
        Err(crate::Error::Identity)
    ));
    // On this isolated fixture, a second client owns the grid. A shared
    // resize must neither apply nor register a deferred size with Rex.
    let mut owner = attach()?;
    owner.target.claim()?;
    let size = "com.superlogical.terminal.size";
    let before = owner.target.method(size, json!({}))?;
    assert_eq!(before["owner"], owner.target.client);
    let cols = if before["columns"] == 99 { 98 } else { 99 };
    term.resize(Size::new(cols, 25).map_err(|_| Error::Invalid)?)?;
    assert_eq!(owner.target.method(size, json!({}))?, before);
    drop(owner);
    term.target
        .call("session.detach", json!({"session_id":sid}))?;
    // Check the control channel directly. The data channel may already have closed.
    let outcome = term.target.write(" ");
    assert!(matches!(outcome, Err(crate::Error::Control(Error::Moving))));
    Ok(())
}

#[test]
fn lost_view_reply_closes_without_sending_a_second_request() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    let server = std::thread::spawn(move || -> Result<()> {
        let packet = control.read().map_err(Error::from)?;
        let request: Value = serde_json::from_slice(&packet.into_data())?;
        assert_eq!(request["method"], "session.view");
        let reply = json!({"type":"response","seq":0,"id":"wrong","payload":{}});
        control
            .send(Message::text(reply.to_string()))
            .map_err(Error::from)?;
        expect_close(&mut control);
        Ok(())
    });
    let outcome = term
        .target
        .control
        .verify_target("session:fixture", "block:one");
    drop(term);
    assert!(server.join().is_ok_and(|r| r.is_ok()));
    assert!(matches!(
        outcome,
        Err(crate::Error::Control(Error::Correlation))
    ));
    expect_close(&mut data);
    Ok(())
}

#[test]
fn a_correlated_conflict_allows_a_fresh_view() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let server = std::thread::spawn(move || -> Result<()> {
        for id in ["1", "2"] {
            let packet = control.read().map_err(Error::from)?;
            let request: Value = serde_json::from_slice(&packet.into_data())?;
            assert_eq!(request["method"], "session.view");
            assert_eq!(request["id"], id);
            let reply = if id == "1" {
                json!({"type":"response","seq":0,"id":id,"error":{"code":"conflict","status":409}})
            } else {
                json!({"type":"response","seq":1,"id":id,"payload":{"revision":2}})
            };
            control
                .send(Message::text(reply.to_string()))
                .map_err(Error::from)?;
        }
        expect_close(&mut control);
        Ok(())
    });
    let mut view = || {
        term.target
            .call("session.view", json!({"session_id":"session:fixture"}))
    };
    assert!(matches!(view(), Err(crate::Error::Control(Error::Moving))));
    assert_eq!(view()?["revision"], 2);
    drop(term);
    assert!(server.join().is_ok_and(|r| r.is_ok()));
    expect_close(&mut data);
    Ok(())
}

#[test]
fn local_history_tracks_the_thumb_without_writing_to_the_program() -> Result<()> {
    let (mut term, _control, mut data) = connection()?;
    term.next(Duration::ZERO)?;
    data.send(Message::binary(b"\r\n2\r\n3\r\n4".as_slice()))
        .map_err(Error::from)?;
    term.next(Duration::from_secs(1))?;
    let metrics = term.scroll_metrics().ok_or(Error::Invalid)?;
    assert_eq!(metrics.viewport_rows, 2);
    assert_eq!(metrics.offset_from_bottom, 0);
    assert_eq!(metrics.max_offset_from_bottom, 2);
    term.scroll_to(u64::MAX);
    assert!(!term.next(Duration::ZERO)?.is_empty());
    assert_eq!(
        term.scroll_metrics()
            .ok_or(Error::Invalid)?
            .offset_from_bottom,
        2
    );
    term.scroll_to(0);
    assert_eq!(
        term.scroll_metrics()
            .ok_or(Error::Invalid)?
            .offset_from_bottom,
        0
    );
    Ok(())
}

#[test]
fn mouse_reports_cannot_target_live_cells_from_history() -> Result<()> {
    use spaceport_backend::{ClientMouseButton, ClientMousePosition};
    let (mut term, _control, mut data) = connection()?;
    term.next(Duration::ZERO)?;
    data.send(Message::binary(
        b"\r\n2\r\n3\r\n4\x1b[?1003h\x1b[?1006h".as_slice(),
    ))
    .map_err(Error::from)?;
    term.next(Duration::from_secs(1))?;
    let mouse = |kind| ClientPaneInputEvent::Mouse {
        kind,
        position: ClientMousePosition::Cell { column: 1, row: 1 },
        geometry: None,
        modifiers: 0,
        lines: 1,
    };
    let down = mouse(ClientMouseKind::Down(ClientMouseButton::Left));
    let emulator = term.display.emulator().ok_or(Error::Invalid)?;
    assert!(!encode(emulator, &down)?.is_empty());
    emulator.scroll(Scroll::Top);
    assert!(encode(emulator, &down)?.is_empty());
    assert!(encode(emulator, &mouse(ClientMouseKind::ScrollDown))?.is_empty());
    assert_eq!(emulator.scroll_metrics().offset, 1);
    Ok(())
}
