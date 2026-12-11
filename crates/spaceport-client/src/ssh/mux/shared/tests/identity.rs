// ABOUTME: Checks a master is shared only under the identity `ssh -G` resolves
// ABOUTME: for its target: another option set, an edited configuration, or an
// ABOUTME: unreadable one never reuses a login.
use super::*;

/// The key a quick-lane command for the fake registry's host gets while
/// `ssh -G` resolves `identity`.
fn identity_key(identity: &str) -> Key {
    key("devbox", Lane::Quick, identity)
}

/// Two commands for one target with different resolved options never share a
/// master: the second is another login, and the first keeps serving its own
/// command.
#[test]
fn a_host_whose_options_differ_gets_another_master() {
    let (registry, fixture) = fake("identity-differs", READY);
    fixture.resolve("identityfile /home/me/.ssh/id_ed25519\n");
    let first = open(&registry, Lane::Quick).unwrap();
    let first_pid = fixture.pid(&first.socket);
    fixture.resolve("identityfile /home/me/.ssh/id_ed25519\nproxyjump jumphost\n");
    let second = open(&registry, Lane::Quick).unwrap();
    assert_ne!(second.socket, first.socket);
    assert_eq!(fixture.starts(), 2);
    assert!(alive(&first_pid));
    // The same options again share the master the second command opened.
    let third = open(&registry, Lane::Quick).unwrap();
    assert_eq!(third.socket, second.socket);
    assert_eq!(fixture.starts(), 2);
}

/// A configuration edited while a master is up retires it: the command already
/// on it finishes, and the next one signs in under the options it now reads.
#[test]
fn an_edited_configuration_retires_the_master_it_moved_past() {
    let (registry, fixture) = fake("identity-edited", READY);
    fixture.resolve("port 22\n");
    let old = open(&registry, Lane::Quick).unwrap();
    let old_pid = fixture.pid(&old.socket);
    fixture.resolve("port 2222\n");
    let new = open(&registry, Lane::Quick).unwrap();
    assert_ne!(new.socket, old.socket);
    assert_eq!(fixture.starts(), 2);
    let hosts = registry.lock();
    let old_host = &hosts[&identity_key("port 22\n")];
    assert!(old_host.masters.iter().all(|master| master.retired));
    assert!(hosts[&identity_key("port 2222\n")].masters[0].channels > 0);
    drop(hosts);
    assert!(alive(&old_pid));
    drop(old);
    wait_until(|| !alive(&old_pid));
}

/// `ssh -G` prints each path as the configuration wrote it, and only the same
/// bytes are the same identity: a trailing slash or a relative form names a
/// different file, so its master is not reused either.
#[test]
fn path_options_are_compared_byte_for_byte() {
    let (registry, fixture) = fake("identity-paths", READY);
    let mut sockets = Vec::new();
    for options in [
        "identityfile /home/me/.ssh/id\n",
        "identityfile /home/me/.ssh/id/\n",
        "identityfile .ssh/id\n",
        "identityfile /home/me/.ssh/id\n",
    ] {
        fixture.resolve(options);
        sockets.push(open(&registry, Lane::Quick).unwrap().socket.clone());
    }
    assert_eq!(fixture.starts(), 4);
    for (seen, socket) in sockets.iter().enumerate() {
        assert!(
            !sockets[..seen].contains(socket),
            "{} reused a master of another identity",
            sockets[..=seen].len()
        );
    }
}

/// With no identity to check a master against, none is reused: the command
/// connects directly, the master it could not prove is retired, and one starts
/// afresh once the configuration reads again.
#[test]
fn a_target_whose_configuration_cannot_be_read_keeps_no_master() {
    let (registry, fixture) = fake("identity-unreadable", READY);
    fixture.resolve("port 22\n");
    let channel = open(&registry, Lane::Quick).unwrap();
    let pid = fixture.pid(&channel.socket);
    fixture.unresolvable();
    assert!(open(&registry, Lane::Quick).is_none());
    assert!(open(&registry, Lane::Quick).is_none());
    assert_eq!(fixture.starts(), 1);
    // The command already on the master finishes, and then it stops.
    assert!(alive(&pid));
    drop(channel);
    wait_until(|| !alive(&pid));
    fixture.resolve("port 22\n");
    assert!(open(&registry, Lane::Quick).is_some());
    assert_eq!(fixture.starts(), 2);
}

/// A target that is really an option, and a resolution too long to read, both
/// fail closed: no dial, and so no master to reuse either.
#[test]
fn a_malformed_target_or_an_overlong_resolution_starts_no_master() {
    let (registry, fixture) = fake("identity-limits", READY);
    for target in ["-oProxyCommand=bad", ""] {
        assert!(
            registry
                .open(target, Lane::Quick, Instant::now() + WAIT, || false)
                .is_none(),
            "{target:?} got a master"
        );
    }
    let too_long = usize::try_from(crate::ssh::PROBE_OUTPUT_LIMIT).unwrap() + 1;
    fixture.resolve(&"x".repeat(too_long));
    assert!(open(&registry, Lane::Quick).is_none());
    assert_eq!(fixture.starts(), 0);
}
