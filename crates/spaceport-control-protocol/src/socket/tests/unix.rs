use super::*;
use std::os::unix::{fs::PermissionsExt as _, net::UnixDatagram};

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
