// ABOUTME: Check a caller's connect or detach is classified, fenced and reported from observed state.
// ABOUTME: Never dials, saves or stops anything: every device here is a test's own fixture.
use super::*;
use crate::control::protocol::rex::{
    DeviceOutcome, DeviceReport, DeviceRequest, State as DeviceState,
};
use crate::control::protocol::{Call, RexOp};
use crate::control::server::rex::waiting_link;
use crate::menu::devices::{RexDevices, RexLinkAnswer};
use crate::rex::hosts::Host;
use crate::sidebar::layout_tests::fixture_window;
use gpui::{Entity, px, size};
use serde_json::json;
use std::thread::JoinHandle;

/// The identity every device in these tests holds. Nothing here dials it.
fn identity(host_id: &str, account: &str) -> Vec<u8> {
    json!({
        "account": account,
        "api_revision": 31,
        "endpoint": "unix:///run/user/1000/rex/server.sock",
        "host_id": host_id,
        "instance_id": "fixture",
        "rex_version": "1.0.1",
        "principal": {"uid": 1000, "gid": 10, "kind": "peer", "transport": "unix"}
    })
    .to_string()
    .into_bytes()
}

/// One saved device, as the catalog would hold it: enabled, opted into
/// automatic connection and confirmed.
fn saved(target: &str, label: &str) -> Host {
    let Ok(host) = Host::new(target, label, &identity("machine", "alex")) else {
        panic!("invalid fixture identity");
    };
    host
}

fn opted_in(host: Host) -> Host {
    let mut host = host;
    host.automatic = true;
    host
}

fn connect_op(device: &str, host_id: &str, account: &str) -> RexOp {
    RexOp::ConnectDevice {
        device: device.into(),
        expected_host_id: host_id.into(),
        expected_account: account.into(),
    }
}

fn detach_op(device: &str, host_id: &str, account: &str) -> RexOp {
    RexOp::DetachDevice {
        device: device.into(),
        expected_host_id: host_id.into(),
        expected_account: account.into(),
    }
}

type Answer = JoinHandle<Result<Response, crate::control::Error>>;

/// The app from the socket's side: one address to call, one server to answer.
struct App {
    address: socket::test_support::Address,
    server: socket::Server,
    state: State,
}

impl App {
    fn new() -> Self {
        let address = socket::test_address();
        Self {
            server: socket::Server::bind(&address.path).unwrap(),
            address,
            state: State::default(),
        }
    }

    fn start_in(
        &mut self,
        op: RexOp,
        window: Option<u64>,
        cx: &mut gpui::TestAppContext,
    ) -> Answer {
        let path = self.address.path.clone();
        let request = Request::Rex(Call {
            caller: Caller {
                window,
                ..Caller::default()
            },
            op,
        });
        let caller = std::thread::spawn(move || socket::call(&path, &request));
        let incoming = self.server.next().unwrap();
        let state = &mut self.state;
        cx.update(|cx| serve(incoming, state, cx));
        caller
    }

    fn start(&mut self, op: RexOp, cx: &mut gpui::TestAppContext) -> Answer {
        self.start_in(op, None, cx)
    }

    fn tick(&mut self, cx: &mut gpui::TestAppContext) {
        let state = &mut self.state;
        cx.update(|cx| state.watches.serve(cx));
    }
}

fn report(caller: Answer) -> DeviceReport {
    let response = caller
        .join()
        .unwrap_or_else(|_| panic!("the caller panicked"))
        .unwrap_or_else(|error| panic!("{error}"));
    match response {
        Response::Rex { reply } => {
            serde_json::from_value(reply).unwrap_or_else(|error| panic!("{error}"))
        }
        other => panic!("unexpected answer {other:?}"),
    }
}

fn refused(caller: Answer) -> (ErrorCode, String) {
    let response = caller
        .join()
        .unwrap_or_else(|_| panic!("the caller panicked"))
        .unwrap_or_else(|error| panic!("{error}"));
    match response {
        Response::Error { code, message } => (code, message),
        other => panic!("unexpected answer {other:?}"),
    }
}

/// A window with Rex on and the saved catalog this test names.
fn harness(
    cx: &mut gpui::TestAppContext,
    hosts: Vec<Host>,
) -> (App, Entity<SpaceportWindow>, &mut gpui::VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::with_hosts(hosts));
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, _, _| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
    });
    (App::new(), view, cx)
}

#[gpui::test]
fn rex_off_refuses_a_connect_and_a_detach(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    for op in [
        connect_op("Lab", "machine", "alex"),
        detach_op("Lab", "machine", "alex"),
    ] {
        let caller = app.start(op, cx);
        let (code, _) = refused(caller);
        assert_eq!(code, ErrorCode::Unsupported);
    }
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_device_must_be_saved_unambiguously_and_answer_as_expected(cx: &mut gpui::TestAppContext) {
    let (mut app, _view, cx) = harness(cx, vec![opted_in(saved("alex@lab", "Lab"))]);
    // A name the catalog does not hold is answered as unknown, for either
    // request, and nothing is opened or ended.
    for (op, requested) in [
        (
            connect_op("elsewhere", "machine", "alex"),
            DeviceRequest::Connect,
        ),
        (
            detach_op("elsewhere", "machine", "alex"),
            DeviceRequest::Detach,
        ),
    ] {
        let caller = app.start(op, &mut cx.cx);
        let answered = report(caller);
        assert_eq!(answered.requested, requested);
        assert_eq!(answered.outcome, DeviceOutcome::Unknown);
        assert_eq!(answered.target, None);
        assert!(answered.message.is_some());
    }
    // A record that answers as another server or account is never touched.
    for (op, requested) in [
        (connect_op("Lab", "other", "alex"), DeviceRequest::Connect),
        (connect_op("Lab", "machine", "sam"), DeviceRequest::Connect),
        (detach_op("Lab", "other", "alex"), DeviceRequest::Detach),
        (detach_op("Lab", "machine", "sam"), DeviceRequest::Detach),
    ] {
        let caller = app.start(op, &mut cx.cx);
        let answered = report(caller);
        assert_eq!(answered.requested, requested);
        assert_eq!(answered.outcome, DeviceOutcome::ChangedIdentity);
        assert_eq!(answered.target.as_deref(), Some("alex@lab"));
        assert_eq!(answered.label.as_deref(), Some("Lab"));
        assert!(answered.message.is_some());
    }
    assert!(app.state.watches.0.is_empty());
    assert!(cx.cx.update(|cx| RexDevices::saved(cx).len()) == 1);
}

#[gpui::test]
fn a_label_two_devices_answer_to_is_refused_rather_than_guessed(cx: &mut gpui::TestAppContext) {
    let mut first = saved("alex@lab", "Lab");
    first.automatic = true;
    let mut second = Host::new("sam@lab", "Lab", &identity("machine", "alex")).unwrap();
    second.automatic = true;
    let (mut app, _view, cx) = harness(cx, vec![first, second]);
    for op in [
        connect_op("Lab", "machine", "alex"),
        detach_op("Lab", "machine", "alex"),
    ] {
        let caller = app.start(op, &mut cx.cx);
        let answered = report(caller);
        assert_eq!(answered.outcome, DeviceOutcome::Ambiguous);
        assert_eq!(answered.target, None);
        assert!(answered.message.is_some());
    }
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_disabled_unconfirmed_unopted_or_manually_detached_device_is_not_opened(
    cx: &mut gpui::TestAppContext,
) {
    // Each state answers before anything is dialled, and none is changed.
    let mut disabled = opted_in(saved("alex@lab", "Lab"));
    disabled.enabled = false;
    let mut unconfirmed = opted_in(saved("alex@lab", "Lab"));
    unconfirmed.unconfirmed = true;
    let unopted = saved("alex@lab", "Lab");
    for (host, outcome) in [
        (disabled, DeviceOutcome::Disabled),
        (unconfirmed, DeviceOutcome::PendingConfirmation),
        (unopted.clone(), DeviceOutcome::NeedsOptIn),
    ] {
        let (mut app, _view, cx) = harness(cx, vec![host.clone()]);
        let caller = app.start(connect_op("Lab", "machine", "alex"), &mut cx.cx);
        let answered = report(caller);
        assert_eq!(answered.outcome, outcome);
        assert_eq!(answered.target.as_deref(), Some("alex@lab"));
        assert!(answered.message.is_some());
        assert!(app.state.watches.0.is_empty());
        assert!(cx.cx.update(|cx| RexDevices::saved(cx).first().cloned()) == Some(host));
    }
    // A device the person ended in this app run is left closed by automation.
    let (mut app, _view, cx) = harness(cx, vec![opted_in(saved("alex@lab", "Lab"))]);
    cx.cx.update(|cx| RexDevices::mark_detached(cx, "alex@lab"));
    let caller = app.start(connect_op("Lab", "machine", "alex"), &mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.outcome, DeviceOutcome::ManualDisconnect);
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_live_device_is_already_connected_and_a_detach_ends_only_the_connection(
    cx: &mut gpui::TestAppContext,
) {
    let host = opted_in(saved("alex@lab", "Lab"));
    let (mut app, view, cx) = harness(cx, vec![host.clone()]);
    // A verified, live connection for the saved device.
    cx.cx.update(|cx| {
        let bytes = json!({
            "account": "alex",
            "api_revision": 31,
            "endpoint": "unix:///demo",
            "host_id": "machine",
            "instance_id": "i",
            "rex_version": "1.0.1",
            "principal": {"uid": 22, "gid": 1, "kind": "peer", "transport": "unix"},
            "sessions": [{
                "session_id": "s",
                "label": "studio",
                "member_count": 1,
                "revision": 3,
                "blocks": [{
                    "block_id": "a",
                    "label": "shell",
                    "creator_name": "com.superlogical.terminal",
                    "window_id": "w",
                    "layer_id": "l",
                    "status": {"records": [{"effective_app": "pi", "state": "idle", "updated_at": "now"}]}
                }]
            }]
        })
        .to_string()
        .into_bytes();
        let Ok(roster) = spaceport_rex_client::Roster::decode(&bytes) else {
            panic!("fixture roster");
        };
        let Ok(pin) = spaceport_rex_client::control::Pin::decode(&bytes) else {
            panic!("fixture pin");
        };
        let mut monitor = crate::rex::Monitor::default();
        monitor.device = Some(spaceport_rex_runtime::device::DeviceKey::new("alex@lab"));
        let (epoch, _publish, _feed) = spaceport_rex_runtime::subscription::open::<(), ()>(
            spaceport_rex_runtime::device::DeviceKey::new("alex@lab"),
        );
        monitor.session.connect(epoch);
        monitor.accept_input(pin);
        let Ok(observation) = crate::rex::Observation::prepare(&roster) else {
            panic!("fixture observation");
        };
        monitor.publish(observation);
        monitor.register(cx);
    });
    // A live device is left alone: no second stream, no second attempt.
    let caller = app.start(connect_op("Lab", "machine", "alex"), &mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.requested, DeviceRequest::Connect);
    assert_eq!(answered.outcome, DeviceOutcome::AlreadyConnected);
    assert_eq!(answered.state, Some(DeviceState::Live));
    assert!(app.state.watches.0.is_empty());
    // A detach ends the local connection and keeps the record as it was.
    let caller = app.start(detach_op("Lab", "machine", "alex"), &mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.requested, DeviceRequest::Detach);
    assert_eq!(answered.outcome, DeviceOutcome::Detached);
    assert_eq!(answered.state, Some(DeviceState::Disconnected));
    assert!(
        !cx.cx
            .update(|cx| crate::rex::Monitor::find(Some("alex@lab"), cx).is_some())
    );
    assert!(cx.cx.update(|cx| {
        RexDevices::saved(cx)
            .first()
            .is_some_and(|host| host.enabled && host.automatic && host.label == "Lab")
    }));
    assert!(cx.cx.update(|cx| RexDevices::detached(cx, "alex@lab")));
    // Nothing is left to detach the second time.
    let caller = app.start(detach_op("Lab", "machine", "alex"), &mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.outcome, DeviceOutcome::AlreadyDetached);
    view.read_with(cx, |view, _| assert_eq!(view.menu.page, None));
}

#[gpui::test]
fn a_connect_answers_from_the_settlement_its_attempt_reaches(cx: &mut gpui::TestAppContext) {
    let host = opted_in(saved("alex@lab", "Lab"));
    for (failure, outcome) in [
        (None, DeviceOutcome::Connected),
        (
            Some(crate::control::protocol::rex::Failure::ChangedIdentity),
            DeviceOutcome::ChangedIdentity,
        ),
        (
            Some(crate::control::protocol::rex::Failure::Unreachable),
            DeviceOutcome::Unavailable,
        ),
    ] {
        let (mut app, _view, cx) = harness(cx, vec![host.clone()]);
        let caller = app.start(connect_op("Lab", "machine", "alex"), &mut cx.cx);
        assert_eq!(app.state.watches.0.len(), 1);
        let answer = match failure {
            None => RexLinkAnswer::Connected,
            Some(failure) => RexLinkAnswer::Failed {
                failure,
                message: "the attempt ended".into(),
            },
        };
        assert!(cx.cx.update(|cx| RexDevices::answer_link(cx, answer)));
        app.tick(&mut cx.cx);
        let answered = report(caller);
        assert_eq!(answered.requested, DeviceRequest::Connect);
        assert_eq!(answered.outcome, outcome);
        assert_eq!(answered.failure, failure);
        assert_eq!(answered.target.as_deref(), Some("alex@lab"));
        assert!(app.state.watches.0.is_empty());
        assert!(!cx.cx.update(|cx| RexDevices::link_pending(cx)));
    }
}

#[gpui::test]
fn a_connect_still_opening_at_its_deadline_answers_connecting(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::with_hosts(vec![opted_in(saved(
            "alex@lab", "Lab",
        ))]));
    });
    let handle = cx.add_window(fixture_window);
    let past = Instant::now() - Duration::from_secs(1);
    let host = opted_in(saved("alex@lab", "Lab"));
    let slot = cx.update(RexDevices::open_link);
    let mut waiting = waiting_link(handle, host, slot, past);
    match cx.update(|cx| waiting(cx)) {
        Some(response) => match response {
            Response::Rex { reply } => {
                let answered: DeviceReport = serde_json::from_value(reply).unwrap();
                assert_eq!(answered.requested, DeviceRequest::Connect);
                assert_eq!(answered.outcome, DeviceOutcome::Connecting);
                assert_eq!(answered.state, Some(DeviceState::Disconnected));
                assert!(answered.message.is_some());
            }
            other => panic!("unexpected answer {other:?}"),
        },
        None => panic!("an expired connect kept waiting"),
    }
    assert!(!cx.update(|cx| RexDevices::link_pending(cx)));
}

#[gpui::test]
fn a_second_connect_while_one_waits_is_refused_and_leaves_the_first_its_answer(
    cx: &mut gpui::TestAppContext,
) {
    let (mut app, _view, cx) = harness(cx, vec![opted_in(saved("alex@lab", "Lab"))]);
    let first = app.start(connect_op("Lab", "machine", "alex"), &mut cx.cx);
    assert_eq!(app.state.watches.0.len(), 1);
    // A second request is refused before it can take the slot the first one
    // parked on, so the first keeps its own answer.
    let second = app.start(connect_op("Lab", "machine", "alex"), &mut cx.cx);
    let answered = report(second);
    assert_eq!(answered.outcome, DeviceOutcome::Unavailable);
    assert!(answered.message.is_some());
    assert_eq!(app.state.watches.0.len(), 1);
    assert!(
        cx.cx
            .update(|cx| RexDevices::answer_link(cx, RexLinkAnswer::Connected))
    );
    app.tick(&mut cx.cx);
    let answered = report(first);
    assert_eq!(answered.outcome, DeviceOutcome::Connected);
    assert!(app.state.watches.0.is_empty());
    assert!(!cx.cx.update(|cx| RexDevices::link_pending(cx)));
}

#[gpui::test]
fn a_window_that_closes_while_the_device_opens_answers_unavailable(cx: &mut gpui::TestAppContext) {
    let (mut app, view, cx) = harness(cx, vec![opted_in(saved("alex@lab", "Lab"))]);
    let owner = view.read_with(cx, |view, _| view.window_id);
    let caller = app.start_in(
        connect_op("Lab", "machine", "alex"),
        Some(owner.as_u64()),
        &mut cx.cx,
    );
    assert_eq!(app.state.watches.0.len(), 1);
    view.update_in(cx, |_, window, _| {
        window.remove_window();
    });
    app.tick(&mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.outcome, DeviceOutcome::Unavailable);
    assert!(answered.message.is_some());
    assert!(!cx.cx.update(|cx| RexDevices::link_pending(cx)));
}

#[gpui::test]
fn a_detach_while_a_connect_waits_reports_the_persons_disconnect(cx: &mut gpui::TestAppContext) {
    let (mut app, _view, cx) = harness(cx, vec![opted_in(saved("alex@lab", "Lab"))]);
    let caller = app.start(connect_op("Lab", "machine", "alex"), &mut cx.cx);
    assert_eq!(app.state.watches.0.len(), 1);
    // The person ends the device while its attempt is still opening: the
    // attempt's late refusal is reported as the person's own disconnect.
    cx.cx.update(|cx| RexDevices::mark_detached(cx, "alex@lab"));
    assert!(cx.cx.update(|cx| RexDevices::answer_link(
        cx,
        RexLinkAnswer::Failed {
            failure: crate::control::protocol::rex::Failure::ChangedIdentity,
            message: "the attempt ended".into(),
        }
    )));
    app.tick(&mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.outcome, DeviceOutcome::ManualDisconnect);
    assert_eq!(answered.failure, None);
    assert!(answered.message.is_some());
    assert!(app.state.watches.0.is_empty());
    assert!(!cx.cx.update(|cx| RexDevices::link_pending(cx)));
}
