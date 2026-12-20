// ABOUTME: Refuse input when the fixture says another client holds the block.
// ABOUTME: Prove a removed pane never writes to whatever replaced it.
use super::*;

// The fixture answers one membership check with the clients it names, then
// reports that no request followed: a refused pane must not reach a write.
fn members(peer: &mut Socket, clients: Value) -> Result<()> {
    let packet = peer.read().map_err(Error::from)?;
    let request: Value = serde_json::from_slice(&packet.into_data())?;
    assert_eq!(request["method"], "session.list_clients");
    assert_eq!(request["payload"], json!({"session_id":"session:fixture"}));
    let reply = json!({"type":"response","seq":0,"id":request["id"],"payload":{"clients":clients}});
    peer.send(Message::text(reply.to_string()))
        .map_err(Error::from)?;
    Ok(())
}

#[test]
fn removed_pane_refuses_input_instead_of_writing_to_its_replacement() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let server = std::thread::spawn(move || -> Result<()> {
        // Another fixture client takes the block, then the session reports no
        // members at all. Both describe a pane this client no longer holds.
        for clients in [json!([{"client_id":"other"}]), json!([])] {
            members(&mut control, clients)?;
        }
        // The next control frame is the worker closing, not a write to
        // "block:one" or to whatever block replaced it.
        expect_close(&mut control);
        Ok(())
    });
    let held = term.input(&ClientPaneInputEvent::TextCommit("x".into()));
    let gone = term.input(&ClientPaneInputEvent::TextCommit("x".into()));
    drop(term);
    assert!(server.join().is_ok_and(|result| result.is_ok()));
    assert!(matches!(held, Err(crate::Error::Control(Error::Denied))));
    assert!(matches!(gone, Err(crate::Error::Control(Error::Denied))));
    expect_close(&mut data);
    Ok(())
}

#[test]
fn exclusive_resize_refuses_another_owners_grid_without_writing() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let server = std::thread::spawn(move || -> Result<()> {
        for (id, method, payload) in [
            (
                "1",
                "session.list_clients",
                json!({"session_id":"session:fixture"}),
            ),
            (
                "2",
                "com.superlogical.terminal.size",
                json!({"session_id":"session:fixture","block_id":"block:one","args":{}}),
            ),
        ] {
            let packet = control.read().map_err(Error::from)?;
            let request: Value = serde_json::from_slice(&packet.into_data())?;
            assert_eq!(request["id"], id);
            assert_eq!(request["method"], method);
            assert_eq!(request["payload"], payload);
            let reply = if id == "1" {
                json!({"type":"response","seq":0,"id":id,"payload":{"clients":[{"client_id":"local"}]}})
            } else {
                json!({"type":"response","seq":0,"id":id,"payload":{"owner":"other","columns":80,"rows":24}})
            };
            control
                .send(Message::text(reply.to_string()))
                .map_err(Error::from)?;
        }
        expect_close(&mut control);
        Ok(())
    });
    let outcome = term.resize(Size::new(100, 30).map_err(|_| Error::Invalid)?);
    let refusal = outcome
        .as_ref()
        .err()
        .and_then(|error| term.resize_refused(error));
    drop(term);
    assert!(server.join().is_ok_and(|result| result.is_ok()));
    assert!(matches!(outcome, Err(crate::Error::Control(Error::Denied))));
    assert_eq!(refusal, Some(Refusal::Denied));
    expect_close(&mut data);
    Ok(())
}

#[test]
fn a_shared_resize_the_host_denies_keeps_the_pane_typing() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    let server = std::thread::spawn(move || -> Result<()> {
        let packet = control.read().map_err(Error::from)?;
        let request: Value = serde_json::from_slice(&packet.into_data())?;
        assert_eq!(request["method"], "client.action");
        assert_eq!(
            request["payload"]["action"],
            "com.superlogical.terminal.size"
        );
        let reply = json!({
            "type":"response",
            "seq":0,
            "id":request["id"],
            "error":{"code":"refused","status":403}
        });
        control
            .send(Message::text(reply.to_string()))
            .map_err(Error::from)?;
        shared::expect_write(&mut control, "x", json!({"bytes_written":1}))?;
        expect_detach(&mut control)?;
        expect_close(&mut control);
        Ok(())
    });
    let outcome = term.resize(Size::new(100, 30).map_err(|_| Error::Invalid)?);
    let refusal = outcome
        .as_ref()
        .err()
        .and_then(|error| term.resize_refused(error));
    assert!(matches!(outcome, Err(crate::Error::Control(Error::Denied))));
    assert_eq!(refusal, Some(Refusal::Denied));
    term.input(&ClientPaneInputEvent::TextCommit("x".into()))?;
    drop(term);
    assert!(server.join().is_ok_and(|result| result.is_ok()));
    expect_close(&mut data);
    Ok(())
}
