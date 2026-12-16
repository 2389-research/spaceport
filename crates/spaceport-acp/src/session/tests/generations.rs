//! A chat's conversation changing under it: the agent starting, which is the
//! only wait with a deadline, and the generations that replace one another,
//! where a stale request, approval or cursor is refused rather than carried
//! into the conversation that replaced it.
//!
//! | Journey | Test |
//! | --- | --- |
//! | Handshake never answered | `an_unanswered_handshake_is_reported_and_leaves_the_queue_for_the_next_prompt` |
//! | Answer to a startup it gave up on | `an_answer_to_a_handshake_the_session_gave_up_on_changes_nothing` |
//! | Nothing to wait for | `a_ready_session_is_waited_on_by_no_deadline` |
//! | A running turn is never bounded | `a_running_turn_is_never_bounded` |
//! | Retry after a stall | `a_stalled_start_goes_out_once_when_the_next_prompt_starts_the_agent_again` |
//! | Stall in a chat that cannot restart | `a_chat_that_cannot_start_again_names_the_prompts_the_stall_left_queued` |
//! | Session it was asked to continue | `an_unanswered_session_load_is_reported_and_the_next_prompt_continues_it` |
//! | Cursor from before the restart | `a_client_that_was_away_when_the_conversation_restarted_is_given_a_snapshot` |
//! | Cursor past the restart | `a_client_that_kept_up_through_a_restart_is_replayed_not_snapshotted` |
//! | Cursor at the boundary | `a_client_at_the_last_change_before_the_conversation_restarted_is_given_a_snapshot` |
//! | Snapshot applied late | `a_snapshot_applied_after_the_conversation_restarted_still_reconciles` |
//! | Late approval | `an_approval_asked_before_the_conversation_restarted_is_withdrawn_and_refused` |
//! | Stale settings change | `a_setting_change_the_earlier_generation_never_answered_changes_nothing` |
//! | Two clients across a restart | `two_clients_see_one_conversation_across_a_restart` |

use super::*;
use spaceport_chat_protocol::Replica;

use crate::session::tests::fault_matrix::{
    acks, last_ack, prompt_command, prompt_texts, queued_text, reset, user_text,
};
use crate::session::tests::reconnect::follow;

/// The conversation's session in a fixture harness.
const CLEARED: &str = "b9d639a6-cea2-4263-878e-dac17ed4a3a7";

/// The moment the session stops waiting for the startup request it sent.
fn startup_deadline(host: &Harness) -> u64 {
    host.session
        .wake_at()
        .expect("a startup request is waited for")
}

/// Reports the session's own clock reaching that moment, as the run loop does.
fn pass_deadline(host: &mut Harness) {
    let now_ms = startup_deadline(host);
    host.input(Input::Deadline { now_ms });
}

/// The notice a stall leaves, which names what the agent never answered.
fn stall_notice(host: &Harness) -> String {
    let (_, text) = host
        .notices()
        .into_iter()
        .find(|(_, text)| text.contains("did not answer"))
        .expect("the stall is reported");
    text
}

/// What the provider was told about one of its own requests, since the last
/// drain.
fn answers_to(host: &Harness, request: i64) -> Vec<Value> {
    host.sent()
        .into_iter()
        .filter(|message| message["id"] == request && message.get("result").is_some())
        .collect()
}

/// The prompt requests the provider received since the last drain: the id each
/// turn ends by, and the text it carries.
fn prompted(host: &Harness) -> Vec<(i64, String)> {
    host.sent()
        .into_iter()
        .filter(|message| message["method"] == "session/prompt")
        .filter_map(|message| {
            Some((
                message["id"].as_i64()?,
                message["params"]["prompt"][0]["text"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

#[test]
fn an_unanswered_handshake_is_reported_and_leaves_the_queue_for_the_next_prompt() {
    let mut host = harness_with(config());
    host.session.start();
    host.command(1, prompt_command("early"));
    assert_eq!(last_ack(&host), None);
    assert_eq!(
        queued_text(&host),
        ["early"],
        "it waits while the session opens"
    );
    assert_eq!(host.transcript().status, Status::Starting);

    pass_deadline(&mut host);

    let Status::Exited { message, restarts } = host.transcript().status.clone() else {
        panic!("a startup the agent never answered is not left Starting");
    };
    assert!(restarts, "a prompt starts the agent again");
    assert!(message.contains("the handshake"), "{message}");
    assert!(
        stall_notice(&host).contains("What it received is unknown"),
        "{}",
        stall_notice(&host)
    );
    assert_eq!(
        queued_text(&host),
        ["early"],
        "the prompt is kept, not lost"
    );
    assert!(host.transcript().turn.is_none());
    assert_eq!(
        host.reports.borrow().last(),
        Some(&Activity::Idle),
        "nothing is left Starting or Working"
    );
    assert!(host.again().is_none(), "nothing is started again by itself");
    assert_eq!(host.session.wake_at(), None, "nothing is waited for now");
}

#[test]
fn an_answer_to_a_handshake_the_session_gave_up_on_changes_nothing() {
    let mut host = harness_with(config());
    host.session.start();
    let initialize = host.last_request("initialize")["id"]
        .as_i64()
        .expect("the handshake names its id");
    pass_deadline(&mut host);
    let status = host.transcript().status.clone();

    // The handshake arrives after the session stopped waiting for it: it is
    // not a session this chat is opening, so it opens none, and the prompt it
    // never took is not replayed into it.
    host.respond(
        initialize,
        json!({"protocolVersion": 1, "agentCapabilities": {}}),
    );

    assert_eq!(host.transcript().status, status);
    assert!(
        host.sent()
            .iter()
            .all(|message| message["method"] != "session/new"),
        "no session is asked for"
    );
    assert!(prompt_texts(&host).is_empty());
}

#[test]
fn a_ready_session_is_waited_on_by_no_deadline() {
    let host = ready();

    assert_eq!(
        host.session.wake_at(),
        None,
        "an open conversation has nothing on a deadline"
    );
}

#[test]
fn a_running_turn_is_never_bounded() {
    let mut host = ready();
    prompt(&mut host, 1, "think for as long as it takes");
    assert_eq!(host.session.wake_at(), None);
    let entries = host.transcript().entries.len();

    // A clock far past any startup wait reaches a turn that is working: the
    // session has nothing to say about it.
    host.input(Input::Deadline {
        now_ms: now_ms().saturating_add(3_600_000),
    });

    assert_eq!(host.transcript().status, Status::Working);
    assert!(host.transcript().turn.is_some(), "the turn still runs");
    assert_eq!(host.transcript().entries.len(), entries);
    assert!(
        !host
            .notices()
            .iter()
            .any(|(_, text)| text.contains("did not answer")),
        "{:?}",
        host.notices()
    );
    assert_eq!(host.reports.borrow().last(), Some(&Activity::Working));
}

#[test]
fn a_stalled_start_goes_out_once_when_the_next_prompt_starts_the_agent_again() {
    let mut host = harness_with(config());
    host.session.start();
    host.command(1, prompt_command("early"));
    pass_deadline(&mut host);

    host.command(1, prompt_command("after the stall"));
    assert_eq!(
        last_ack(&host),
        None,
        "a chat that can start again takes the prompt"
    );
    assert_eq!(queued_text(&host), ["early", "after the stall"]);
    // It never opened a session, so nothing is continued.
    assert_eq!(host.again(), Some(None));
    assert_eq!(host.transcript().status, Status::Starting);

    let initialize = host.last_request("initialize")["id"]
        .as_i64()
        .expect("the handshake names its id");
    host.respond(
        initialize,
        json!({"protocolVersion": 1, "agentCapabilities": {}}),
    );
    let opened = host.last_request("session/new")["id"]
        .as_i64()
        .expect("the new session names its id");
    host.respond(opened, json!({"sessionId": "s7"}));

    let sent = prompted(&host);
    assert_eq!(
        sent.iter()
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>(),
        ["early"],
        "the oldest prompt goes out alone"
    );
    assert_eq!(host.transcript().queued.len(), 1);
    host.respond(sent[0].0, json!({"stopReason": "end_turn"}));

    let sent = prompted(&host);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1, "after the stall");
    host.respond(sent[0].0, json!({"stopReason": "end_turn"}));

    assert_eq!(user_text(&host), ["early", "after the stall"]);
    assert!(host.transcript().queued.is_empty());
    assert_eq!(host.transcript().status, Status::Idle);
    assert!(prompted(&host).is_empty(), "nothing is sent twice");
    assert_eq!(last_ack(&host), None);
}

#[test]
fn a_chat_that_cannot_start_again_names_the_prompts_the_stall_left_queued() {
    let mut host = harness_with(Config {
        exit_with_agent: true,
        ..config()
    });
    host.session.start();
    host.command(1, prompt_command("keep going"));
    assert_eq!(last_ack(&host), None);

    pass_deadline(&mut host);

    let Status::Exited { restarts, .. } = &host.transcript().status else {
        panic!("a startup the agent never answered is reported");
    };
    assert!(!restarts);
    assert!(host.transcript().queued.is_empty());
    assert!(
        host.notices()
            .iter()
            .any(|(level, text)| *level == NoticeLevel::Warning
                && text.contains("keep going")
                && text.contains("not sent")),
        "{:?}",
        host.notices()
    );

    host.command(1, prompt_command("later"));
    assert_eq!(last_ack(&host), Some(Rejection::NotReady));
    assert!(host.again().is_none(), "nothing is started");
}

#[test]
fn an_unanswered_session_load_is_reported_and_the_next_prompt_continues_it() {
    let mut host = ready();
    host.input(Input::AgentExited {
        code: Some(1),
        stderr: Vec::new(),
    });
    host.command(1, prompt_command("keep going"));
    assert_eq!(host.again(), Some(Some("s1".to_owned())));
    let initialize = host.last_request("initialize")["id"]
        .as_i64()
        .expect("the handshake names its id");
    host.respond(
        initialize,
        json!({"protocolVersion": 1, "agentCapabilities": {"loadSession": true}}),
    );
    let load = host.last_request("session/load");
    assert_eq!(load["params"]["sessionId"], "s1");
    let load = load["id"].as_i64().expect("the load names its id");

    pass_deadline(&mut host);

    let Status::Exited { message, restarts } = host.transcript().status.clone() else {
        panic!("a session the agent never opened is reported");
    };
    assert!(restarts);
    assert!(
        message.contains("the session it was asked to continue"),
        "{message}"
    );
    assert_eq!(queued_text(&host), ["keep going"]);

    // The session it never reported opening changes nothing, and the chat is
    // still the one it was continuing.
    host.respond(load, json!({}));
    assert_eq!(
        host.transcript().status,
        Status::Exited { message, restarts }
    );
    assert!(prompt_texts(&host).is_empty());
    assert_eq!(
        host.transcript().session.as_ref().map(|s| s.id.as_str()),
        Some("s1")
    );

    host.command(1, prompt_command("and again"));
    assert_eq!(
        host.again(),
        Some(Some("s1".to_owned())),
        "the retry continues the session it had open"
    );
}

#[test]
fn a_client_that_was_away_when_the_conversation_restarted_is_given_a_snapshot() {
    let mut host = ready();
    let mut guest = host.connect(1, UNDELIVERED);
    let turn = prompt(&mut host, 0, "hello");
    host.agent_says("hi there");
    host.respond(turn, json!({"stopReason": "end_turn"}));
    guest.pump();
    guest.lost(&mut host);
    let held = guest.session.since().expect("the client holds a position");

    reset(&mut host, "s1", Some(CLEARED));

    guest.session.begin();
    guest.inbox = Some(host.subscribe_bounded(1, false, Some(held), false, UNDELIVERED));
    let delivered = guest.pump();

    assert!(
        delivered
            .iter()
            .any(|message| matches!(message, ServerMessage::Snapshot { .. })),
        "a position from before the restart is answered with what the chat holds now"
    );
    assert_eq!(
        guest.session.transcript(),
        host.transcript(),
        "the conversation above is kept, and nothing else is added"
    );
    assert_eq!(user_text(&host), ["hello"], "the words above are kept once");
    assert_eq!(guest.session.since(), Some(host.session.cursor()));
    assert_eq!(
        host.reports.borrow().last(),
        Some(&Activity::Idle),
        "nothing is left Working"
    );
}

#[test]
fn a_client_at_the_last_change_before_the_conversation_restarted_is_given_a_snapshot() {
    let mut host = ready();
    let mut guest = host.connect(1, UNDELIVERED);
    let turn = prompt(&mut host, 0, "hello");
    host.agent_says("hi there");
    host.respond(turn, json!({"stopReason": "end_turn"}));
    // The position it holds is the last change the chat made before the
    // restart, with nothing from the chat in between: the boundary a snapshot
    // has to cover rather than a replay.
    guest.pump();
    let held = guest.session.since().expect("the client holds a position");
    assert_eq!(held.seq, host.session.cursor().seq, "it is up to date");

    reset(&mut host, "s1", Some(CLEARED));

    let inbox = host.subscribe(2, false, Some(held));
    let delivered = drain(&inbox);
    assert!(
        matches!(delivered.get(1), Some(ServerMessage::Snapshot { .. })),
        "a position at the last change before the restart is answered with what the chat holds now"
    );
    let Some(ServerMessage::Snapshot { transcript, .. }) = delivered.get(1) else {
        panic!("the second message is the snapshot");
    };
    assert_eq!(
        transcript.entries,
        host.transcript().entries,
        "the words above are kept whole"
    );
    assert_eq!(transcript.session, host.transcript().session);
    assert_eq!(user_text(&host), ["hello"], "the words above are kept once");
}

#[test]
fn a_client_that_kept_up_through_a_restart_is_replayed_not_snapshotted() {
    let mut host = ready();
    let mut guest = host.connect(1, UNDELIVERED);
    let turn = prompt(&mut host, 0, "hello");
    host.respond(turn, json!({"stopReason": "end_turn"}));
    guest.pump();

    // The agent starts over in place, in the same session, while the client
    // watches: it applies the changes as they come.
    reset(&mut host, "s1", None);
    assert!(
        guest
            .pump()
            .iter()
            .all(|message| !matches!(message, ServerMessage::Snapshot { .. })),
        "an attached client is sent changes, never a snapshot"
    );
    assert_eq!(guest.session.transcript(), host.transcript());

    // Its position is inside the conversation the chat holds now, so the next
    // connection is replayed rather than resynced whole.
    host.input(Input::Detach(ConnId(1)));
    host.agent_says(" fresh");
    let inbox = host.subscribe(1, false, guest.session.since());
    let delivered = drain(&inbox);
    assert!(
        !delivered
            .iter()
            .any(|message| matches!(message, ServerMessage::Snapshot { .. })),
        "the client kept up: it is replayed"
    );
    for message in delivered {
        guest.session.receive(message).expect("each change follows");
    }
    assert_eq!(guest.session.transcript(), host.transcript());
}

#[test]
fn a_snapshot_applied_after_the_conversation_restarted_still_reconciles() {
    let mut host = ready();
    let turn = prompt(&mut host, 0, "hello");
    host.respond(turn, json!({"stopReason": "end_turn"}));

    // A client with no position is sent the whole conversation; it applies it
    // only once the agent has started over in place.
    let inbox = host.subscribe(3, false, None);
    let taken = drain(&inbox);
    assert!(
        taken
            .iter()
            .any(|message| matches!(message, ServerMessage::Snapshot { .. }))
    );
    reset(&mut host, "s1", Some(CLEARED));
    let after = drain(&inbox);

    let mut replica = Replica::default();
    assert!(follow(&mut replica, taken));
    assert!(
        follow(&mut replica, after),
        "the stream follows the snapshot"
    );
    assert_eq!(
        replica.transcript(),
        host.transcript(),
        "the held conversation is reconciled with the one that replaced it"
    );
}

#[test]
fn an_approval_asked_before_the_conversation_restarted_is_withdrawn_and_refused() {
    let mut host = ready();
    let mut first = host.connect(1, UNDELIVERED);
    let mut second = host.connect(2, UNDELIVERED);
    prompt(&mut host, 0, "run the tests");
    let permission = ask_permission(&mut host, 77);
    first.pump();
    second.pump();
    assert_eq!(first.session.transcript().permissions.len(), 1);

    reset(&mut host, "s1", Some(CLEARED));
    first.pump();
    second.pump();

    assert!(
        host.transcript().permissions.is_empty(),
        "the approval the conversation above asked is withdrawn"
    );
    assert!(first.session.transcript().permissions.is_empty());
    let told = answers_to(&host, 77);
    assert_eq!(told.len(), 1, "the agent hears it once");
    assert_eq!(told[0]["result"]["outcome"]["outcome"], "cancelled");
    assert_eq!(
        host.reports.borrow().last(),
        Some(&Activity::Working),
        "no stuck Blocked"
    );

    // A client that composed its answer before the restart delivers it into
    // the conversation that replaced the one it was asked in: refused, and
    // nothing reaches the agent.
    let message = first.send(Command::Answer {
        option: "allow".to_owned(),
        permission,
    });
    let ClientMessage::Command { id, .. } = message.clone() else {
        panic!("only commands follow the greeting");
    };
    first.write(&mut host, message);

    assert_eq!(
        acks(&first.pump()),
        [(id, Some(Rejection::UnknownPermission))],
        "the stale approval is refused"
    );
    assert!(
        answers_to(&host, 77).is_empty(),
        "no second answer reaches the agent"
    );
    assert!(
        host.transcript().permissions.is_empty(),
        "no approval card comes back"
    );
}

#[test]
fn a_setting_change_the_earlier_generation_never_answered_changes_nothing() {
    let mut host = ready();
    host.command(
        1,
        Command::SetMode {
            id: "plan".to_owned(),
        },
    );
    let request = host.last_request("session/set_mode")["id"]
        .as_i64()
        .expect("the mode request names its id");

    reset(&mut host, "s1", Some(CLEARED));
    host.respond(request, json!({}));

    assert_eq!(
        host.transcript()
            .modes
            .as_ref()
            .map(|modes| modes.current.as_str()),
        Some("default"),
        "the mode the earlier session took does not land on the one that replaced it"
    );
}

#[test]
fn two_clients_see_one_conversation_across_a_restart() {
    let mut host = ready();
    let mut first = host.connect(1, UNDELIVERED);
    let mut second = host.connect(2, UNDELIVERED);
    let turn = prompt(&mut host, 0, "first");
    host.respond(turn, json!({"stopReason": "end_turn"}));
    first.pump();
    second.pump();

    host.input(Input::AgentExited {
        code: Some(137),
        stderr: Vec::new(),
    });
    first.pump();
    second.pump();
    assert!(matches!(
        first.session.transcript().status,
        Status::Exited { restarts: true, .. }
    ));
    assert_eq!(second.session.transcript(), first.session.transcript());

    // One client's prompt starts the agent again and continues its session.
    let message = first.send(prompt_command("again"));
    first.write(&mut host, message);
    assert_eq!(host.again(), Some(Some("s1".to_owned())));
    let initialize = host.last_request("initialize")["id"]
        .as_i64()
        .expect("the handshake names its id");
    host.respond(
        initialize,
        json!({"protocolVersion": 1, "agentCapabilities": {"loadSession": true}}),
    );
    let load = host.last_request("session/load");
    assert_eq!(load["params"]["sessionId"], "s1");
    let load = load["id"].as_i64().expect("the load names its id");
    host.respond(load, json!({}));
    first.pump();
    second.pump();
    let sent = prompted(&host);
    assert_eq!(
        sent.iter()
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>(),
        ["again"],
        "the prompt goes out once"
    );
    host.respond(sent[0].0, json!({"stopReason": "end_turn"}));
    first.pump();
    second.pump();

    assert_eq!(user_text(&host), ["first", "again"]);
    assert_eq!(first.session.transcript(), host.transcript());
    assert_eq!(second.session.transcript(), host.transcript());
    assert_eq!(host.transcript().status, Status::Idle);
    assert!(first.outbox().is_empty(), "nothing waits to be sent again");
    assert!(second.outbox().is_empty());
}
