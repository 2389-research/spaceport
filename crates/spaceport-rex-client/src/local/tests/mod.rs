// ABOUTME: Verify local Rex peers and ensure activation sockets never receive a connection.
// ABOUTME: Exercise real Unix listeners and an optional private Rex fixture.
use super::*;
use std::os::fd::AsRawFd;

#[test]
fn bind_local_pin_to_effective_credentials_and_exact_path() -> Result<()> {
    let path = Path::new("/private/tmp/rex test.sock");
    let body = serde_json::json!({
        "account":"fixture","endpoint":"unix:///private/tmp/rex%20test.sock",
        "host_id":"host","instance_id":"instance","api_revision":31,"rex_version":"1.0.1",
        "principal":{"kind":"peer","transport":"unix","uid":Uid::effective().as_raw(),
                     "gid":Gid::effective().as_raw()}
    });
    let mut pin = Pin::decode(body.to_string().as_bytes())?;
    verify(&pin, path)?;
    assert!(verify(&pin, Path::new("/private/tmp/not-the-same.sock")).is_err());
    pin.principal.uid = Some(Uid::effective().as_raw().wrapping_add(1));
    assert!(verify(&pin, path).is_err());
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn reject_launchd_and_ambiguous_listener_before_dial() {
    let owner = format!("p2266\ncrex\nu{}\nf9\nf13\n", Uid::effective());
    assert_eq!(mac_listener(&owner), Some(2266));
    for invalid in [
        owner.replace("crex", "claunchd"),
        owner.repeat(2),
        owner.replace("p2266", "p1"),
        owner.replace("crex", "crex-other"),
        owner.replace("f9", "junk"),
    ] {
        assert_eq!(mac_listener(&invalid), None);
    }
}

#[test]
fn reject_systemd_and_duplicate_socket_owners() {
    let path = "/run/user/123/rex/server.sock";
    let line = format!("u_str LISTEN 0 4096 {path} 555 * 0 users:((\"rex\",pid=92,fd=7))\n");
    assert_eq!(linux_listener(line.as_bytes(), path), Some(92));
    let spaced = "/run/user/123/rex server.sock";
    let mut rows = b"u_str LISTEN 0 4096 /tmp/\xff 555 * 0\n".to_vec();
    rows.extend_from_slice(line.replace(path, spaced).as_bytes());
    assert_eq!(linux_listener(&rows, spaced), Some(92));
    for invalid in [
        line.replace("\"rex\"", "\"systemd\""),
        line.replace("fd=7", "fd=7),(\"systemd\",pid=2,fd=4"),
        line.repeat(2),
        line.replace(path, "/run/wrong.sock"),
    ] {
        assert_eq!(linux_listener(invalid.as_bytes(), path), None);
    }
}

#[test]
#[ignore = "requires the isolated Rex server from probe-rex-macos.sh"]
fn live_local_dialer_accepts_two_channels() -> Result<()> {
    let root = std::env::var_os("SPACEPORT_REX_FIXTURE").ok_or(Error::Untrusted)?;
    let root = Path::new(&root).canonicalize()?;
    assert_eq!(root.parent(), Some(Path::new("/private/tmp")));
    assert!(
        root.file_name()
            .is_some_and(|f| f.to_string_lossy().starts_with("rx."))
    );
    let path = root.join("fixture.sock");
    let reserved = root.join("activation.sock");
    let listener = std::os::unix::net::UnixListener::bind(&reserved)?;
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&reserved, fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    assert!(connect(&reserved).is_err());
    assert!(matches!(listener.accept(), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock));
    let pin = fs::read(root.join("identity.json"))?;
    verify(&Pin::decode(&pin)?, &path)?;
    let observer = connect(&path)?;
    let screens = connect(&path)?;
    assert_ne!(observer.as_raw_fd(), screens.as_raw_fd());
    Ok(())
}
