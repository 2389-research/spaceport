// ABOUTME: Saves the real desktop Briefing roster with one chosen row's detail.
// ABOUTME: Runs it in a sandbox nothing binds, beside the roster frame it keeps.
use super::*;

#[test]
#[ignore = "requires macOS WindowServer; daemon-free in a disposable sandbox; an absolute HERDR_TEST_BASELINE_CAPTURE directory saves its frame"]
fn native_roster_detail_frame() {
    native_fixture(Fixture::RosterDetailShot);
}

#[test]
fn the_roster_detail_route_leaves_its_core_socket_inside_the_sandbox_unbound() {
    use std::{collections::BTreeMap, ffi::OsStr};

    let sandbox = Sandbox::new();
    let mut command = gui_command(&sandbox, |_| None);
    let socket = roster_detail_environment(&mut command, &sandbox, None);
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[OsStr::new("HERDR_TEST_ROSTER_DETAIL_SHOT")],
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
fn the_roster_detail_route_names_the_directory_the_run_asked_for() {
    use std::{collections::BTreeMap, ffi::OsStr};

    let sandbox = Sandbox::new();
    let requested = sandbox.dir.join("frames/native");
    let mut command = gui_command(&sandbox, |_| None);
    let _socket = roster_detail_environment(&mut command, &sandbox, Some(requested.clone()));
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[OsStr::new(BASELINE_CAPTURE)],
        Some(requested.as_os_str())
    );
}

#[test]
fn the_detail_frame_is_a_sibling_of_the_roster_frame() {
    use std::{collections::BTreeMap, ffi::OsStr};

    let sandbox = Sandbox::new();
    // Each route is handed the one directory it keeps, so this test never reads
    // the capture directory of the run that launched it.
    let roster_root = sandbox.dir.join("frames/roster");
    let detail_root = sandbox.dir.join("frames/detail");
    let mut roster_command = gui_command(&sandbox, |_| None);
    let roster = roster_capture(&mut roster_command, &sandbox, Some(roster_root.clone()));
    let mut detail_command = gui_command(&sandbox, |_| None);
    let detail = roster_detail_capture(&mut detail_command, &sandbox, Some(detail_root.clone()));

    assert_eq!(roster.frame, "briefing-roster.png");
    assert_eq!(
        detail.frame, "briefing-roster-detail.png",
        "the detail frame is its own file"
    );
    assert_ne!(detail.fixture, roster.fixture);
    // Each route names the one directory it was handed, so neither run saves
    // into the other's and neither takes a directory from this process.
    for (command, root) in [
        (&roster_command, &roster_root),
        (&detail_command, &detail_root),
    ] {
        let env = command.get_envs().collect::<BTreeMap<_, _>>();
        assert_eq!(
            env[OsStr::new(BASELINE_CAPTURE)],
            Some(root.as_os_str()),
            "a capture route names the directory it was handed"
        );
    }
    assert_eq!(roster.root.as_deref(), Some(roster_root.as_path()));
    assert_eq!(detail.root.as_deref(), Some(detail_root.as_path()));
    // Each route saves one frame of its own, so the roster fixture keeps its own
    // frame and the detail route's saved line is never counted as the roster's.
    let saved = format!(
        "{} baseline saved: /run/native/{}\n",
        detail.fixture, detail.frame
    );
    assert_eq!(
        saved_frames(&saved, roster.fixture),
        Vec::<&Path>::new(),
        "the roster fixture's run saves no detail frame"
    );
    assert_eq!(
        saved_frames(&saved, detail.fixture),
        [Path::new("/run/native/briefing-roster-detail.png")]
    );
}
