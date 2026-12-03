use super::*;
use std::os::unix::fs::PermissionsExt as _;

fn mode(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// Only this user may reach a chat's attach socket: its directory is 0700
/// and the socket has no group or other bits.
#[test]
fn the_attach_socket_lives_in_a_directory_only_this_user_reaches() {
    let fixture = server();
    let dir = fixture.address.parent().unwrap();
    assert_eq!(mode(dir), 0o700);
    assert_eq!(mode(&fixture.address) & 0o077, 0);
}

#[test]
fn an_existing_wider_directory_is_narrowed_before_the_socket_binds() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("acp");
    std::fs::create_dir(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let address = spaceport_chat_protocol::endpoint_path(&dir, &EndpointId::random());
    let (inputs, _receiver) = bounded(16);
    let _server = Server::listen(&address, inputs).unwrap();
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&address) & 0o077, 0);
}
