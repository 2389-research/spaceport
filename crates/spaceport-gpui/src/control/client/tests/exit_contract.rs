//! The exit statuses `docs/cli.md` promises for an answer that is nothing to
//! report: `config get` of a key neither settings file sets, and a `wait`
//! whose time ran out (CLI-060, CLI-078).
use super::*;
use crate::cli::control::{ConfigCommand, WaitFor};
use crate::control::protocol::events::Reply;
use std::path::PathBuf;

/// Stands in for an app that is not running: no socket to reach.
fn not_running(_: &Request) -> crate::Result<Response> {
    Err(crate::control::Error::Unavailable {
        path: PathBuf::from("/nonexistent/control.sock"),
        source: std::io::Error::from(std::io::ErrorKind::NotFound),
    }
    .into())
}

/// The context a command line builds, with `transport` in place of the app.
fn context(transport: fn(&Request) -> crate::Result<Response>) -> Context {
    Context {
        transport,
        ..Context::new(false, None)
    }
}

#[test]
fn a_key_neither_settings_file_sets_exits_4() {
    // A private settings root: reading the developer's would decide the test
    // with whatever they have set.
    spaceport_client::isolate_config_home_for_tests();
    let output = settings::config(
        ConfigCommand::Get("no.such.setting".into()),
        &Context::new(false, None),
    )
    .unwrap();
    assert_eq!(output.status, exit::NOTHING);
    assert_eq!(
        output.json,
        serde_json::json!({ "key": "no.such.setting", "value": null, "source": null })
    );
    assert_eq!(
        output.text,
        "no.such.setting is not set; spaceport/config.toml lists every setting"
    );
}

#[test]
fn waiting_for_a_window_that_never_starts_exits_4_not_3() {
    // Zero seconds: the deadline is already gone, so the first look is the
    // last and the loop's pause is never taken. The command line's own floor
    // is one second; the deadline path is the same either way.
    let output = events::wait(WaitFor::Window, 0, &context(not_running)).unwrap();
    assert_eq!(output.status, exit::NOTHING);
    assert_eq!(output.text, "Still waiting after 0 seconds");
    assert_eq!(output.json, serde_json::json!({ "met": false }));
}

#[test]
fn waiting_for_a_window_preserves_a_socket_permission_error() {
    let denied = context(|_| {
        Err(crate::control::Error::Unavailable {
            path: PathBuf::from("control.sock"),
            source: std::io::ErrorKind::PermissionDenied.into(),
        }
        .into())
    });
    assert!(matches!(
        events::wait(WaitFor::Window, 0, &denied),
        Err(crate::Error::Control(crate::control::Error::Unavailable { source, .. }))
            if source.kind() == std::io::ErrorKind::PermissionDenied
    ));
}

#[test]
fn waiting_for_a_window_on_a_stale_socket_exits_4() {
    let refused = context(|_| {
        Err(crate::control::Error::Unavailable {
            path: PathBuf::from("control.sock"),
            source: std::io::ErrorKind::ConnectionRefused.into(),
        }
        .into())
    });
    let output = events::wait(WaitFor::Window, 0, &refused).unwrap();
    assert_eq!(output.status, exit::NOTHING);
}

#[test]
fn waiting_for_a_window_keeps_errors_that_are_not_a_missing_app() {
    fn timed_out(_: &Request) -> crate::Result<Response> {
        Err(crate::control::Error::Io(std::io::ErrorKind::TimedOut.into()).into())
    }
    let Err(error) = events::wait(WaitFor::Window, 0, &context(timed_out)) else {
        panic!("a read timeout is an error, not a wait that ran out");
    };
    assert_eq!(status(&error), exit::TIMEOUT);
}

#[test]
fn waiting_for_an_online_host_without_the_app_exits_3() {
    // `wait online` is about the window's host, so a missing app stays the
    // difference between no app and a wait that ran out.
    let Err(error) = events::wait(WaitFor::Online, 0, &context(not_running)) else {
        panic!("a missing app is an error for a wait that does not start it");
    };
    assert_eq!(status(&error), exit::NOT_RUNNING);
}

#[test]
fn a_tab_closed_wait_the_app_met_exits_0() {
    // A tab that never existed is already closed in the app's own answer, so
    // the client's half of that promise is a met wait and exit 0.
    fn met(_: &Request) -> crate::Result<Response> {
        Ok(Response::Events {
            reply: Reply::Waited { met: true },
        })
    }
    let output = events::wait(WaitFor::TabClosed(12), 0, &context(met)).unwrap();
    assert_eq!(output.status, 0);
    assert_eq!(output.text, "Done");
    assert_eq!(output.json, serde_json::json!({ "met": true }));
}
