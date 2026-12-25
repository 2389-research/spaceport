// ABOUTME: Check the exact session and terminal Rex creates for a new workspace.
// ABOUTME: Reject ambiguous receipts and test cancellation on the disposable Mac server.
use super::*;
use std::os::unix::net::UnixStream;

fn receipt(session: &str, blocks: Value) -> Result<CreatedSession> {
    let body = json!({"session_id": session, "initial_windows": [{"block_ids": blocks}]});
    Reply {
        body: serde_json::value::to_raw_value(&body)?,
        seq: 0,
    }
    .created_session()
}

#[test]
fn require_exactly_one_valid_terminal() -> Result<()> {
    let created = receipt("s", json!(["b"]))?;
    assert_eq!(
        (created.session_id.as_str(), created.block_id.as_str()),
        ("s", "b")
    );
    for blocks in [json!([]), json!(["b", "c"]), json!([""]), json!(["a\nb"])] {
        assert!(receipt("s", blocks).is_err());
    }
    assert!(receipt(" ", json!(["b"])).is_err());
    Ok(())
}

#[test]
fn reject_invalid_labels_before_opening_control() -> Result<()> {
    for label in ["name\n".to_owned(), "a".repeat(129)] {
        let (stream, peer) = UnixStream::pair()?;
        drop(peer);
        assert!(matches!(
            create_session(stream, b"", Some(&label), Some("key"), || false),
            Err(crate::Error::Control(Error::Invalid))
        ));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires an empty, isolated probe-rex-macos.sh server"]
fn creates_only_the_requested_shells() -> Result<()> {
    use std::{fs, path::Path};

    let root = std::env::var_os("SPACEPORT_REX_FIXTURE").ok_or(Error::Invalid)?;
    let root = Path::new(&root).canonicalize()?;
    assert_eq!(root.parent(), Some(Path::new("/private/tmp")));
    assert!(
        root.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("rx."))
    );
    let socket = root.join("fixture.sock");
    let pin = fs::read(root.join("identity.json"))?;
    assert_eq!(
        Pin::decode(&pin)?.endpoint,
        format!("unix://{}", socket.display())
    );
    let connect = || UnixStream::connect(&socket);
    let stream = connect()?;
    let timeout = Some(Duration::from_secs(4));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    let mut observer = Control::open(stream)?;
    let mut roster = observer.authenticate(&pin)?;
    observer.refresh(&mut roster, true)?;
    assert!(roster.sessions.is_empty());

    let mut stale: Value = serde_json::from_slice(&pin)?;
    stale["instance_id"] = json!("different");
    assert!(matches!(
        create_session(
            connect()?,
            stale.to_string().as_bytes(),
            None,
            Some("key"),
            || false
        ),
        Err(crate::Error::Identity)
    ));
    assert!(matches!(
        create_session(connect()?, &pin, None, Some("key"), || true),
        Err(crate::Error::Control(Error::Cancelled))
    ));
    let name = "é".repeat(128);
    for (count, label) in [None, Some(name.as_str())].into_iter().enumerate() {
        let created = create_session(
            connect()?,
            &pin,
            label,
            Some(&format!("key {count}")),
            || false,
        )?;
        observer.refresh(&mut roster, false)?;
        assert_eq!(roster.sessions.len(), count + 1);
        let session = roster
            .sessions
            .iter()
            .find(|s| s.session_id == created.session_id)
            .ok_or(Error::Invalid)?;
        assert_eq!(session.member_count, 0);
        assert!(
            !session.label.is_empty() && label.is_none_or(|expected| session.label == expected)
        );
        let [block] = session.blocks.as_slice() else {
            return Err(Error::Invalid.into());
        };
        assert!(
            block.block_id == created.block_id
                && block.status.is_some()
                && block.placement.is_some()
        );
    }
    Ok(())
}

#[test]
fn creation_distinguishes_refusal_and_lost_receipt() -> Result<()> {
    use tungstenite::protocol::Role;
    for response in [
        Some(json!({"type":"response","id":"1","seq":0,"error":{"code":"refused","status":403}})),
        Some(json!({"type":"response","id":"1","seq":0,"payload":{}})),
        None,
    ] {
        let refused = response.as_ref().is_some_and(|v| v.get("error").is_some());
        let (stream, peer) = UnixStream::pair()?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        peer.set_read_timeout(Some(Duration::from_secs(2)))?;
        let server = std::thread::spawn(move || -> Result<()> {
            let mut peer = WebSocket::from_raw_socket(peer, Role::Server, None);
            let sent: Value =
                serde_json::from_slice(&peer.read().map_err(Error::from)?.into_data())?;
            assert_eq!(sent["method"], "session.create");
            if let Some(response) = response {
                peer.send(Message::text(response.to_string()))
                    .map_err(Error::from)?;
            }
            Ok(())
        });
        let mut client = Control {
            idle: 0,
            inbox: Default::default(),
            limit: MAX_ROSTER_BYTES,
            request: 0,
            socket: WebSocket::from_raw_socket(stream, Role::Client, None),
            now: Arc::new(Instant::now),
        };
        let outcome = super::super::session::submit(&mut client, json!({}));
        server.join().map_err(|_| Error::Invalid)??;
        assert_eq!(client.request, 1);
        if refused {
            assert!(matches!(outcome, Err(crate::Error::Control(Error::Denied))));
        } else {
            let Err(error) = outcome else {
                panic!("accepted missing receipt")
            };
            assert!(matches!(
                error,
                crate::Error::Control(Error::CreationUnknown(_))
            ));
        }
    }
    Ok(())
}
