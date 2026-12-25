// ABOUTME: Refuse invalid or unsupported terminal requests before starting the GUI.
// ABOUTME: Ensure an interactive request cannot silently become a passive observer.
use super::*;

#[test]
fn invalid_interactive_request_fails_before_opening_a_window() {
    let root = std::env::temp_dir().join(format!("rex-launch-{}", std::process::id()));
    assert!(!root.exists());
    let child = isolated_cli()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &root)
        .env("CFFIXED_USER_HOME", &root)
        .env("XDG_STATE_HOME", &root)
        .env("XDG_CONFIG_HOME", &root)
        .env("SPACEPORT_REX_TERMINAL", "interactive")
        .arg("--socket")
        .arg(root.join("unbound.sock"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let output = wait(child, &["--socket", "unbound.sock"], COMMAND_LIMIT);
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}: {message}",
        output.status
    );
    let expected = if cfg!(feature = "rex-terminal-preview") {
        "missing Rex pin"
    } else {
        "requires rex-terminal-preview"
    };
    assert!(message.contains(expected), "{message}");
    assert!(!root.exists());
}
