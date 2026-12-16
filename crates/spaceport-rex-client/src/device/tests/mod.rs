// ABOUTME: Check explicit device addresses and real, metadata-only connection handshakes.
// ABOUTME: Keep device verification separate from session access.
use super::*;
use crate::control::Pin;
use std::sync::Arc;

#[test]
fn cancelling_the_form_interrupts_discovery() -> Result<()> {
    use std::{io::Read, os::unix::net::UnixStream};
    let (client, mut server) = UnixStream::pair()?;
    server.set_read_timeout(Some(Duration::from_secs(2)))?;
    let owner = Arc::new(());
    let pending = Arc::downgrade(&owner);
    let worker = std::thread::spawn(move || {
        discover(
            client.into(),
            "local://",
            pending,
            Instant::now() + Duration::from_secs(45),
        )
    });
    let mut request = [0; 1024];
    assert!(server.read(&mut request)? > 0);
    drop(owner);
    let mut rest = Vec::new();
    server.read_to_end(&mut rest)?;
    assert!(matches!(worker.join(), Ok(Err(_))));
    Ok(())
}

#[test]
fn address_never_falls_back_to_another_transport() {
    assert_eq!(address("local"), "local://");
    assert_eq!(
        address("https://Studio.example.ts.net/"),
        "https://studio.example.ts.net"
    );
    assert_eq!(address("SSHalias"), "SSHalias");
    assert_eq!(Target::parse("local"), Some(Target::Ssh("local")));
    for input in [
        "alex@lab",
        "studio-rex",
        "local://",
        "unix:///private/tmp/rex.sock",
        "https://studio.example.ts.net",
    ] {
        assert!(Target::parse(input).is_some(), "{input}");
    }
    for input in [
        "-V",
        "unix://relative",
        "unix:///tmp/../socket",
        "http://studio.example.ts.net",
        "https://example.com",
        "https://a.example.ts.net/path",
        "https://a.example.ts.net:443@evil.org",
        "ssh://bad",
        "local://arbitrary",
    ] {
        assert!(Target::parse(input).is_none(), "{input}");
    }
}

#[test]
#[ignore = "requires explicit permission to verify a Rex server without subscribing to any sessions"]
fn verify_identity_only() -> Result<()> {
    let target = std::env::var("SPACEPORT_REX_IDENTITY_TARGET").map_err(|_| Error::Identity)?;
    let owner = Arc::new(());
    let pair = connect_pending(&target, Arc::downgrade(&owner))?;
    for stream in [pair.observer, pair.screens] {
        let endpoint = Pin::decode(&pair.pin)?.endpoint;
        let mut client = Control::open_at(stream, &endpoint)?;
        client.authenticate(&pair.pin)?;
    }
    pair.guard.activate()?;
    Ok(())
}

mod opening;
