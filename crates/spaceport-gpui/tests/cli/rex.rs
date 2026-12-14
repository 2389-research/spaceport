// ABOUTME: Refuse invalid or unsupported terminal requests before starting the GUI.
// ABOUTME: Ensure an interactive request cannot silently become a passive observer.
use super::*;

#[test]
fn invalid_interactive_request_fails_before_opening_a_window() {
    warm_up();
    let root = std::env::temp_dir().join(format!("rex-launch-{}", std::process::id()));
    assert!(!root.exists());
    let mut command = Command::new(env!("CARGO_BIN_EXE_spaceport"));
    command.env_clear();
    // The all-feature CLI needs the pinned Sparkle framework before it can parse arguments.
    if let Some(framework) = std::env::var_os("DYLD_FRAMEWORK_PATH") {
        command.env("DYLD_FRAMEWORK_PATH", framework);
    }
    let child = command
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
