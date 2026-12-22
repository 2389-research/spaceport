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

/// The addresses a saved direct device can hold: the tailnet HTTPS origin
/// `address` writes.
fn direct_addresses() -> Vec<&'static str> {
    vec![
        "https://studio.example.ts.net",
        "https://a.example.ts.net",
        "https://lab-1.s2.ts.net",
        "https://a.b.c.ts.net",
    ]
}

#[test]
fn a_direct_device_builds_only_the_tls_channel() {
    for address in direct_addresses() {
        let Some(host) = address.strip_prefix("https://") else {
            panic!("{address} is no https origin");
        };
        let Some(target) = Target::parse(address) else {
            panic!("{address} did not parse");
        };
        assert_eq!(target, Target::Tailscale(host), "{address}");
        assert!(
            !matches!(target, Target::Ssh(_) | Target::Local(_)),
            "{address} is no SSH alias or local socket"
        );
        // The channel it builds is the TLS one, handed the host the address
        // named: no local socket and no SSH forward is constructed for it.
        let owner = Arc::new(());
        let opening = Opening::new(Arc::downgrade(&owner));
        let seen = std::cell::RefCell::new(None);
        let built = open_channel(target, None, &opening, |host, _| {
            *seen.borrow_mut() = Some(host.to_owned());
            let (client, _server) = std::os::unix::net::UnixStream::pair()?;
            Ok(client.into())
        });
        assert!(built.is_ok(), "{address}");
        assert_eq!(
            seen.into_inner().as_deref(),
            Some(host),
            "{address} built the TLS channel for its host"
        );
    }
}

#[test]
fn a_host_only_endpoint_never_builds_a_local_or_ssh_channel() {
    // A host with a path, another scheme, another domain or a name without a
    // label before `.ts.net` is refused, never read as an SSH alias or a
    // local socket. A tailnet name that answered an address off the tailnet
    // parses as a direct target and is refused at dial time instead
    // (`opening::direct_transport_rejects_addresses_outside_the_tailnet`).
    for input in [
        "https://studio.example.ts.net/path",
        "http://studio.example.ts.net",
        "https://example.com",
        "https://studio.example.ts.net:443",
        "https://studio.ts.net",
    ] {
        let target = Target::parse(input);
        assert!(
            !matches!(target, Some(Target::Ssh(_) | Target::Local(_))),
            "{input}: {target:?}"
        );
    }
    assert!(matches!(
        Target::parse("https://10.0.0.1.ts.net"),
        Some(Target::Tailscale(_))
    ));
    // An SSH alias builds no channel here: its one channel is its SSH
    // forward, so a TLS stream is never constructed for it.
    let owner = Arc::new(());
    let opening = Opening::new(Arc::downgrade(&owner));
    let called = std::cell::Cell::new(false);
    let refused = open_channel(Target::Ssh("lab"), None, &opening, |_, _| {
        called.set(true);
        Err(Error::Untrusted)
    });
    assert!(matches!(refused, Err(Error::Untrusted)));
    assert!(!called.get(), "an SSH alias builds no TLS channel");
    // A local target with no path has no TLS stream to fall back to either.
    let refused = open_channel(Target::Local(None), None, &opening, |_, _| {
        called.set(true);
        Err(Error::Untrusted)
    });
    assert!(matches!(refused, Err(Error::Untrusted)));
    assert!(!called.get(), "a local target builds no TLS channel");
}

#[test]
fn a_pin_over_an_https_endpoint_needs_the_tailscale_transport() -> Result<()> {
    let pin = |principal: serde_json::Value| {
        serde_json::to_vec(&serde_json::json!({
            "account": "guest", "api_revision": 31,
            "endpoint": "https://studio.example.ts.net",
            "host_id": "host", "instance_id": "i", "rex_version": "1.0.1",
            "principal": principal
        }))
    };
    for principal in [
        serde_json::json!({"kind": "tailscale", "transport": "unix", "user_id": "u1"}),
        serde_json::json!({"kind": "tailscale", "transport": "ssh", "user_id": "u1"}),
        serde_json::json!({"kind": "peer", "transport": "unix", "uid": 501, "gid": 20}),
        serde_json::json!({"kind": "peer", "transport": "ssh", "uid": 501, "gid": 20}),
    ] {
        let bytes = pin(principal.clone())?;
        assert!(
            matches!(Pin::decode(&bytes), Err(Error::Untrusted)),
            "{principal}"
        );
    }
    let tailscale = pin(serde_json::json!({
        "kind": "tailscale", "transport": "tailscale", "user_id": "u1"
    }))?;
    assert!(Pin::decode(&tailscale).is_ok());
    Ok(())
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
