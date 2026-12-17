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
