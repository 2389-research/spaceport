use super::*;
use spaceport_chat_protocol::{EntryId, Replica};

/// The entry ids a client holds, in the order the chat shows them.
pub(super) fn ids(replica: &Replica) -> Vec<EntryId> {
    replica
        .transcript()
        .entries
        .iter()
        .map(|entry| entry.id)
        .collect()
}

/// Applies what a client received the way an attached client does: a
/// snapshot replaces the transcript, and each change must be the next one in
/// the stream. A change that does not follow is not applied, and the client
/// forgets its position, so the connection after it asks for a snapshot.
/// Says whether the whole batch was in step.
pub(super) fn follow(replica: &mut Replica, messages: Vec<ServerMessage>) -> bool {
    let mut stepped = true;
    for message in messages {
        match message {
            ServerMessage::Snapshot { cursor, transcript } => replica.reset(cursor, *transcript),
            ServerMessage::Change { change, cursor } => {
                if replica.follow(&change, cursor).is_err() {
                    replica.lose();
                    stepped = false;
                }
            }
            ServerMessage::Welcome { .. }
            | ServerMessage::Ack { .. }
            | ServerMessage::Bye { .. } => {}
        }
    }
    stepped
}

/// What a client with no position gets on its next connection: a snapshot
/// that carries the whole transcript, which the client applies whole.
fn resync(harness: &mut Harness, replica: &mut Replica) {
    harness.input(Input::Detach(ConnId(1)));
    let client = harness.subscribe(1, false, replica.since());
    let messages = drain(&client);
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, ServerMessage::Snapshot { .. })),
        "a client with no position gets a snapshot"
    );
    assert!(follow(replica, messages));
}

/// A client that reconnects round after round with its own cursor keeps
/// every card it already showed, in place, and each new one arrives once.
#[test]
fn a_reconnect_replays_the_changes_and_costs_no_shown_card() {
    let mut harness = ready();
    prompt(&mut harness, 0, "run the build");
    harness.update(
        json!({"sessionUpdate": "tool_call", "toolCallId": "build-1",
        "title": "Build", "kind": "execute", "status": "in_progress"}),
    );
    harness.agent_says("starting");
    let client = harness.subscribe(1, false, None);
    let mut replica = Replica::default();
    assert!(follow(&mut replica, drain(&client)));
    let mut shown = ids(&replica);
    assert!(shown.len() >= 3, "{shown:?}");

    for round in 0..3 {
        harness.input(Input::Detach(ConnId(1)));
        // The agent keeps working while the connection is down: it adds
        // words to a reply and a card of its own.
        harness.agent_says(&format!(" step {round}"));
        harness.update(json!({"sessionUpdate": "tool_call",
            "toolCallId": format!("step-{round}"),
            "title": format!("Step {round}"),
            "kind": "execute", "status": "completed"}));
        let client = harness.subscribe(1, false, replica.since());
        let messages = drain(&client);
        assert!(
            !messages
                .iter()
                .any(|message| matches!(message, ServerMessage::Snapshot { .. })),
            "round {round} replayed the logged changes rather than a snapshot"
        );
        assert!(
            follow(&mut replica, messages),
            "round {round} stayed in step"
        );
        let now = ids(&replica);
        assert_eq!(
            now[..shown.len()],
            shown[..],
            "round {round} kept every card already shown, in place"
        );
        assert!(
            now.len() > shown.len(),
            "round {round} appended the cards that came while away"
        );
        assert_eq!(
            replica
                .transcript()
                .entries
                .iter()
                .filter(|entry| matches!(&entry.kind,
                    EntryKind::Tool(tool) if tool.call_id == format!("step-{round}")))
                .count(),
            1,
            "round {round} shows the card that came while away once"
        );
        assert!(
            now.windows(2).all(|pair| pair[0] < pair[1]),
            "round {round} shows no card twice"
        );
        assert_eq!(
            replica.transcript(),
            harness.transcript(),
            "round {round} shows the same conversation as the session"
        );
        assert_eq!(
            replica
                .transcript()
                .entries
                .iter()
                .filter_map(|entry| match &entry.kind {
                    EntryKind::Agent { text } => Some(text.clone()),
                    _ => None,
                })
                .collect::<String>()
                .matches(&format!(" step {round}"))
                .count(),
            1,
            "round {round} appended the words that came while away, once"
        );
        shown = now;
    }
}

/// A reconnect whose position the log no longer covers is answered with a
/// snapshot, and that snapshot holds every card the client already showed,
/// not only the newest ones.
#[test]
fn a_snapshot_fallback_keeps_every_card_the_client_showed() {
    let mut harness = ready();
    prompt(&mut harness, 0, "count the files");
    harness.agent_says("there are three");
    let client = harness.subscribe(1, false, None);
    let mut replica = Replica::default();
    assert!(follow(&mut replica, drain(&client)));
    let shown = ids(&replica);
    harness.input(Input::Detach(ConnId(1)));

    // More changes pass than the log a reconnect replays from still keeps,
    // so the position the client holds falls outside it.
    for _ in 0..(LOG + 8) {
        harness.agent_says("x");
    }
    harness.update(
        json!({"sessionUpdate": "tool_call", "toolCallId": "count-1",
        "title": "Count", "kind": "execute", "status": "completed"}),
    );

    let client = harness.subscribe(1, false, replica.since());
    let messages = drain(&client);
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, ServerMessage::Snapshot { .. })),
        "the log no longer covers the position, so a snapshot came"
    );
    assert!(follow(&mut replica, messages));
    let now = ids(&replica);
    assert_eq!(
        now[..shown.len()],
        shown[..],
        "the snapshot carried every card the client already showed, in place"
    );
    assert_eq!(now.len(), shown.len() + 1, "and the card that came since");
    assert_eq!(replica.transcript(), harness.transcript());
}

/// A change that is lost or arrives out of order costs the client nothing
/// already shown: it is not applied, the next connection asks for a
/// snapshot, and that snapshot brings the whole conversation back.
#[test]
fn a_gap_or_a_reordered_change_costs_nothing_and_snapshots_next() {
    for reorder in [false, true] {
        let mut harness = ready();
        prompt(&mut harness, 0, "one");
        harness.agent_says("a");
        let client = harness.subscribe(1, false, None);
        let mut replica = Replica::default();
        assert!(follow(&mut replica, drain(&client)));
        let shown = ids(&replica);
        harness.input(Input::Detach(ConnId(1)));
        harness.agent_says(" b");
        harness.agent_says(" c");

        let client = harness.subscribe(1, false, replica.since());
        let mut messages = drain(&client);
        let changes: Vec<usize> = messages
            .iter()
            .enumerate()
            .filter(|(_, message)| matches!(message, ServerMessage::Change { .. }))
            .map(|(index, _)| index)
            .collect();
        assert!(changes.len() >= 2, "{messages:?}");
        if reorder {
            messages.swap(changes[0], changes[1]);
        } else {
            messages.remove(changes[0]);
        }
        assert!(
            !follow(&mut replica, messages),
            "a change that does not follow is not applied"
        );
        assert_eq!(
            ids(&replica),
            shown,
            "what the client showed stays on screen"
        );
        assert_eq!(
            replica.since(),
            None,
            "and it asks for a snapshot next time"
        );
        resync(&mut harness, &mut replica);
        assert_eq!(replica.transcript(), harness.transcript());
    }
}

/// The same change handed over twice, as a reconnect can do, neither applies
/// twice nor shows the entry twice.
#[test]
fn a_change_delivered_twice_appends_one_card() {
    let mut harness = ready();
    let turn = prompt(&mut harness, 0, "one");
    harness.agent_says("a");
    let client = harness.subscribe(1, false, None);
    let mut replica = Replica::default();
    assert!(follow(&mut replica, drain(&client)));

    harness.agent_says(" b");
    harness.respond(turn, json!({"stopReason": "end_turn"}));
    let mut twice = Vec::new();
    let mut doubled = false;
    for message in drain(&client) {
        let words = matches!(
            &message,
            ServerMessage::Change { change: Change::Append { text, .. }, .. } if text == " b"
        );
        twice.push(message.clone());
        if words && !doubled {
            twice.push(message);
            doubled = true;
        }
    }
    assert!(doubled, "the added words came as one change");
    assert!(
        !follow(&mut replica, twice),
        "the repeat does not follow the position it just left"
    );
    let texts: Vec<_> = replica
        .transcript()
        .entries
        .iter()
        .filter_map(|entry| match &entry.kind {
            EntryKind::Agent { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["a b"], "the words are shown once");
    resync(&mut harness, &mut replica);
    assert_eq!(replica.transcript(), harness.transcript());
}
