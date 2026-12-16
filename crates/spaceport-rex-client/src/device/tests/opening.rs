// ABOUTME: Check cancellation before a Rex control channel exists.
// ABOUTME: Use real helper pipes and loopback sockets without touching a running server.
use super::*;
use std::{net::TcpListener, process::Stdio, sync::mpsc};

const LIMIT: Duration = Duration::from_secs(2);

fn setup() -> (Arc<()>, Opening) {
    let owner = Arc::new(());
    let opening = Opening::new(Arc::downgrade(&owner));
    (owner, opening)
}

#[test]
fn cancelling_while_lookup_blocks_releases_the_caller() {
    let (owner, opening) = setup();
    let (started, ready) = mpsc::channel();
    let (resume, blocked) = mpsc::channel::<()>();
    let (done, result) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let answer = opening.lookup(move || {
            let _ = started.send(());
            let _ = blocked.recv();
            Ok(())
        });
        let _ = done.send(answer);
    });
    assert!(ready.recv_timeout(LIMIT).is_ok());
    drop(owner);
    let answer = result.recv_timeout(LIMIT);
    drop(resume);
    assert!(worker.join().is_ok());
    assert!(matches!(answer, Ok(Err(Error::Disconnected))));
}

#[test]
fn a_stalled_listener_helper_gets_reaped_on_cancel() -> Result<()> {
    let (owner, opening) = setup();
    let mut child = spaceport_client::new_command("/bin/cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let input = child.stdin.take();
    let (done, result) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let answer = opening.inspect(&mut child);
        let reaped = matches!(child.try_wait(), Ok(Some(_)));
        let _ = done.send((answer, reaped));
        let _ = child.wait();
    });
    drop(owner);
    let answer = result.recv_timeout(LIMIT);
    drop(input);
    assert!(worker.join().is_ok());
    assert!(matches!(answer, Ok((Err(Error::Disconnected), true))));
    Ok(())
}

#[test]
fn oversized_listener_output_is_never_trusted_or_left_running() -> Result<()> {
    use std::io::Write;
    let (_owner, opening) = setup();
    let mut child = spaceport_client::new_command("/bin/cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().ok_or(Error::Untrusted)?;
    let writer = std::thread::spawn(move || input.write_all(&vec![0; crate::MAX_ROSTER_BYTES + 1]));
    let answer = opening.inspect(&mut child);
    assert!(matches!(writer.join(), Ok(Ok(()))));
    assert!(matches!(answer, Err(Error::TooLarge)));
    assert!(child.try_wait()?.is_some());
    Ok(())
}

#[test]
fn dial_uses_the_next_address_when_the_first_fails() -> Result<()> {
    let unavailable = std::net::SocketAddr::from((std::net::Ipv6Addr::LOCALHOST, 0));
    let second = TcpListener::bind(("127.0.0.1", 0))?;
    let available = second.local_addr()?;
    let (_owner, opening) = setup();
    let stream = opening.connect_any([unavailable, available].into_iter())?;
    assert_eq!(stream.peer_addr()?, available);
    Ok(())
}

#[test]
fn direct_transport_rejects_addresses_outside_the_tailnet() {
    let (_owner, opening) = setup();
    assert!(matches!(
        Channel::tls("127.0.0.1", &opening),
        Err(Error::Untrusted)
    ));
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_unix_backlog_does_not_wait_for_an_accept() -> Result<()> {
    use socket2::{Domain, SockAddr, Socket, Type};
    let (_owner, opening) = setup();
    let addr = SockAddr::unix(format!("\0spaceport-backlog-{}", std::process::id()))?;
    let listener = Socket::new(Domain::UNIX, Type::STREAM, None)?;
    listener.bind(&addr)?;
    listener.listen(0)?;
    let _queued = opening.dial(&addr)?;
    let (tx, rx) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let _ = tx.send(opening.dial(&addr));
    });
    let answer = rx.recv_timeout(LIMIT);
    drop(listener);
    assert!(worker.join().is_ok());
    assert!(
        matches!(answer, Ok(Err(Error::Stream(e))) if e.kind() == std::io::ErrorKind::WouldBlock)
    );
    Ok(())
}

#[test]
fn deadline_prevents_even_a_ready_address_from_connecting() -> Result<()> {
    let (_owner, mut opening) = setup();
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    opening.deadline = Instant::now();
    assert!(
        opening
            .connect_any([listener.local_addr()?].into_iter())
            .is_err()
    );
    assert!(matches!(listener.accept(), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock));
    Ok(())
}
