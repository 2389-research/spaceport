// ABOUTME: Check login binding and child ownership without contacting a saved host.
// ABOUTME: Use local socket pairs and a real echo process for the duplex handoff.
use super::*;
use std::io::Write;

#[test]
fn explicit_host_or_user_host_only() {
    assert!(valid_target("dev-01.example.test"));
    assert!(valid_target("alpha@dev_box"));
    for target in [
        "",
        "-V",
        "a b",
        "a\n",
        "a@-x",
        "a@@b",
        "a@",
        "@b",
        "a;id",
        "a/b",
        "ssh://example.test",
        "a:pass@host",
        &"a".repeat(1025),
    ] {
        assert!(!valid_target(target));
        assert!(matches!(
            connect_pending(target, Weak::new()),
            Err(Error::InvalidTarget)
        ));
    }
}

fn frame(login: &str, uid: &str, gid: &str, endpoint: &str) -> Vec<u8> {
    let pin = serde_json::json!({
        "account":"fixture", "endpoint":endpoint, "rex_version":"1.0.1",
        "api_revision":31, "host_id":"host", "instance_id":"instance",
        "principal":{"kind":"peer","transport":"unix","uid":501,"gid":20}
    });
    let body = format!("{login}\n{uid}\n{gid}\n{pin}");
    format!("{:08}{body}", body.len()).into_bytes()
}

#[test]
fn bind_account_ids_and_socket_to_the_authenticated_login() {
    let endpoint = "unix:///run/user/501/rex/server.sock";
    let read = |bytes: &[u8]| {
        let (mut writer, mut reader) = UnixStream::pair().unwrap();
        writer.write_all(bytes).unwrap();
        writer.shutdown(std::net::Shutdown::Write).unwrap();
        read_pin(&mut reader, Instant::now() + SETUP_TIMEOUT)
    };
    read(&frame("fixture", "501", "20", endpoint)).unwrap();
    for invalid in [
        frame("other", "501", "20", endpoint),
        frame("fixture", "503", "20", endpoint),
        frame("fixture", "501", "21", endpoint),
        frame("fixture", "501", "20", "unix:///tmp/other.sock"),
        b"99999999".to_vec(),
        b"garbage!".to_vec(),
        b"00000012short".to_vec(),
        b"00000000".to_vec(),
    ] {
        assert!(read(&invalid).is_err());
    }
}

#[test]
fn dropping_guard_closes_both_live_ssh_streams() {
    let pending = Arc::new(());
    let (guard, mut streams) = under_setup(&pending, Instant::now() + AUTH_TIMEOUT);
    guard.activate().unwrap();
    drop(pending);
    for stream in &mut streams {
        stream.write_all(b"hello").unwrap();
        let mut bytes = [0; 5];
        stream.read_exact(&mut bytes).unwrap();
        assert_eq!(&bytes, b"hello");
    }
    drop(guard);
    expect_closed(streams);
}

#[test]
fn reject_non_decimal_frame_prefixes() {
    let (mut writer, mut reader) = UnixStream::pair().unwrap();
    let mut header = frame("fixture", "501", "20", &endpoint(501));
    header[0] = b'+';
    writer.write_all(&header).unwrap();
    assert!(matches!(
        read_pin(&mut reader, Instant::now() + SETUP_TIMEOUT),
        Err(Error::Identity)
    ));
}

#[test]
fn expired_setup_never_reads_available_bytes() {
    let (mut writer, mut reader) = UnixStream::pair().unwrap();
    writer.write_all(b"X").unwrap();
    let deadline = Instant::now() - Duration::from_secs(1);
    assert_eq!(
        read_exact(&mut reader, &mut [0; 1], deadline)
            .unwrap_err()
            .kind(),
        io::ErrorKind::TimedOut
    );
    let mut untouched = [0; 1];
    reader.set_read_timeout(Some(IO_TIMEOUT)).unwrap();
    reader.read_exact(&mut untouched).unwrap();
    assert_eq!(untouched[0], b'X');
}

#[test]
fn reject_a_restart_between_independently_verified_channels() {
    let (mut a, mut observer) = UnixStream::pair().unwrap();
    let (mut b, mut screens) = UnixStream::pair().unwrap();
    let first = frame("fixture", "501", "20", &endpoint(501));
    let second = String::from_utf8(first.clone())
        .unwrap()
        .replace("\"instance\"", "\"replaced\"");
    assert_eq!(first.len(), second.len());
    a.write_all(&first).unwrap();
    b.write_all(second.as_bytes()).unwrap();
    assert!(matches!(
        read_pair(&mut observer, &mut screens, Instant::now() + SETUP_TIMEOUT),
        Err(Error::Identity)
    ));
}

fn under_setup(pending: &Arc<()>, deadline: Instant) -> (Guard, [UnixStream; 2]) {
    let echo = || {
        let (stream, process) = spawn(spaceport_client::new_command("/bin/cat")).unwrap();
        stream.set_read_timeout(Some(IO_TIMEOUT)).unwrap();
        (stream, process)
    };
    let (first, a) = echo();
    let (second, b) = echo();
    let guard = Guard::own([a, b], Arc::downgrade(pending), deadline).unwrap();
    (guard, [first, second])
}

/// Waits for a cancelled channel's peer to close. The watchdog's kill
/// delivers SIGCHLD to the process while this read is blocked, so a plain
/// read can come back Interrupted: that is a signal, not a failed closure.
fn expect_eof(stream: &mut impl Read) {
    let mut byte = [0; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => return,
            Ok(n) => panic!("cancelled channel wrote {n} byte(s) instead of closing"),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => panic!("cancelled channel did not close: {error}"),
        }
    }
}

fn expect_closed(mut streams: [UnixStream; 2]) {
    for stream in &mut streams {
        expect_eof(stream);
    }
}

#[test]
fn a_cancelled_channel_reads_through_an_interrupted_read() {
    struct Signals(std::collections::VecDeque<io::Result<usize>>);
    impl Read for Signals {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            self.0.pop_front().unwrap_or(Ok(0))
        }
    }
    let mut stream = Signals(std::collections::VecDeque::from([
        Err(io::Error::from(io::ErrorKind::Interrupted)),
        Err(io::Error::from(io::ErrorKind::Interrupted)),
    ]));
    expect_eof(&mut stream);
}

#[test]
fn cancelled_setup_unblocks_initial_reads_and_refuses_activation() {
    let pending = Arc::new(());
    let (guard, streams) = under_setup(&pending, Instant::now() + AUTH_TIMEOUT);
    drop(pending);
    expect_closed(streams);
    assert!(matches!(guard.activate(), Err(Error::SetupEnded)));
}

#[test]
fn expired_setup_cancels_both_channels_even_with_a_live_owner() {
    let pending = Arc::new(());
    let (guard, streams) = under_setup(&pending, Instant::now() - Duration::from_secs(1));
    assert!(matches!(guard.activate(), Err(Error::SetupEnded)));
    expect_closed(streams);
}

#[test]
fn refuse_cancelled_request_before_ssh_launch() {
    assert!(matches!(
        connect_pending("fixture.invalid", Weak::new()),
        Err(Error::SetupEnded)
    ));
}
