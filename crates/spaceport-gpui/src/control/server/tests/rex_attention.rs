// ABOUTME: Check the attention inbox as a reader over the socket sees it.
// ABOUTME: Keep the listing, the two settlements and an unknown event apart.
use super::*;
use crate::control::protocol::RexOp;
use crate::rex::attention::{Attention, Inbox};
use crate::rex::fleet;
use serde_json::Value;
use spaceport_rex_client::State as RexState;

/// One verified device whose one block reports one blocked child.
fn device() -> fleet::Device {
    fleet::Device {
        target: Some("lab".into()),
        state: crate::rex::Health::Live,
        failure: None,
        observed_at: Some(1_700_000_000),
        sessions: 1,
        agents: vec![fleet::Agent {
            session_id: "s".into(),
            block_id: "a".into(),
            name: None,
            label: "build".into(),
            session: "web".into(),
            state: RexState::Blocked,
            reported: true,
            detached: false,
            updated_at: Some(1_700_000_000),
            reports: vec![fleet::Report {
                id: "build/approve".into(),
                kind: Some("permission".into()),
                state: RexState::Blocked,
                title: None,
                reason: Some("waiting for approval".into()),
                updated_at: Some(1_700_000_000),
                app: None,
                owner: None,
                progress: None,
                unknown: Default::default(),
            }],
        }],
    }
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

    /// One `rex` request answered by the app, as a reader over the socket sees
    /// it.
    fn ask(&mut self, op: RexOp, cx: &mut gpui::TestAppContext) -> Response {
        let path = self.address.path.clone();
        let request = Request::Rex(call(op));
        let caller = std::thread::spawn(move || socket::call(&path, &request));
        let incoming = self.server.next().unwrap();
        let state = &mut self.state;
        cx.update(|cx| serve(incoming, state, cx));
        caller.join().unwrap().unwrap()
    }
}

fn inbox() -> RexOp {
    RexOp::Attention {
        query: None,
        target: None,
        unread: false,
        history: false,
        snoozed: false,
    }
}

fn reply(response: Response) -> Value {
    match response {
        Response::Rex { reply } => reply,
        other => panic!("expected an attention answer, got {other:?}"),
    }
}

#[gpui::test]
fn a_launch_without_an_inbox_says_rex_is_off(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    assert!(matches!(
        app.ask(inbox(), cx),
        Response::Error {
            code: ErrorCode::Unsupported,
            ..
        }
    ));
}

#[gpui::test]
fn the_listing_names_the_event_and_settling_it_answers_with_the_event(
    cx: &mut gpui::TestAppContext,
) {
    let mut app = App::new();
    cx.update(|cx| {
        cx.set_global(Attention::default());
        Attention::note(cx, device(), None);
    });
    let listing = reply(app.ask(inbox(), cx));
    assert_eq!(listing["schema"], "rex.attention.v1");
    assert_eq!(listing["unread"], 1);
    assert_eq!(listing["items"][0]["target"], "lab");
    assert_eq!(listing["items"][0]["state"], "blocked");
    assert_eq!(listing["items"][0]["report_id"], "build/approve");
    let id = listing["items"][0]["id"].as_str().unwrap().to_owned();

    // Acknowledging answers with the event as it now stands, and leaves
    // nothing unread behind.
    let settled = reply(app.ask(RexOp::Acknowledge { id: id.clone() }, cx));
    assert_eq!(settled["schema"], "rex.attention.v1");
    assert_eq!(settled["unread"], 0);
    assert!(settled["item"]["acknowledged_at"].is_number());
    assert_eq!(settled["item"]["id"], id);

    // Snoozing answers with the deadline it holds the event to.
    let snoozed = reply(app.ask(
        RexOp::Snooze {
            id: id.clone(),
            seconds: 600,
        },
        cx,
    ));
    assert!(snoozed["item"]["snoozed_until"].is_number());

    // An event nothing keeps is refused rather than answered with an empty
    // receipt.
    assert!(matches!(
        app.ask(RexOp::Acknowledge { id: "nope".into() }, cx),
        Response::Error {
            code: ErrorCode::NotFound,
            ..
        }
    ));
}

#[gpui::test]
fn a_fresh_instance_leaves_attention_history_and_current_rows_separate(
    cx: &mut gpui::TestAppContext,
) {
    let mut app = App::new();
    cx.update(|cx| {
        cx.set_global(Attention::default());
        Attention::note(cx, device(), None);
        // The device answers again as a fresh instance with no reporting
        // terminal: its current fleet has no agents.
        let mut monitor = crate::rex::Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.register(cx);
    });
    let fleet = match app.ask(RexOp::Agents {}, cx) {
        Response::Rex { reply } => reply,
        other => panic!("expected a fleet answer, got {other:?}"),
    };
    assert_eq!(fleet["devices"][0]["target"], "lab");
    assert_eq!(fleet["devices"][0]["agents"], serde_json::json!([]));
    // The event from before the restart is still history, not a current row.
    let listing = reply(app.ask(inbox(), cx));
    assert_eq!(listing["unread"], 1);
    assert_eq!(listing["items"][0]["block_id"], "a");
    assert_eq!(listing["items"][0]["report_id"], "build/approve");
}

#[gpui::test]
fn the_listing_carries_a_gap_apart_from_the_events_and_it_settles_nothing(
    cx: &mut gpui::TestAppContext,
) {
    let mut app = App::new();
    let at = 1_700_000_000;
    let mut gapped = Inbox::default();
    let mut first = device();
    gapped.observe_instance(&first, "one", at);
    first.agents[0].block_id = "b".into();
    first.agents[0].reports[0].id = "build/other".into();
    gapped.observe_instance(&first, "two", at + 60);
    assert_eq!(gapped.gaps().len(), 1, "the fresh instance marked a gap");
    cx.update(|cx| {
        cx.set_global(Attention::seeded(gapped));
    });
    let listing = reply(app.ask(inbox(), cx));
    assert_eq!(listing["gaps"].as_array().unwrap().len(), 1);
    assert_eq!(listing["gaps"][0]["target"], "lab");
    assert_eq!(listing["gaps"][0]["from"], at);
    assert_eq!(listing["gaps"][0]["to"], at + 60);
    // A gap is not an event: it has no ID to settle, so no command finds one.
    assert!(matches!(
        app.ask(RexOp::Acknowledge { id: "gap".into() }, cx),
        Response::Error {
            code: ErrorCode::NotFound,
            ..
        }
    ));
}
