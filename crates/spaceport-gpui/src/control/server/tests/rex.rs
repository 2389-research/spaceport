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
