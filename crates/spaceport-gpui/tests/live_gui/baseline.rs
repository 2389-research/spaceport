use super::*;

#[test]
fn a_baseline_run_names_an_absolute_directory_it_creates() {
    assert_eq!(baseline_capture_directory(None), None);
    assert_eq!(baseline_capture_directory(Some(OsString::new())), None);
    let sandbox = Sandbox::new();
    let requested = sandbox.dir.join("baselines/native");
    assert_eq!(
        baseline_capture_directory(Some(requested.clone().into_os_string())),
        Some(requested.clone())
    );
    assert!(requested.is_dir());
}

#[test]
#[should_panic(expected = "HERDR_TEST_BASELINE_CAPTURE must name an absolute directory")]
fn a_relative_baseline_directory_is_refused() {
    let _ = baseline_capture_directory(Some(OsString::from("baselines/native")));
}

#[test]
fn a_run_reports_each_saved_frame_with_its_size() {
    assert_eq!(saved_frames("", "SIDEBAR"), Vec::<&Path>::new());
    assert_eq!(
        saved_frames(
            "noise\nSIDEBAR baseline saved: /run/a/sidebar-multi-host.png (480x600)\nSIDEBAR baseline saved: /run/b (copy)/second.png (480x600)",
            "SIDEBAR"
        ),
        [
            Path::new("/run/a/sidebar-multi-host.png"),
            Path::new("/run/b (copy)/second.png")
        ]
    );
    assert_eq!(
        saved_frames(
            "ROSTER baseline saved: /run/r/briefing-roster.png (420x220)",
            "SIDEBAR"
        ),
        Vec::<&Path>::new(),
        "one fixture's frames never count as another's"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn the_capture_route_leaves_its_core_socket_inside_the_sandbox_unbound() {
    use std::{collections::BTreeMap, ffi::OsStr};

    let sandbox = Sandbox::new();
    let mut command = gui_command(&sandbox, |_| None);
    let socket = sidebar_routing_environment(&mut command, &sandbox, None);
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[OsStr::new("HERDR_TEST_SIDEBAR_ROUTING")],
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
    assert!(!env.contains_key(OsStr::new(BASELINE_CAPTURE)));
}

#[cfg(target_os = "macos")]
#[test]
fn the_capture_route_names_the_directory_the_run_asked_for() {
    use std::{collections::BTreeMap, ffi::OsStr};

    let sandbox = Sandbox::new();
    let requested = sandbox.dir.join("baselines/native");
    let mut command = gui_command(&sandbox, |_| None);
    let _socket = sidebar_routing_environment(&mut command, &sandbox, Some(requested.clone()));
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[OsStr::new(BASELINE_CAPTURE)],
        Some(requested.as_os_str())
    );
}
