//! What a detach keeps: the refusal that still blocks the host, and nothing
//! about the connection the user just put away.
use super::*;
use spaceport_client::VersionMismatch;
use spaceport_live::{Cause, ConnectionStatus};
use std::time::Instant;

const DIALING: Transport = Transport {
    handled: true,
    alive: true,
    can_restart: true,
};

fn lost_link() -> Host {
    let mut host = Host::new("host", true);
    host.live_mut().status = ConnectionStatus::Disconnected;
    host.live_mut()
        .notices
        .show(Cause::Connection, "link lost".into());
    host.enter(Transition::Observe {
        now: Instant::now(),
        transport: DIALING,
    });
    host
}

#[test]
fn a_detached_host_keeps_the_refusal_that_blocks_it() {
    for (mismatch, missing, kept) in [
        (
            Some(VersionMismatch::DaemonOutdated {
                server_version: None,
            }),
            false,
            Phase::DaemonOutdated,
        ),
        (
            Some(VersionMismatch::ClientOutdated {
                server_version: None,
            }),
            false,
            Phase::ClientOutdated,
        ),
        (None, true, Phase::HerdrMissing),
    ] {
        let mut host = lost_link();
        host.live_mut().version_mismatch = mismatch;
        host.live_mut().missing_installation = missing;
        host.enter(Transition::Observe {
            now: Instant::now(),
            transport: DIALING,
        });
        assert_eq!(host.detached_reason(), None, "the host is not detached");
        host.enter(Transition::Detach);
        assert!(host.detached());
        // The phase stays Detached; the reason is shown beside it.
        assert_eq!(host.phase(), Phase::Detached);
        assert_eq!(
            host.detached_reason(),
            Some(kept),
            "detaching keeps {kept:?}"
        );
    }
}

#[test]
fn a_detached_host_forgets_a_connection_it_could_not_hold() {
    let mut host = lost_link();
    host.enter(Transition::Detach);
    assert!(host.detached());
    // Detaching is the answer to a dropped link, so that is not a reason.
    assert_eq!(host.detached_reason(), None);
    assert_eq!(host.phase(), Phase::Detached);
}

#[test]
fn a_connected_host_has_no_reason_to_give() {
    let mut host = Host::new("host", true);
    host.live_mut().status = ConnectionStatus::Connected;
    host.enter(Transition::Observe {
        now: Instant::now(),
        transport: DIALING,
    });
    assert_eq!(host.phase(), Phase::Online);
    assert_eq!(host.detached_reason(), None);
}

/// An explicit stop is what a detach answers, so it is not a reason the
/// detached link keeps, even though the link machine carries it there.
#[test]
fn a_stopped_daemon_is_not_a_reason_a_detached_host_keeps() {
    let mut host = Host::new("host", true);
    host.enter(Transition::Fixture(Link::Detached {
        retry_at: Instant::now(),
        why: Some(Failure::Stopped { reason: None }),
    }));
    assert!(host.detached());
    assert_eq!(host.detached_reason(), None);
}
