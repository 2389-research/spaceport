// ABOUTME: Exercise the app's Rex command without a running Rex observer.
// ABOUTME: Verify the socket refuses an unknown window before reading app state.
use super::*;
use crate::control::protocol::RexOp;

#[gpui::test]
fn rex_list_refuses_disabled_observation_and_unknown_windows(cx: &mut gpui::TestAppContext) {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    cx.update(|cx| {
        let focus = call(RexOp::Focus {
            session_id: "s".into(),
            block_id: "b".into(),
            target: None,
        });
        assert!(matches!(
            super::super::rex::serve(focus, cx),
            Response::Error {
                code: ErrorCode::Unsupported,
                ..
            }
        ));
        // A window with no Rex surface has no agents to supervise.
        assert!(matches!(
            super::super::rex::serve(call(RexOp::Agents {}), cx),
            Response::Error {
                code: ErrorCode::Unsupported,
                ..
            }
        ));
    });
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
