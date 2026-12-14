// ABOUTME: Start an isolated Herdr client beside the Mac probe’s private Rex fixture.
// ABOUTME: Hand the child a connected stream and verify both the fixture verdict and daemon lifetime.
use super::*;

#[test]
#[ignore = "run probe-rex-macos.sh --mixed with an explicit HERDR_TEST_BINARY"]
fn native_rex_workspaces() {
    use std::os::{fd::OwnedFd, unix::net::UnixStream};
    let pin = std::path::PathBuf::from(
        std::env::var_os("SPACEPORT_TEST_REX_PIN").expect("use probe-rex-macos.sh --mixed"),
    );
    let root = pin.parent().unwrap();
    assert_eq!(root.parent(), Some(Path::new("/private/tmp")));
    assert!(
        root.file_name()
            .unwrap()
            .as_encoded_bytes()
            .starts_with(b"rxssh.mixed.")
    );
    assert_eq!(pin, root.join("identity.json"));
    let (mut isolated, status) = launch_gui_live(&daemon_binary(), |gui| {
        let observer = UnixStream::connect(root.join("forward.sock")).unwrap();
        gui.env("SPACEPORT_REX_PREVIEW", &pin)
            .env("SPACEPORT_REX_SCREENS", "1")
            .stdin(OwnedFd::from(observer));
    })
    .expect("mixed GUI timed out");
    let log = fs::read_to_string(isolated.sandbox.dir.join("gui.log")).unwrap();
    assert_gui_success(status, &log);
    assert!(
        log.contains("Rex workspaces PASS:"),
        "mixed GUI skipped its checks"
    );
    assert!(
        isolated
            .daemon
            .as_mut()
            .unwrap()
            .try_wait()
            .unwrap()
            .is_none()
    );
}
