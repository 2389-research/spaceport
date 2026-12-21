// ABOUTME: Check the command socket's answer when rex end names a gone device or session.
// ABOUTME: Refuse before any dispatch with not_found, and name what was missing.
use super::*;
use crate::control::{
    protocol::{Request, RexOp},
    socket,
};
use crate::menu::devices::RexDevices;
use crate::rex::{Monitor, tests::spaces::rex_device};
use crate::sidebar::layout_tests::fixture_window;

#[gpui::test]
fn a_named_target_that_is_gone_is_not_found(cx: &mut gpui::TestAppContext) {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    cx.update(|cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.register(cx);
    });
    for (target, expected) in [
        ("missing", "No Rex device has that target"),
        ("lab", "No Rex workspace has that session"),
    ] {
        let request = Request::Rex(call(RexOp::End {
            session_id: "s".into(),
            target: Some(target.into()),
        }));
        let path = address.path.clone();
        let caller = std::thread::spawn(move || socket::call(&path, &request));
        let incoming = server.next().unwrap();
        cx.update(|cx| {
            crate::control::server::serve(
                incoming,
                &mut crate::control::server::State::default(),
                cx,
            )
        });
        match caller.join().unwrap().unwrap() {
            Response::Error {
                code: ErrorCode::NotFound,
                message,
            } => assert!(message.contains(expected), "{target}: {message}"),
            response => panic!("{target}: unexpected answer {response:?}"),
        }
    }
}

#[gpui::test]
fn an_end_answers_with_the_in_flight_receipt_it_recorded(cx: &mut gpui::TestAppContext) {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = rex_device();
        monitor.publish(crate::rex::tests::sample());
        monitor.register(cx);
        cx.set_global(RexDevices::default());
        fixture_window(window, cx)
    });
    let request = Request::Rex(call(RexOp::End {
        session_id: "s".into(),
        target: Some("-fixture".into()),
    }));
    let path = address.path.clone();
    let caller = std::thread::spawn(move || socket::call(&path, &request));
    let incoming = server.next().unwrap();
    cx.cx.update(|cx| {
        crate::control::server::serve(incoming, &mut crate::control::server::State::default(), cx)
    });
    match caller.join().unwrap().unwrap() {
        Response::Rex { reply } => {
            assert_eq!(reply["outcome"], "in_flight");
            assert_eq!(reply["subject"], "s");
            assert_eq!(reply["operation"]["effect"], "end_workspace");
        }
        response => panic!("unexpected answer {response:?}"),
    }
    // Let the fixture attempt settle after the answer the caller read.
    cx.run_until_parked();
}
