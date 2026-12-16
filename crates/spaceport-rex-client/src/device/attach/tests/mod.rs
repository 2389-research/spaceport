// ABOUTME: Exercise cancellation after discovery with live local control and data sockets.
// ABOUTME: Check that eviction interrupts a stalled handshake even while the worker owns the guard.
use super::*;
use std::{io::Read, os::unix::net::UnixStream, sync::Arc};

#[test]
fn eviction_interrupts_terminal_setup() -> Result<()> {
    let owner = Arc::new(());
    let pending = Arc::downgrade(&owner);
    let (control, mut peer) = UnixStream::pair()?;
    let (data, mut data_peer) = UnixStream::pair()?;
    let fail = Some(Duration::from_secs(2));
    peer.set_read_timeout(fail)?;
    data_peer.set_read_timeout(fail)?;
    let observer = Channel::from(control);
    let screens = Channel::from(data);
    let guard = ssh::Guard::own(
        [observer.stop_handle()?, screens.stop_handle()?],
        pending.clone(),
        Instant::now() + Duration::from_secs(45),
    )?;
    let pin = serde_json::to_vec(&serde_json::json!({
        "account":"fixture", "endpoint":"unix:///run/user/501/rex/server.sock", "rex_version":"1.0.1",
        "api_revision":31, "host_id":"host", "instance_id":"instance",
        "principal":{"kind":"peer","transport":"unix","uid":501,"gid":20}
    }))?;
    let expected = Pin::decode(&pin)?;
    let pair = Connection {
        guard,
        observer,
        screens,
        pin,
    };
    let worker = std::thread::spawn(move || pair.attach(&expected, "s", "b", pending).is_err());
    let mut header = [0; 1024];
    assert!(peer.read(&mut header)? > 0);
    drop(owner);
    let closed = data_peer.read(&mut header);
    drop(peer);
    assert!(matches!(worker.join(), Ok(true)));
    assert_eq!(closed?, 0);
    Ok(())
}
