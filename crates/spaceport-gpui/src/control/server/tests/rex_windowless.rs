// ABOUTME: Check every Rex read answers a run that opened no Rex surface at all.
// ABOUTME: Keep Rex off a refusal, and Rex on with nothing registered a real answer.
use super::*;
use crate::control::protocol::RexOp;
use crate::rex::{Monitor, hosts::Host};
use serde_json::{Value, json};

/// The pin a saved device was verified with: this computer's socket, one peer
/// identity.
fn pin() -> Vec<u8> {
    serde_json::to_vec(&json!({
        "account": "account", "api_revision": 31, "host_id": "host",
        "endpoint": "unix:///lab.sock", "instance_id": "i", "rex_version": "1.0.1",
        "principal": {"kind": "peer", "transport": "unix", "uid": 501, "gid": 20}
    }))
    .unwrap()
}

/// The saved device the reads name, at an address the app never dials.
fn saved() -> Host {
    Host::new("unix:///lab.sock", "Lab", &pin()).unwrap()
}

/// The five read-only requests a run answers from its own state.
fn reads() -> Vec<RexOp> {
    [
        RexOp::List {},
        RexOp::Agents {},
        RexOp::Watch {
            after: None,
            instance: None,
            wait_seconds: 30,
        },
        RexOp::Doctor {
            device: None,
            probe: false,
        },
        RexOp::Receipt {},
    ]
    .into_iter()
    .collect()
}

/// The app from the socket's side: one address to call, one server to answer.
struct App {
    /// Held for the address's own life: it is a private directory.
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

    /// One request answered by the app, as a reader over the socket sees it.
    fn ask(&mut self, request: Request, cx: &mut gpui::TestAppContext) -> Response {
        let path = self.address.path.clone();
        let caller = std::thread::spawn(move || socket::call(&path, &request));
        let incoming = self.server.next().unwrap();
        let state = &mut self.state;
        cx.update(|cx| serve(incoming, state, cx));
        caller.join().unwrap().unwrap()
    }

    fn read(&mut self, op: RexOp, cx: &mut gpui::TestAppContext) -> Response {
        self.ask(Request::Rex(call(op)), cx)
    }
}

/// The `rex` document an answer carries.
fn reply(response: Response) -> Value {
    match response {
        Response::Rex { reply } => reply,
        other => panic!("expected a rex document, got {other:?}"),
    }
}

#[gpui::test]
fn a_run_with_rex_off_refuses_every_read(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    for op in reads() {
        assert!(
            matches!(
                app.read(op.clone(), cx),
                Response::Error {
                    code: ErrorCode::Unsupported,
                    ..
                }
            ),
            "Rex is off in this run, so {op:?} cannot answer"
        );
    }
    // Focus keeps needing a window even once Rex is on; none is open here.
    for rex_on in [false, true] {
        if rex_on {
            cx.update(|cx| cx.set_global(crate::menu::devices::RexDevices::default()));
        }
        assert!(matches!(
            app.read(
                RexOp::Focus {
                    session_id: "s".into(),
                    block_id: "b".into(),
                    target: None,
                },
                cx
            ),
            Response::Error {
                code: ErrorCode::Unsupported,
                ..
            }
        ));
    }
}

#[gpui::test]
fn a_run_with_rex_on_and_nothing_connected_answers_every_read(cx: &mut gpui::TestAppContext) {
    use crate::control::protocol::rex::{DOCTOR_SCHEMA, Verdict};

    let mut app = App::new();
    cx.update(|cx| cx.set_global(crate::menu::devices::RexDevices::default()));

    // `list` names no saved device, and still says what this run holds.
    let list = reply(app.read(RexOp::List {}, cx));
    assert_eq!(list["devices"], json!([]));
    assert_eq!(list["state"], "disconnected");
    assert!(list["roster"].is_null());

    // `agents` is the empty fleet document, and nothing else.
    let agents = reply(app.read(RexOp::Agents {}, cx));
    assert_eq!(agents, json!({"schema": "rex.fleet.v1", "devices": []}));

    // A watch reader with no cursor is answered by the first wake, even with
    // no device registered, so nothing parks.
    let watch = reply(app.read(
        RexOp::Watch {
            after: None,
            instance: None,
            wait_seconds: 30,
        },
        cx,
    ));
    assert_eq!(watch["schema"], "rex.fleet.v1");
    assert_eq!(watch["devices"], json!([]));
    assert!(
        watch["next"]
            .as_str()
            .is_some_and(|next| next.contains(':'))
    );
    assert!(app.state.watches.0.is_empty());

    // `receipt` is the runtime's own ledger for a run that asked for nothing.
    let receipt = reply(app.read(RexOp::Receipt {}, cx));
    assert_eq!(
        receipt,
        serde_json::to_value(spaceport_rex_runtime::operation::Ledger::default().report()).unwrap()
    );

    // `doctor` has nothing to explain, and says that rather than refusing.
    match app.read(
        RexOp::Doctor {
            device: None,
            probe: false,
        },
        cx,
    ) {
        Response::RexDoctor { reply } => {
            assert_eq!(reply.schema, DOCTOR_SCHEMA);
            assert_eq!(reply.verdict, Verdict::Unknown);
            assert!(reply.devices.is_empty());
        }
        other => panic!("expected a doctor report, got {other:?}"),
    }
}

#[gpui::test]
fn a_saved_device_answers_list_and_receipt_without_a_window(cx: &mut gpui::TestAppContext) {
    use crate::control::protocol::rex::Outcome;

    let mut app = App::new();
    cx.update(|cx| {
        cx.set_global(crate::menu::devices::RexDevices::with_hosts(vec![saved()]));
        // A device this run opened for a window that is no longer here: its
        // state and its ledger outlive the window.
        let mut monitor = crate::rex::tests::spaces::rex_device();
        monitor.device = Some("unix:///lab.sock".into());
        if let Some(ticket) =
            monitor
                .session
                .begin(spaceport_rex_runtime::operation::Intent::record(
                    "unix:///lab.sock".into(),
                    crate::rex::tests::spaces::workspace_pin(),
                    std::iter::empty(),
                ))
        {
            let lost = Err(spaceport_rex_runtime::operation::Receipt::Unconfirmed(
                "u".into(),
            ));
            assert!(monitor.session.settle(&ticket, &lost));
        } else {
            panic!("a live device holds one request");
        }
        monitor.session.release();
        monitor.register(cx);
    });

    // `list` names the saved device with the state this run holds for it.
    let list = reply(app.read(RexOp::List {}, cx));
    assert_eq!(list["devices"][0]["label"], "Lab");
    assert_eq!(list["devices"][0]["target"], "unix:///lab.sock");
    assert_eq!(list["devices"][0]["state"], "live");
    assert_eq!(list["devices"][0]["sessions"], 0);

    // `receipt` quotes the ledger the device kept, not an empty answer.
    let receipt = reply(app.read(RexOp::Receipt {}, cx));
    assert_eq!(receipt["outcome"], serde_json::json!(Outcome::Partial));
    assert_eq!(receipt["session_id"], "u");
    assert_eq!(
        receipt["operation"]["effect"],
        serde_json::json!("create_workspace")
    );
}

#[gpui::test]
fn two_devices_with_the_same_native_ids_keep_their_own_rows(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    cx.update(|cx| {
        for target in ["lab-a", "lab-b"] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            monitor.publish(crate::rex::tests::sample());
            monitor.register(cx);
        }
    });

    // Both rosters name one session's one block, and both devices carry it.
    let fleet = reply(app.read(RexOp::Agents {}, cx));
    let devices = fleet["devices"].as_array().unwrap();
    assert_eq!(devices.len(), 2);
    assert_eq!(devices[0]["target"], "lab-a");
    assert_eq!(devices[1]["target"], "lab-b");
    assert_eq!(
        devices[0]["agents"][0]["session_id"],
        devices[1]["agents"][0]["session_id"]
    );
    assert_eq!(
        devices[0]["agents"][0]["block_id"],
        devices[1]["agents"][0]["block_id"]
    );

    // The doctor names each device once, in the same order.
    match app.read(
        RexOp::Doctor {
            device: None,
            probe: false,
        },
        cx,
    ) {
        Response::RexDoctor { reply } => {
            let ids: Vec<&str> = reply
                .devices
                .iter()
                .map(|device| device.id.as_str())
                .collect();
            assert_eq!(ids, ["d1", "d2"]);
        }
        other => panic!("expected a doctor report, got {other:?}"),
    }
}
