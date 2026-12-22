// ABOUTME: Check what a capture must declare before any replay will read it.
// ABOUTME: Keep the version visible through the summary a reader inspects first.

use super::*;
use crate::replay::fixture::Direction;

#[::std::prelude::v1::test]
fn a_capture_is_versioned_by_format_protocol_and_transport() -> crate::Result<()> {
    let unsupported = doctored("epoch-empty", |fixture| fixture.format = 2);
    assert!(matches!(unsupported, Err(Error::Format(2))));

    let other = doctored("epoch-empty", |fixture| {
        fixture.protocol = "rex.control.v2".to_owned()
    });
    assert!(matches!(other, Err(Error::Protocol(name)) if name == "rex.control.v2"));

    // The welcome is the server's half of the version.
    let welcome = doctored("epoch-empty", |fixture| {
        fixture.frames[1].text = fixture.frames[1]
            .text
            .replace("rex.control.v1", "rex.control.v2");
    });
    assert!(matches!(
        welcome,
        Err(Error::Frame {
            expected: "welcome",
            index: 1
        })
    ));

    // An SSH capture carries a forwarded unix socket; an HTTPS origin is Tailscale.
    let moved = doctored("epoch-empty", |fixture| {
        fixture.target.endpoint = "https://rex-node.tailnet.ts.net".to_owned();
    });
    assert!(matches!(moved, Err(Error::Transport(Transport::Unix))));

    let revision = doctored("epoch-empty", |fixture| fixture.target.api_revision = 30);
    assert!(matches!(revision, Err(Error::Target)));
    Ok(())
}

#[::std::prelude::v1::test]
fn a_capture_must_carry_the_elapsed_time_a_replay_reads_its_clock_from() -> crate::Result<()> {
    let untimed = doctored("epoch-empty", |fixture| fixture.frames[1].after_ms = None);
    assert!(matches!(untimed, Err(Error::Untimed(1))), "{untimed:?}");
    Ok(())
}

#[::std::prelude::v1::test]
fn a_capture_declares_frame_directions_and_named_checkpoints() -> crate::Result<()> {
    let unnamed = doctored("epoch-empty", |fixture| {
        fixture.frames[3].at = Some("status".to_owned());
    });
    assert!(matches!(unnamed, Err(Error::Named(name)) if name == "status"));

    let empty = doctored("epoch-empty", |fixture| {
        fixture.frames[0].at = Some(" ".to_owned());
    });
    assert!(matches!(empty, Err(Error::Named(name)) if name == " "));

    let reversed = doctored("epoch-empty", |fixture| {
        fixture.frames.swap(0, 1);
    });
    assert!(matches!(
        reversed,
        Err(Error::Frame {
            expected: "hello",
            index: 0
        })
    ));

    // A server message on the client's side is a recorder mistake, not a capture.
    let confused = doctored("epoch-empty", |fixture| {
        fixture.frames[2].direction = Direction::In;
    });
    assert!(matches!(
        confused,
        Err(Error::Frame {
            expected: "response",
            index: 2
        })
    ));
    Ok(())
}

#[::std::prelude::v1::test]
fn a_summary_names_the_version_transport_and_requests() -> crate::Result<()> {
    let fixture = capture("one-session");
    let summary = fixture.summary();
    assert_eq!(summary.name, "one-session");
    assert_eq!(summary.protocol, "rex.control.v1");
    assert_eq!(summary.api_revision, 31);
    assert_eq!(summary.transport, Transport::Unix);
    assert_eq!(summary.endpoint, fixture.target.endpoint);
    assert_eq!(summary.sessions, 1);
    assert_eq!(summary.frames, fixture.frames.len());
    assert_eq!(summary.methods.first().map(String::as_str), Some("hello"));
    assert!(summary.methods.contains(&"session.view".to_owned()));
    assert_eq!(
        summary.checkpoints.first().map(String::as_str),
        Some("hello")
    );

    let printed = summary.to_string();
    assert!(
        printed.contains("protocol: rex.control.v1 (api 31, unix)"),
        "{printed}"
    );
    assert!(
        printed.contains("requests: hello, server.status"),
        "{printed}"
    );
    assert!(printed.contains("checkpoints: hello, welcome"), "{printed}");
    Ok(())
}
