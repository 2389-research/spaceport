use super::*;
use std::os::unix::{
    fs::{PermissionsExt as _, symlink},
    net::UnixDatagram,
};

#[test]
fn only_the_user_can_reach_the_socket() {
    let address = address();
    let _server = Server::bind(&address.path).unwrap();
    let mode = std::fs::metadata(&address.path)
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn a_stale_socket_is_replaced() {
    let address = address();
    // A socket file nobody listens on, as a crashed app leaves behind. A
    // datagram socket leaves the same stale file and never answers a stream
    // connection, so no other test's forked child can hold the address open
    // while this one binds it.
    drop(UnixDatagram::bind(&address.path).unwrap());
    Server::bind(&address.path).unwrap();
}

#[test]
fn a_regular_file_at_the_socket_path_is_not_deleted_on_bind() {
    let address = address();
    std::fs::write(&address.path, b"keep-me").unwrap();
    let error = Server::bind(&address.path).err().unwrap();
    assert!(
        matches!(&error, crate::Error::Io(source) if source.kind() == io::ErrorKind::AddrInUse),
        "{error:?}"
    );
    assert_eq!(std::fs::read(&address.path).unwrap(), b"keep-me");
}

#[test]
fn a_symlink_at_the_socket_path_is_not_deleted_on_bind() {
    let address = address();
    let target = address.path.with_extension("target");
    std::fs::write(&target, b"victim").unwrap();
    symlink(&target, &address.path).unwrap();
    let error = Server::bind(&address.path).err().unwrap();
    assert!(
        matches!(&error, crate::Error::Io(source) if source.kind() == io::ErrorKind::AddrInUse),
        "{error:?}"
    );
    assert!(
        std::fs::symlink_metadata(&address.path)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(std::fs::read(&target).unwrap(), b"victim");
}

#[test]
fn a_user_owned_symlink_parent_directory_is_allowed_and_unsafe_symlinks_are_refused() {
    let address = address();
    let real = address.path.with_extension("real");
    std::fs::create_dir(&real).unwrap();
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o755)).unwrap();
    let link = address.path.with_extension("link");
    symlink(&real, &link).unwrap();
    let socket = link.join("control.sock");
    let server = Server::bind(&socket).unwrap();
    assert_eq!(
        std::fs::metadata(&real).unwrap().permissions().mode() & 0o777,
        0o700
    );
    server.lease().release();

    // A symlink owned by another user is refused.
    let uid = nix::unistd::geteuid().as_raw();
    let foreign = transport::verify_private_dir(&link, uid.wrapping_add(1)).unwrap_err();
    assert_eq!(foreign.kind(), io::ErrorKind::PermissionDenied);

    // A symlink to a regular file is refused.
    let file = address.path.with_extension("file");
    std::fs::write(&file, b"not-a-dir").unwrap();
    let file_link = address.path.with_extension("file-link");
    symlink(&file, &file_link).unwrap();
    let error = Server::bind(&file_link.join("control.sock")).err().unwrap();
    assert!(
        matches!(
            &error,
            crate::Error::Io(source) if source.kind() == io::ErrorKind::PermissionDenied
        ),
        "{error:?}"
    );

    // A dangling symlink is refused without creating its target.
    let missing = address.path.with_extension("missing");
    let dangling = address.path.with_extension("dangling");
    symlink(&missing, &dangling).unwrap();
    let error = Server::bind(&dangling.join("control.sock")).err().unwrap();
    assert!(
        matches!(
            &error,
            crate::Error::Io(source) if source.kind() == io::ErrorKind::PermissionDenied
        ),
        "{error:?}"
    );
    assert!(!missing.exists());
}

#[test]
fn lease_release_only_removes_the_bound_socket() {
    let address = address();
    let server = Server::bind(&address.path).unwrap();
    let lease = server.lease();
    assert!(address.path.exists());
    lease.release();
    assert!(!address.path.exists());

    // A replacement socket at the same path has a different inode, so the old
    // lease must leave it alone.
    let replacement = Server::bind(&address.path).unwrap();
    lease.release();
    assert!(address.path.exists());
    replacement.lease().release();
    assert!(!address.path.exists());

    // A regular file at the path is never removed by release or lease.
    std::fs::write(&address.path, b"do-not-delete").unwrap();
    lease.release();
    release(&address.path);
    assert_eq!(std::fs::read(&address.path).unwrap(), b"do-not-delete");
}

#[test]
fn peer_credentials_accept_same_uid_and_reject_mismatched_uid() {
    let address = address();
    let listener = transport::Listener::bind(&address.path).unwrap();
    let _client = transport::connect(&address.path, IO_TIMEOUT, IO_TIMEOUT).unwrap();
    let _accepted = listener.accept().unwrap();

    let uid = nix::unistd::geteuid().as_raw();
    assert!(transport::check_peer_uid(uid, uid).is_ok());
    let mismatch = transport::check_peer_uid(uid.wrapping_add(1), uid).unwrap_err();
    assert_eq!(mismatch.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn a_silent_unix_peer_times_out_at_the_read_deadline() {
    let (_address, server, _client) = pair();
    let error = read_line_with_timeout(&server, Duration::from_millis(20)).unwrap_err();
    assert!(
        matches!(&error, crate::Error::Io(source) if source.kind() == io::ErrorKind::TimedOut),
        "{error:?}"
    );
}

#[test]
fn buffered_line_is_read_after_unix_peer_closes() {
    let (_address, server, client) = pair();
    (&client).write_all(b"{\"ok\":true}\n").unwrap();
    (&client).flush().unwrap();
    drop(client);
    let line = read_line_with_timeout(&server, Duration::from_secs(1)).unwrap();
    assert_eq!(line, b"{\"ok\":true}");
}

#[test]
fn a_path_over_the_socket_address_limit_names_the_limit() {
    let dir = tempfile::tempdir().unwrap();
    let mut root = dir.path().to_owned();
    while root.as_os_str().len() <= spaceport_client::private_endpoint::SOCKET_PATH_LIMIT {
        root.push("long-component");
    }
    let path = root.join("control.sock");
    let error = Server::bind(&path).err().unwrap();
    assert_eq!(
        error.to_string(),
        format!(
            "the socket path is {} bytes; Unix socket addresses hold at most {} bytes including the trailing NUL",
            path.as_os_str().len(),
            spaceport_client::private_endpoint::SOCKET_PATH_LIMIT
        )
    );
}
