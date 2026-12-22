// ABOUTME: Check what `rex watch` prints for a fleet that changed, and how a reader resumes.
// ABOUTME: Keep added, changed and gone rows apart, and a cursor that cannot continue explicit.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-13: fixtures and assertions must fail on unexpected errors"
)]
use super::super::super::{exit, status};
use super::*;
use std::cell::RefCell;

/// One agent row of a device, as the app reports it.
fn agent(session: &str, block: &str, state: &str) -> Value {
    json!({
        "session_id": session, "block_id": block, "name": "pi", "label": block,
        "session": "web", "state": state, "reported": true, "detached": false,
        "updated_at": 99, "reports": []
    })
}

/// One device of a fleet, with the agents it holds.
fn device(target: Option<&str>, state: &str, agents: Vec<Value>) -> Value {
    json!({
        "target": target, "state": state, "observed_at": 42,
        "sessions": 1, "agents": agents
    })
}

/// A fleet of the devices `devices` names.
fn fleet(devices: Vec<Value>) -> Fleet {
    Fleet::deserialize(json!({ "devices": devices })).unwrap()
}

/// The cursor `instance`'s revision `seq` writes.
fn cursor(instance: u64, seq: u64) -> Cursor {
    Cursor {
        instance: Some(instance),
        seq,
    }
}

#[test]
fn a_reader_with_nothing_gets_every_row_first() {
    let fleet = fleet(vec![device(
        Some("lab"),
        "live",
        vec![agent("s", "a", "blocked")],
    )]);
    assert_eq!(
        changes(None, &fleet)
            .iter()
            .map(|change| change.text(cursor(7, 3)))
            .collect::<Vec<_>>(),
        [
            "7:3  lab  live  1 session  observed 42",
            "7:3  lab  blocked  s/a  pi · a · web"
        ]
    );
}

#[test]
fn an_agent_that_changed_is_one_row_and_the_rest_stay_quiet() {
    let before = fleet(vec![device(
        Some("lab"),
        "live",
        vec![agent("s", "a", "working"), agent("s", "b", "idle")],
    )]);
    let after = fleet(vec![device(
        Some("lab"),
        "live",
        vec![agent("s", "a", "blocked"), agent("s", "b", "idle")],
    )]);
    assert_eq!(
        changes(Some(&before), &after)
            .iter()
            .map(|change| change.text(cursor(7, 4)))
            .collect::<Vec<_>>(),
        ["7:4  lab  blocked  s/a  pi · a · web"]
    );
    // The same fleet twice differs in nothing, so a wake that saw a
    // connection change cannot reprint a row that did not.
    assert!(changes(Some(&after), &after).is_empty());
}

#[test]
fn a_reader_that_missed_a_wake_sees_the_difference_it_missed() {
    // The app changed twice while the reader printed nothing: what it gets is
    // the difference between the last fleet it printed and the one that
    // arrived, so no row is reported twice and none is dropped.
    let before = fleet(vec![device(
        Some("lab"),
        "live",
        vec![agent("s", "a", "working"), agent("s", "b", "working")],
    )]);
    let after = fleet(vec![device(
        Some("lab"),
        "live",
        vec![agent("s", "a", "blocked"), agent("s", "c", "working")],
    )]);
    assert_eq!(
        changes(Some(&before), &after)
            .iter()
            .map(|change| change.text(cursor(5, 6)))
            .collect::<Vec<_>>(),
        [
            "5:6  lab  blocked  s/a  pi · a · web",
            "5:6  lab  working  s/c  pi · c · web",
            "5:6  lab  gone  s/b",
        ]
    );
}

#[test]
fn a_host_that_went_lists_its_agents_before_itself() {
    let before = fleet(vec![device(
        Some("lab"),
        "live",
        vec![agent("s", "a", "working")],
    )]);
    let after = fleet(vec![]);
    let rows = changes(Some(&before), &after);
    assert_eq!(
        rows.iter()
            .map(|change| change.text(cursor(7, 5)))
            .collect::<Vec<_>>(),
        ["7:5  lab  gone  s/a", "7:5  lab  gone"]
    );
    assert_eq!(rows[0].json(cursor(7, 5))["change"], "agent_gone");
    assert_eq!(rows[1].json(cursor(7, 5))["change"], "device_gone");
}

#[test]
fn two_hosts_that_share_ids_keep_their_rows_apart() {
    // One session and block ID, on two devices: a row is named by its device
    // as well, so a change on one is not a change on the other.
    let before = fleet(vec![
        device(Some("lab"), "live", vec![agent("s", "a", "working")]),
        device(Some("office"), "live", vec![agent("s", "a", "working")]),
    ]);
    let after = fleet(vec![
        device(Some("lab"), "live", vec![agent("s", "a", "working")]),
        device(Some("office"), "live", vec![agent("s", "a", "blocked")]),
    ]);
    let rows = changes(Some(&before), &after);
    assert_eq!(
        rows.iter()
            .map(|change| change.text(cursor(9, 2)))
            .collect::<Vec<_>>(),
        ["9:2  office  blocked  s/a  pi · a · web"]
    );
    assert_eq!(rows[0].json(cursor(9, 2))["device"], "office");
}

#[test]
fn a_window_surface_with_no_target_is_a_row_of_its_own() {
    let before = fleet(vec![device(Some("lab"), "live", vec![])]);
    let after = fleet(vec![
        device(None, "connecting", vec![agent("s", "a", "working")]),
        device(Some("lab"), "live", vec![]),
    ]);
    let rows = changes(Some(&before), &after);
    assert_eq!(
        rows.iter()
            .map(|change| change.text(cursor(1, 1)))
            .collect::<Vec<_>>(),
        [
            "1:1  -  connecting  1 session  observed 42",
            "1:1  -  working  s/a  pi · a · web",
        ]
    );
    // JSON keeps the missing target exactly: null, not a name a host could
    // have.
    assert_eq!(rows[0].json(cursor(1, 1))["device"], Value::Null);
}

#[test]
fn a_changed_connection_is_a_row_of_its_own() {
    let before = fleet(vec![device(Some("lab"), "live", vec![])]);
    let after = fleet(vec![device(Some("lab"), "stale", vec![])]);
    assert_eq!(
        changes(Some(&before), &after)
            .iter()
            .map(|change| change.text(cursor(2, 8)))
            .collect::<Vec<_>>(),
        ["2:8  lab  stale  1 session  observed 42"]
    );
}

#[test]
fn a_resnapshot_line_names_why_the_reader_cannot_resume() {
    for (reason, word) in [
        (Discontinuity::AppRestarted, "app_restarted"),
        (Discontinuity::UnknownRevision, "unknown_revision"),
    ] {
        let change = Change::Resnapshot(reason);
        assert_eq!(
            change.text(cursor(3, 9)),
            format!("3:9  resnapshot  {word}")
        );
        let line = change.json(cursor(3, 9));
        assert_eq!(line["change"], "resnapshot");
        assert_eq!(line["reason"], word);
        assert_eq!(line["cursor"], "3:9");
    }
}

#[test]
fn every_line_carries_its_schema_and_cursor_without_a_terminal_escape() {
    let fleet = fleet(vec![device(
        Some("lab\u{1b}[31m"),
        "live",
        vec![agent("s", "a\u{9b}", "blocked")],
    )]);
    for change in changes(None, &fleet) {
        let line = json_line(&change.json(cursor(4, 2)));
        assert!(!line.contains(crate::notifications::unsafe_char), "{line}");
        let value = serde_json::from_str::<Value>(&line).unwrap();
        assert_eq!(value["schema"], LINE);
        assert_eq!(value["cursor"], "4:2");
    }
    // Text for a person drops the escapes the line carried.
    for row in changes(None, &fleet) {
        let text = row.text(cursor(4, 2));
        assert!(
            !text.contains('\u{1b}') && !text.contains('\u{9b}'),
            "{text}"
        );
    }
}

// What the app answers, in the order it answers it, for a test of the loop.
thread_local! {
    static SCRIPT: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
}

/// Answers the next scripted wake, and refuses once the script runs out.
fn scripted(_: &Request) -> crate::Result<Response> {
    let next = SCRIPT.with_borrow_mut(|script| {
        if script.is_empty() {
            None
        } else {
            Some(script.remove(0))
        }
    });
    match next {
        Some(reply) => Ok(Response::Rex { reply }),
        None => Err(crate::Error::from(crate::control::Error::Rejected {
            code: ErrorCode::Unsupported,
            message: "Rex observation is disabled".into(),
        })),
    }
}

/// A wake of `devices` at `seq`, continuing the cursor before it unless the
/// caller says otherwise.
fn wake(devices: Vec<Value>, seq: u64, discontinuity: Option<&str>) -> Value {
    let mut document = json!({
        "schema": SCHEMA,
        "next": format!("7:{seq}"),
        "devices": devices,
    });
    if let Some(reason) = discontinuity {
        document["discontinuity"] = json!(reason);
    }
    document
}

/// The exit status the loop ended with, which is a wake the app refused.
fn refusal(result: &crate::Result<Output>) -> u8 {
    match result {
        Err(error) => status(error),
        Ok(_) => panic!("the loop answered without an error"),
    }
}

/// Runs the loop against the scripted app, which refuses once it is done.
/// A watch recovers no saved device here: the app's fleet is all it reads.
fn watch_after(
    after: Option<Cursor>,
    json: bool,
    script: Vec<Value>,
) -> (String, crate::Result<Output>) {
    SCRIPT.with_borrow_mut(|script_now| *script_now = script);
    let context = Context {
        transport: scripted,
        ..Context::new(false, None)
    };
    let mut recovered = recover::Recovering::none();
    let mut out = Vec::new();
    let result = follow(after, 30, json, &mut out, &context, &mut recovered);
    (String::from_utf8(out).unwrap(), result)
}

fn watch(json: bool, script: Vec<Value>) -> (String, crate::Result<Output>) {
    watch_after(None, json, script)
}

#[test]
fn the_loop_prints_the_rows_of_each_wake_and_stops_with_the_app() {
    let (printed, result) = watch(
        true,
        vec![
            wake(
                vec![device(
                    Some("lab"),
                    "live",
                    vec![agent("s", "a", "working")],
                )],
                1,
                None,
            ),
            wake(
                vec![device(
                    Some("lab"),
                    "live",
                    vec![agent("s", "a", "blocked")],
                )],
                2,
                None,
            ),
        ],
    );
    let lines: Vec<Value> = printed
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 3, "{printed}");
    let instance = instance();
    assert_eq!(
        lines
            .iter()
            .map(|line| line["cursor"].clone())
            .collect::<Vec<_>>(),
        [
            json!(format!("{instance}:1")),
            json!(format!("{instance}:1")),
            json!(format!("{instance}:2")),
        ]
    );
    assert_eq!(lines[2]["change"], "agent");
    assert_eq!(lines[2]["agent"]["state"], "blocked");
    // The app refused the third wake, which is how a stream ends.
    assert_eq!(refusal(&result), exit::UNSUPPORTED);
}

#[test]
fn a_resumed_stream_that_cannot_continue_reprints_every_row() {
    let instance = instance();
    // A cursor another watch printed cannot be continued: the reader gets a
    // resnapshot line and then every row again.
    let from = Cursor {
        instance: Some(instance.wrapping_add(1)),
        seq: 4,
    };
    let (printed, result) = watch_after(
        Some(from),
        false,
        vec![wake(
            vec![device(
                Some("lab"),
                "live",
                vec![agent("s", "a", "blocked")],
            )],
            4,
            None,
        )],
    );
    let cursor = format!("{instance}:1");
    assert_eq!(
        printed.lines().collect::<Vec<_>>(),
        [
            format!("{cursor}  resnapshot  app_restarted"),
            format!("{cursor}  lab  live  1 session  observed 42"),
            format!("{cursor}  lab  blocked  s/a  pi · a · web"),
        ]
    );
    assert_eq!(refusal(&result), exit::UNSUPPORTED);
}

#[test]
fn a_revision_this_watch_never_handed_out_is_not_continued() {
    let instance = instance();
    let from = Cursor {
        instance: Some(instance),
        seq: 9,
    };
    let (printed, result) = watch_after(
        Some(from),
        false,
        vec![wake(vec![device(Some("lab"), "live", vec![])], 9, None)],
    );
    assert_eq!(
        printed.lines().collect::<Vec<_>>(),
        [
            format!("{instance}:1  resnapshot  unknown_revision"),
            format!("{instance}:1  lab  live  1 session  observed 42"),
        ]
    );
    assert_eq!(refusal(&result), exit::UNSUPPORTED);
}

#[test]
fn a_cursor_within_this_run_is_continued() {
    let (printed, result) = watch_after(
        Some(Cursor {
            instance: None,
            seq: 0,
        }),
        false,
        vec![wake(vec![device(Some("lab"), "live", vec![])], 1, None)],
    );
    // The cursor is this run's own first revision, so it continues: the first
    // wake prints the rows there were, with no resnapshot line.
    assert_eq!(
        printed.lines().collect::<Vec<_>>(),
        [format!(
            "{}:1  lab  live  1 session  observed 42",
            instance()
        )]
    );
    assert_eq!(refusal(&result), exit::UNSUPPORTED);
}

#[test]
fn an_app_of_another_version_is_unsupported_not_a_stream() {
    for reply in [
        json!({ "schema": "rex.fleet.v9", "next": "7:1", "devices": [] }),
        json!({ "schema": SCHEMA, "devices": [] }),
    ] {
        let (printed, result) = watch(true, vec![reply]);
        assert_eq!(printed, "");
        assert_eq!(refusal(&result), exit::UNSUPPORTED);
    }
}

#[test]
fn the_merged_fleet_keeps_the_apps_row_for_a_device_it_holds() {
    // The app holds `lab`, so its row is the one printed; a device the watch
    // recovered that the app does not hold is added beside it.
    let app = fleet(vec![device(Some("lab"), "stale", vec![])]).devices;
    let recovered = fleet(vec![
        device(Some("lab"), "live", vec![]),
        device(Some("studio"), "live", vec![]),
    ])
    .devices;
    let merged = merge(&app, recovered.iter());
    assert_eq!(
        merged
            .devices
            .iter()
            .map(|row| (row.target.as_deref(), row.state))
            .collect::<Vec<_>>(),
        [(Some("lab"), Health::Stale), (Some("studio"), Health::Live)]
    );
}

#[test]
fn the_targets_the_app_holds_are_those_its_fleet_names() {
    let app = fleet(vec![
        device(Some("lab"), "live", vec![]),
        device(None, "connecting", vec![]),
    ]);
    assert_eq!(
        held(&app.devices),
        BTreeSet::from(["lab".to_owned()]),
        "a window's own surface holds no saved device"
    );
}

#[test]
fn the_apps_watch_request_parks_briefly_while_a_device_recovers() {
    assert_eq!(park_for(300, false), 300, "nothing recovers: the full wait");
    assert_eq!(park_for(300, true), RESCAN, "a device recovers: one rescan");
    assert_eq!(park_for(1, true), 1, "a shorter wait is kept");
}
