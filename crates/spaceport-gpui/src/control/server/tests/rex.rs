// ABOUTME: Exercise the app's Rex command without a running Rex observer.
// ABOUTME: Verify the socket refuses an unknown window before reading app state.
use super::*;
use crate::control::protocol::RexOp;

#[gpui::test]
fn rex_list_refuses_disabled_observation_and_unknown_windows(cx: &mut gpui::TestAppContext) {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    // A window with no Rex surface has no pane to focus and no agents to
    // supervise.
    for request in [
        call(RexOp::Focus {
            session_id: "s".into(),
            block_id: "b".into(),
            target: None,
        }),
        call(RexOp::Agents {}),
    ] {
        let path = address.path.clone();
        let caller = std::thread::spawn(move || socket::call(&path, &Request::Rex(request)));
        let incoming = server.next().unwrap();
        cx.update(|cx| serve(incoming, &mut State::default(), cx));
        assert!(matches!(
            caller.join().unwrap().unwrap(),
            Response::Error {
                code: ErrorCode::Unsupported,
                ..
            }
        ));
    }
    for (window, expected) in [
        (None, ErrorCode::Unsupported),
        (Some(7), ErrorCode::NotFound),
    ] {
        let path = address.path.clone();
        let mut request = call(RexOp::List {});
        request.caller.window = window;
        let caller = std::thread::spawn(move || socket::call(&path, &Request::Rex(request)));
        let incoming = server.next().unwrap();
        cx.update(|cx| serve(incoming, &mut State::default(), cx));
        assert!(matches!(
            caller.join().unwrap().unwrap(),
            Response::Error { code, .. } if code == expected
        ));
    }
}

// The doctor reads the saved Rex devices, which exist on macOS and Linux.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn rex_doctor_answers_from_runtime_state_and_refuses_an_unknown_name(
    cx: &mut gpui::TestAppContext,
) {
    use crate::control::protocol::rex::{Scope, Verdict};

    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    // With no Rex state at all, the app refuses instead of reporting nothing.
    let request = Request::Rex(call(RexOp::Doctor {
        device: None,
        probe: false,
    }));
    let path = address.path.clone();
    let caller = std::thread::spawn(move || socket::call(&path, &request));
    let incoming = server.next().unwrap();
    cx.update(|cx| serve(incoming, &mut State::default(), cx));
    assert!(matches!(
        caller.join().unwrap().unwrap(),
        Response::Error {
            code: ErrorCode::Unsupported,
            ..
        }
    ));
    // Rex on with nothing saved is a real answer: nothing to explain.
    cx.update(|cx| cx.set_global(crate::menu::devices::RexDevices::default()));
    for (device, expected) in [
        (None, None),
        (Some("d9".to_owned()), Some(ErrorCode::NotFound)),
    ] {
        let request = Request::Rex(call(RexOp::Doctor {
            device,
            probe: false,
        }));
        let path = address.path.clone();
        let caller = std::thread::spawn(move || socket::call(&path, &request));
        let incoming = server.next().unwrap();
        cx.update(|cx| serve(incoming, &mut State::default(), cx));
        match (caller.join().unwrap().unwrap(), expected) {
            (Response::RexDoctor { reply }, None) => {
                assert_eq!(reply.schema, crate::control::protocol::rex::DOCTOR_SCHEMA);
                assert_eq!(reply.scope, Scope::Fleet);
                assert_eq!(reply.verdict, Verdict::Unknown);
                assert!(reply.devices.is_empty());
            }
            (Response::Error { code, .. }, Some(expected)) => assert_eq!(code, expected),
            (response, _) => panic!("unexpected answer {response:?}"),
        }
    }
}

// The receipt reads the New Workspace a window asked for, which exists on
// macOS and Linux.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn rex_receipt_answers_with_the_outcome_the_window_kept(cx: &mut gpui::TestAppContext) {
    use crate::control::protocol::rex::{Outcome, RECEIPT_SCHEMA};

    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    // With no Rex state at all, the app refuses instead of reporting nothing.
    let request = Request::Rex(call(RexOp::Receipt {}));
    let path = address.path.clone();
    let caller = std::thread::spawn(move || socket::call(&path, &request));
    let incoming = server.next().unwrap();
    cx.update(|cx| serve(incoming, &mut State::default(), cx));
    assert!(matches!(
        caller.join().unwrap().unwrap(),
        Response::Error {
            code: ErrorCode::Unsupported,
            ..
        }
    ));
    // A device that has settled a request answers with the record the window
    // kept: the outcome, the workspace it names, and the step that follows.
    let request = Request::Rex(call(RexOp::Receipt {}));
    let path = address.path.clone();
    let caller = std::thread::spawn(move || socket::call(&path, &request));
    let incoming = server.next().unwrap();
    cx.update(|cx| {
        let mut monitor = crate::rex::tests::spaces::rex_device();
        let Some(ticket) = monitor
            .session
            .begin(spaceport_rex_runtime::operation::Intent::record(
                "-fixture".into(),
                crate::rex::tests::spaces::workspace_pin(),
                std::iter::empty(),
            ))
        else {
            panic!("a live device holds one request")
        };
        let lost = Err(spaceport_rex_runtime::operation::Receipt::Unconfirmed(
            "u".into(),
        ));
        assert!(monitor.session.settle(&ticket, &lost));
        monitor.session.release();
        monitor.register(cx);
        serve(incoming, &mut State::default(), cx);
    });
    match caller.join().unwrap().unwrap() {
        Response::Rex { reply } => {
            assert_eq!(reply["schema"], RECEIPT_SCHEMA);
            assert_eq!(reply["outcome"], serde_json::json!(Outcome::Partial));
            assert_eq!(reply["session_id"], serde_json::json!("u"));
            assert!(reply.get("block_id").is_none(), "{reply}");
            // The operation recorded before dispatch is quoted, with only an
            // opaque fingerprint of the verified target.
            assert_eq!(
                reply["operation"]["effect"],
                serde_json::json!("create_workspace")
            );
            assert!(reply["operation"]["id"].as_str().is_some_and(|id| {
                id.strip_prefix("op").is_some_and(|digits| {
                    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                })
            }));
            assert_eq!(
                reply["operation"]["target"].as_str().map(str::len),
                Some(16)
            );
            assert!(reply["next"].as_str().is_some_and(|next| !next.is_empty()));
        }
        response => panic!("unexpected answer {response:?}"),
    }
}

// A named target the app does not hold is not_found, and names itself as the
// reason, whether or not any device can select a pane locally.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn rex_focus_refuses_a_named_target_the_app_does_not_hold(cx: &mut gpui::TestAppContext) {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    cx.update(|cx| {
        let mut monitor = crate::rex::Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.register(cx);
    });
    for target in ["missing", "lab"] {
        let request = Request::Rex(call(RexOp::Focus {
            session_id: "s".into(),
            block_id: "b".into(),
            target: Some(target.into()),
        }));
        let path = address.path.clone();
        let caller = std::thread::spawn(move || socket::call(&path, &request));
        let incoming = server.next().unwrap();
        cx.update(|cx| serve(incoming, &mut State::default(), cx));
        match (target, caller.join().unwrap().unwrap()) {
            (
                "missing",
                Response::Error {
                    code: ErrorCode::NotFound,
                    message,
                },
            ) => assert!(
                message.contains("No Rex device has that target"),
                "{message}"
            ),
            // The device exists but has no interactive surface yet.
            (
                "lab",
                Response::Error {
                    code: ErrorCode::Unsupported,
                    ..
                },
            ) => {}
            (target, response) => panic!("{target}: unexpected answer {response:?}"),
        }
    }
}

// A preset launch names the device its binding resolved to, so a device this
// run does not hold is refused before anything is sent to Rex.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn rex_launch_preset_refuses_a_device_the_app_does_not_hold(cx: &mut gpui::TestAppContext) {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    let request = Request::Rex(call(RexOp::LaunchPreset {
        device: "alex@lab".into(),
        name: "spaceport".into(),
    }));
    let path = address.path.clone();
    let caller = std::thread::spawn(move || socket::call(&path, &request));
    let incoming = server.next().unwrap();
    cx.update(|cx| serve(incoming, &mut State::default(), cx));
    match caller.join().unwrap().unwrap() {
        Response::Error {
            code: ErrorCode::NotFound,
            message,
        } => assert!(
            message.contains("No Rex device has that target"),
            "{message}"
        ),
        response => panic!("unexpected answer {response:?}"),
    }
}
