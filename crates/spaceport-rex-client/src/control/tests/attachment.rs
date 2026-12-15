// ABOUTME: Check exact target identity, single-use tickets and terminal framing.
// ABOUTME: Reject a competing viewer or owner before applying user commands.
use super::super::attachment::{check_members, check_owner, hello, nonce};
use super::*;

#[test]
fn discarded_events_are_bounded_per_reply() -> Result<()> {
    let mut inbox = Inbox::default();
    inbox.discard_observations();
    let event = |seq| json!({"type":"event","seq":seq,"payload":{"type":"status"}}).to_string();
    for seq in 1..=1024 {
        inbox.receive(&event(seq), "1")?;
    }
    inbox.receive(
        r#"{"type":"response","seq":1024,"id":"1","payload":{}}"#,
        "1",
    )?;
    for seq in 1025..=2048 {
        inbox.receive(&event(seq), "2")?;
    }
    assert!(matches!(
        inbox.receive(&event(2049), "2"),
        Err(Error::Backlog)
    ));
    let mut inbox = Inbox::default();
    inbox.discard_observations();
    let event = |seq| {
        json!({"type":"event","seq":seq,"payload":{"type":"status","data":"x".repeat(MAX_ROSTER_BYTES / 2)}}).to_string()
    };
    inbox.receive(&event(1), "1")?;
    assert!(matches!(inbox.receive(&event(2), "1"), Err(Error::Backlog)));
    Ok(())
}

#[test]
fn admission_requires_only_this_client_and_the_exact_block() {
    for members in [
        json!({"clients":[]}),
        json!({"clients":[{"client_id":"other"}]}),
        json!({"clients":[{"client_id":"ours"},{"client_id":"other"}]}),
    ] {
        assert!(check_members(&members, "ours").is_err());
    }
    assert!(check_members(&json!({"clients":[{"client_id":"ours"}]}), "ours").is_ok());
    for (block, owner) in [("sibling", "ours"), ("target", "other")] {
        let reply = json!({"blocks":[{"block_id":block,"owner":owner}]});
        assert!(check_owner(&reply, "target", "ours").is_err());
    }
    let reply = json!({"blocks":[{"block_id":"target","owner":"ours"}]});
    assert!(check_owner(&reply, "target", "ours").is_ok());
}

#[test]
fn require_sixteen_ticket_bytes_and_a_nonzero_nonce() -> Result<()> {
    assert!(hello("").is_err());
    assert!(hello("AAA").is_err());
    let packet = hello("AAAAAAAAAAAAAAAAAAAAAA")?;
    assert_eq!(packet.len(), 17);
    assert_eq!(packet[0], 1);
    let mut welcome = [0; 32];
    welcome[0] = 0x81;
    assert!(nonce(&welcome).is_err());
    welcome[25] = 1;
    assert_eq!(nonce(&welcome)?, 256);
    assert!(nonce(&welcome[..31]).is_err());
    welcome[18] = 1;
    assert!(nonce(&welcome).is_err());
    assert!(nonce(&[0x82, 1]).is_err());
    Ok(())
}
