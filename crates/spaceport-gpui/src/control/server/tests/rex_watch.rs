// ABOUTME: Check what a `rex watch` reader is told, and when the app answers it.
// ABOUTME: Keep a parked reader, a changed fleet and a cursor from another run apart.
use super::*;
use crate::control::Cursor;
use crate::control::protocol::RexOp;
use serde_json::Value;

/// A roster of one session whose one block reports `state`.
fn roster(state: &str) -> crate::rex::Observation {
    let bytes = serde_json::to_vec(&serde_json::json!({
        "account":"guest","api_revision":31,"endpoint":"unix:///demo",
        "host_id":"host","instance_id":"i","rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[{"session_id":"s","label":"web","member_count":0,"revision":3,
            "blocks":[{"block_id":"a","label":"build",
                "creator_name":"com.superlogical.terminal",
                "window_id":"w","layer_id":"l",
                "status":{"records":[{"id":"a","state":state,"updated_at":"2026-12-13T15:44:32Z"}]}}]}]
    }))
    .unwrap();
    crate::rex::Observation::prepare(&spaceport_rex_client::Roster::decode(&bytes).unwrap())
        .unwrap()
}

/// A device under the target `lab` whose one terminal reports `state`.
fn device(state: &str) -> crate::rex::Monitor {
    let mut monitor = crate::rex::Monitor::alongside_herdr();
    monitor.device = Some("lab".into());
    monitor.publish(roster(state));
    monitor
}

/// The fleet document one watch answer carries.
fn document(response: Response) -> Value {
    match response {
        Response::Rex { reply } => reply,
        other => panic!("expected a fleet document, got {other:?}"),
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
        let server = socket::Server::bind(&address.path).unwrap();
        Self {
            address,
            server,
            state: State::default(),
        }
    }

    /// One watch answered by the app, as a reader over the socket sees it.
    fn wake(&mut self, watch: RexOp, cx: &mut gpui::TestAppContext) -> Response {
        let path = self.address.path.clone();
        let request = Request::Rex(call(watch));
        let caller = std::thread::spawn(move || socket::call(&path, &request));
        let incoming = self.server.next().unwrap();
        let state = &mut self.state;
        cx.update(|cx| serve(incoming, state, cx));
        caller.join().unwrap().unwrap()
    }
}

/// A watch resuming after `next`, the cursor an earlier answer carried.
fn resume(next: &str, wait_seconds: u64) -> RexOp {
    let cursor: Cursor = next.parse().unwrap();
    RexOp::Watch {
        after: Some(cursor.seq),
        instance: cursor.instance,
        wait_seconds,
    }
}

#[gpui::test]
fn a_reader_with_no_cursor_is_told_every_row_at_once(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    cx.update(|cx| cx.set_global(device("working")));
    let answer = document(app.wake(
        RexOp::Watch {
            after: None,
            instance: None,
            wait_seconds: 30,
        },
        cx,
    ));
    assert_eq!(answer["schema"], "rex.fleet.v1");
    assert_eq!(answer["devices"][0]["target"], "lab");
    assert_eq!(answer["devices"][0]["agents"][0]["state"], "working");
    // Resuming needs no discontinuity: nothing came before this fleet.
    assert!(answer.get("discontinuity").is_none());
    assert!(
        answer["next"]
            .as_str()
            .is_some_and(|next| next.contains(':'))
    );
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_parked_reader_is_answered_only_when_the_fleet_changes(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    cx.update(|cx| cx.set_global(device("working")));
    let first = document(app.wake(
        RexOp::Watch {
            after: None,
            instance: None,
            wait_seconds: 30,
        },
        cx,
    ));
    let next = first["next"].as_str().unwrap().to_owned();

    // A reader that names the revision it has waits for the next one.
    let path = app.address.path.clone();
    let request = Request::Rex(call(resume(&next, 30)));
    let caller = std::thread::spawn(move || socket::call(&path, &request));
    let incoming = app.server.next().unwrap();
    let state = &mut app.state;
    cx.update(|cx| serve(incoming, state, cx));
    cx.update(|cx| app.state.watches.serve(cx));
    assert_eq!(app.state.watches.0.len(), 1, "nothing changed yet");

    // What answers it is the fleet it watches changing.
    cx.update(|cx| cx.set_global(device("blocked")));
    cx.update(|cx| app.state.watches.serve(cx));
    assert!(app.state.watches.0.is_empty());
    let answer = document(caller.join().unwrap().unwrap());
    assert!(answer.get("discontinuity").is_none());
    assert_eq!(answer["devices"][0]["agents"][0]["state"], "blocked");
    assert_ne!(answer["next"], Value::String(next));
}

#[gpui::test]
fn a_cursor_from_another_run_is_told_so_rather_than_continued(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    cx.update(|cx| cx.set_global(device("working")));
    let answer = document(app.wake(
        RexOp::Watch {
            after: Some(3),
            instance: Some(1),
            wait_seconds: 30,
        },
        cx,
    ));
    assert_eq!(answer["discontinuity"], "app_restarted");
    // The fleet arrives whole, so the reader needs nothing from before.
    assert_eq!(answer["devices"][0]["agents"][0]["state"], "working");
    assert!(app.state.watches.0.is_empty(), "answered at once");
}

#[gpui::test]
fn a_revision_this_run_never_handed_out_is_not_continued(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    cx.update(|cx| cx.set_global(device("working")));
    let first = document(app.wake(
        RexOp::Watch {
            after: None,
            instance: None,
            wait_seconds: 30,
        },
        cx,
    ));
    let next: Cursor = first["next"].as_str().unwrap().parse().unwrap();
    let answer = document(app.wake(
        RexOp::Watch {
            after: Some(next.seq + 10),
            instance: next.instance,
            wait_seconds: 30,
        },
        cx,
    ));
    assert_eq!(answer["discontinuity"], "unknown_revision");
}

#[gpui::test]
fn a_window_with_no_rex_surface_refuses_to_watch(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    let answer = app.wake(
        RexOp::Watch {
            after: None,
            instance: None,
            wait_seconds: 30,
        },
        cx,
    );
    assert!(matches!(
        answer,
        Response::Error {
            code: ErrorCode::Unsupported,
            ..
        }
    ));
}
