use super::*;
use crate::sessions::Sessions;
use spaceport_client::{RemoteHost, RemoteSession};

fn targets() -> [Target; 3] {
    [
        Target::Local,
        Target::Device {
            id: "ssh:test".into(),
            host: RemoteHost::Ssh("test.invalid".into()),
        },
        Target::Device {
            id: "wsl:test".into(),
            host: RemoteHost::Wsl("Test".into()),
        },
    ]
}

#[test]
fn default_is_reserved_even_without_scan_results() {
    let sessions = Sessions::default();
    for target in targets() {
        assert!(
            session_name_taken(&sessions, &target, "DeFaUlT"),
            "{target:?}"
        );
        assert!(
            !session_name_taken(&sessions, &target, "NewBuild"),
            "{target:?}"
        );
    }
}

#[test]
fn names_are_case_insensitive_only_on_the_chosen_target() {
    let mut sessions = Sessions::default();
    sessions.entries.push(LocalSession {
        name: "LocalBuild".into(),
        state: SessionState::Stopped,
        socket: "local.sock".into(),
    });
    for (id, name) in [("ssh:test", "SshBuild"), ("wsl:test", "WslBuild")] {
        sessions.devices.answers.insert(
            id.into(),
            Scan::Listed(vec![RemoteSession {
                name: name.into(),
                running: false,
            }]),
        );
    }

    let [local, ssh, wsl] = targets();
    for target in [&local, &ssh, &wsl] {
        for (owner, name) in [
            (&local, "localBUILD"),
            (&ssh, "sshBUILD"),
            (&wsl, "wslBUILD"),
        ] {
            assert_eq!(
                session_name_taken(&sessions, target, name),
                target == owner,
                "{target:?}: {name}"
            );
        }
    }
}
