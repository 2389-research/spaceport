// ABOUTME: Check that one record read twice is one event, and a later one is not.
// ABOUTME: Keep shared agent IDs on two hosts apart.
use super::*;

#[test]
fn a_reconnect_reading_the_same_record_keeps_one_event() {
    let mut inbox = Inbox::default();
    assert_eq!(inbox.observe(&blocked("lab", NOW), NOW), 1);
    // The same report, read again after the device reconnected.
    assert_eq!(inbox.observe(&blocked("lab", NOW), NOW + 60), 0);
    let [item] = inbox.items() else {
        panic!("expected one event, got {:?}", inbox.items().len());
    };
    assert_eq!((item.first_seen, item.last_seen), (NOW, NOW + 60));
    assert_eq!(item.target, "lab");
    assert_eq!(item.report_id, "build/approve");
    assert_eq!(item.state, State::Blocked);
    assert_eq!(item.reason.as_deref(), Some("waiting"));
}

#[test]
fn the_same_agent_failing_later_is_a_second_event() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    assert_eq!(inbox.observe(&blocked("lab", NOW + 300), NOW + 300), 1);
    assert_eq!(inbox.items().len(), 2);
    // The words are the same; the server's own timestamp tells them apart.
    let stamps: Vec<Option<u64>> = inbox.items().iter().map(|item| item.observed_at).collect();
    assert_eq!(stamps, [Some(NOW), Some(NOW + 300)]);
}

#[test]
fn a_state_change_on_the_same_report_is_a_second_event() {
    let mut inbox = Inbox::default();
    let failing = device(
        "lab",
        vec![agent(
            "a",
            vec![report("build", State::Error, NOW, "compile failed")],
        )],
    );
    let finished = device(
        "lab",
        vec![agent(
            "a",
            vec![report("build", State::Done, NOW, "compile failed")],
        )],
    );
    assert_eq!(inbox.observe(&failing, NOW), 1);
    assert_eq!(inbox.observe(&finished, NOW), 1);
}

#[test]
fn identical_agent_ids_on_two_devices_stay_two_events() {
    let mut inbox = Inbox::default();
    assert_eq!(inbox.observe(&blocked("a@lab", NOW), NOW), 1);
    assert_eq!(inbox.observe(&blocked("b@lab", NOW), NOW), 1);
    let [first, second] = inbox.items() else {
        panic!("expected two events, got {:?}", inbox.items().len());
    };
    assert_eq!(
        (first.target.as_str(), second.target.as_str()),
        ("a@lab", "b@lab")
    );
    assert_eq!(
        (first.session_id.as_str(), first.block_id.as_str()),
        (second.session_id.as_str(), second.block_id.as_str())
    );
    assert_ne!(first.id, second.id);
}

#[test]
fn a_finished_agent_is_kept_and_a_working_one_is_not() {
    let mut inbox = Inbox::default();
    let working = device(
        "lab",
        vec![agent(
            "a",
            vec![report("build", State::Working, NOW, "compiling")],
        )],
    );
    assert_eq!(inbox.observe(&working, NOW), 0);
    let finished = device(
        "lab",
        vec![agent("a", vec![report("build", State::Done, NOW, "done")])],
    );
    assert_eq!(inbox.observe(&finished, NOW), 1);
    assert_eq!(inbox.items()[0].state, State::Done);
}

#[test]
fn a_blocked_child_under_an_idle_parent_keeps_the_child_that_holds_it() {
    let mut inbox = Inbox::default();
    let parent = device(
        "lab",
        vec![agent(
            "a",
            vec![
                report("build", State::Idle, NOW, "waiting for work"),
                report("build/approve", State::Blocked, NOW + 1, "approve rm -rf"),
            ],
        )],
    );
    assert_eq!(inbox.observe(&parent, NOW), 1);
    let [item] = inbox.items() else {
        panic!("expected one event, got {:?}", inbox.items().len());
    };
    assert_eq!(item.report_id, "build/approve");
    // The pane is the parent block, which is where a reader jumps to.
    assert_eq!(item.block_id, "a");
}

#[test]
fn a_terminal_that_reports_nothing_keeps_nothing() {
    let mut inbox = Inbox::default();
    assert_eq!(
        inbox.observe(&device("lab", vec![agent("a", Vec::new())]), NOW),
        0
    );
    assert!(inbox.items().is_empty());
}

#[test]
fn a_fresh_server_instance_keeps_history_without_fabricating_current_rows() {
    let mut inbox = Inbox::default();
    assert_eq!(inbox.observe(&blocked("lab", NOW), NOW), 1);
    // The same target answers as a fresh instance with a different terminal:
    // the old row does not carry over into what the device reports now.
    let fresh = device(
        "lab",
        vec![agent(
            "b",
            vec![report("tests", State::Done, NOW + 60, "finished")],
        )],
    );
    assert_eq!(inbox.observe(&fresh, NOW + 60), 1);
    // The history keeps the event from before the restart, and the fresh
    // reading did not re-report it: its last_seen stays at the old reading.
    let history = inbox.select(
        &Filter {
            history: true,
            ..Filter::default()
        },
        NOW + 60,
    );
    assert_eq!(history.items.len(), 2);
    let old = history
        .items
        .iter()
        .find(|item| item.block_id == "a")
        .unwrap_or_else(|| panic!("the event before the restart stays in history"));
    assert_eq!(old.report_id, "build/approve");
    assert_eq!(old.last_seen, NOW);
    let new = history
        .items
        .iter()
        .find(|item| item.block_id == "b")
        .unwrap_or_else(|| panic!("the fresh instance's report is a new event"));
    assert_eq!(new.report_id, "tests");
    assert_eq!(new.last_seen, NOW + 60);
}
