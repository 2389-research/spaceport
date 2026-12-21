// ABOUTME: Saves the real GPUI window with the Briefing roster surface open.
// ABOUTME: Runs it in a sandbox where nothing binds the Core socket or a daemon.
use super::*;

#[test]
#[ignore = "requires macOS WindowServer; daemon-free in a disposable sandbox; an absolute HERDR_TEST_BASELINE_CAPTURE directory saves its frame"]
fn native_briefing_surface_frame() {
    native_fixture(Fixture::BriefingSurfaceShot);
}

#[test]
fn the_briefing_surface_route_leaves_its_core_socket_inside_the_sandbox_unbound() {
    use std::{collections::BTreeMap, ffi::OsStr};

    let sandbox = Sandbox::new();
    let mut command = gui_command(&sandbox, |_| None);
    let socket = briefing_surface_environment(&mut command, &sandbox, None);
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[OsStr::new("HERDR_TEST_BRIEFING_SURFACE_SHOT")],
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
fn the_briefing_surface_route_names_the_directory_the_run_asked_for() {
    use std::{collections::BTreeMap, ffi::OsStr};

    let sandbox = Sandbox::new();
    let requested = sandbox.dir.join("frames/native");
    let mut command = gui_command(&sandbox, |_| None);
    let _socket = briefing_surface_environment(&mut command, &sandbox, Some(requested.clone()));
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[OsStr::new(BASELINE_CAPTURE)],
        Some(requested.as_os_str())
    );
}
