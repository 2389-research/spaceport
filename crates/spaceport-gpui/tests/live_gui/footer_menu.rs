// ABOUTME: Saves the real footer app menu's rows as three review frames.
// ABOUTME: Runs it in a sandbox where nothing binds the Core socket or a daemon.
use super::*;

/// The footer menu frame fixture's environment.
pub(super) fn environment(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> std::path::PathBuf {
    capture_environment(command, sandbox, "HERDR_TEST_FOOTER_MENU_SHOT", baselines)
}

/// The footer menu fixture's capture: its three frames under the panel's name.
pub(super) fn capture(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> Capture {
    let socket = environment(command, sandbox, baselines.clone());
    Capture {
        fixture: "FOOTER MENU",
        frame: "footer-menu-never-connected.png",
        root: baselines,
        socket,
    }
}

#[test]
#[ignore = "requires macOS WindowServer; daemon-free in a disposable sandbox; an absolute HERDR_TEST_BASELINE_CAPTURE directory saves its frames"]
fn native_footer_menu_frames() {
    native_fixture(Fixture::FooterMenuShot);
}

#[test]
fn the_footer_menu_route_leaves_its_core_socket_inside_the_sandbox_unbound() {
    use std::{collections::BTreeMap, ffi::OsStr};

    let sandbox = Sandbox::new();
    let mut command = gui_command(&sandbox, |_| None);
    let socket = environment(&mut command, &sandbox, None);
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[OsStr::new("HERDR_TEST_FOOTER_MENU_SHOT")],
        Some(OsStr::new("1"))
    );
    assert_eq!(env[OsStr::new("HC_SOCKET")], Some(socket.as_os_str()));
    assert!(
        socket.starts_with(&sandbox.dir),
        "core socket outside the disposable sandbox: {}",
        socket.display()
    );
    assert!(
        !socket.exists(),
        "core socket {} already exists",
        socket.display()
    );
    assert!(!sandbox.socket().exists());
    assert!(
        !env.contains_key(OsStr::new(BASELINE_CAPTURE)),
        "a run that named no directory is promised no frame"
    );
}

#[test]
fn the_footer_menu_route_names_the_directory_the_run_asked_for() {
    use std::{collections::BTreeMap, ffi::OsStr};

    let sandbox = Sandbox::new();
    let requested = sandbox.dir.join("frames/native");
    let mut command = gui_command(&sandbox, |_| None);
    let _socket = environment(&mut command, &sandbox, Some(requested.clone()));
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[OsStr::new(BASELINE_CAPTURE)],
        Some(requested.as_os_str())
    );
}
