// ABOUTME: Check the command socket's answer when rex move-tab names what the app does not hold.
// ABOUTME: Refuse before any dispatch with not_found, and name a tab the device does not list.
use super::*;
use crate::control::{
    protocol::{Request, RexOp},
    socket,
};
use crate::menu::devices::RexDevices;
use crate::rex::tests::spaces::rex_device;
use crate::sidebar::layout_tests::fixture_window;
use gpui::VisualTestContext;

/// One `rex move-tab` request as the CLI writes it.
fn move_request(session_id: &str, window_id: &str, to: &str, target: Option<&str>) -> Request {
    Request::Rex(call(RexOp::MoveTab {
        session_id: session_id.into(),
        window_id: window_id.into(),
        to_session_id: to.into(),
        target: target.map(str::to_owned),
    }))
}

/// Send `request` to a socket the app answers, and report what it said.
fn answer(
    cx: &mut VisualTestContext,
    server: &socket::Server,
    path: &std::path::Path,
    request: Request,
) -> Response {
    let path = path.to_owned();
    let caller = std::thread::spawn(move || socket::call(&path, &request));
    let incoming = server.next().unwrap();
    cx.cx.update(|cx| {
        crate::control::server::serve(incoming, &mut crate::control::server::State::default(), cx)
    });
    caller.join().unwrap().unwrap()
}

#[gpui::test]
fn a_workspace_a_destination_or_a_device_that_is_gone_is_not_found(cx: &mut gpui::TestAppContext) {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = rex_device();
        monitor.publish(crate::rex::tests::sample());
        monitor.register(cx);
        cx.set_global(RexDevices::default());
        fixture_window(window, cx)
    });
    for (request, expected) in [
        (
            move_request("s", "a", "s", Some("missing")),
            "No Rex device has that target",
        ),
        (
            move_request("gone", "a", "s", Some("-fixture")),
            "No Rex workspace has that session",
        ),
        (
            move_request("s", "a", "nowhere", Some("-fixture")),
            "No Rex workspace has that destination session",
        ),
    ] {
        match answer(cx, &server, &address.path, request) {
            Response::Error {
                code: ErrorCode::NotFound,
                message,
            } => assert!(message.contains(expected), "{message}"),
            response => panic!("unexpected answer {response:?}"),
        }
    }
}

#[gpui::test]
fn a_tab_the_device_does_not_list_is_refused_in_the_window_s_words(cx: &mut gpui::TestAppContext) {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = rex_device();
        monitor.publish(crate::rex::tests::sample());
        monitor.register(cx);
        cx.set_global(RexDevices::default());
        fixture_window(window, cx)
    });
    // Nothing was sent, so the answer names the tab rather than a receipt.
    match answer(
        cx,
        &server,
        &address.path,
        move_request("s", "w9", "s", Some("-fixture")),
    ) {
        Response::Error { code, message } => {
            assert_eq!(code, ErrorCode::Failed);
            assert!(message.contains("no longer in that workspace"), "{message}");
        }
        response => panic!("unexpected answer {response:?}"),
    }
    cx.run_until_parked();
}
