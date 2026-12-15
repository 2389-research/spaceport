use super::*;

use reconnect::{follow, ids};
use spaceport_chat_protocol::{EntryId, Replica, Tool, ToolStatus};

/// A client whose queue holds everything a long replay sends: [`subscribe`]
/// has room for one turn's messages, not a whole conversation's.
fn wide_client(harness: &mut Harness, conn: u64, since: Option<Cursor>) -> Receiver<ServerMessage> {
    let (outbox, receiver) = bounded(4096);
    harness.input(Input::Attach(Attach {
        conn: ConnId(conn),
        local: false,
        outbox,
        questions: false,
        since,
    }));
    receiver
}

/// One agent message of its own, so a run of them reaches the entry bound.
fn say(harness: &mut Harness, index: usize) {
    harness.update(json!({"sessionUpdate": "agent_message_chunk",
        "messageId": format!("m{index}"),
        "content": {"type": "text", "text": format!("line {index}")}}));
}

/// Streams more entries than the transcript keeps, so the oldest are cut.
fn stream_past_the_bound(harness: &mut Harness) {
    for index in 0..MAX_ENTRIES + 4 {
        say(harness, index);
    }
    assert!(harness.transcript().truncated, "the transcript was cut");
    assert_eq!(
        keep_from(&harness.transcript().entries),
        0,
        "and keeps only what it may"
    );
}

/// The entries a transcript holds, in the order the chat shows them.
fn entry_ids(transcript: &Transcript) -> Vec<EntryId> {
    transcript.entries.iter().map(|entry| entry.id).collect()
}

/// The cards a transcript shows for `call`, in the order it shows them.
fn cards<'a>(transcript: &'a Transcript, call: &str) -> Vec<&'a Tool> {
    transcript
        .entries
        .iter()
        .filter_map(|entry| match &entry.kind {
            EntryKind::Tool(tool) if tool.call_id == call => Some(tool),
            _ => None,
        })
        .collect()
}

#[test]
fn a_trim_while_streaming_keeps_the_client_and_the_session_in_step() {
    let mut harness = ready();
    prompt(&mut harness, 0, "count the files");
    harness.agent_says("counting");
    let client = wide_client(&mut harness, 1, None);
    let mut replica = Replica::default();
    assert!(follow(&mut replica, drain(&client)));
    let shown: Vec<EntryId> = ids(&replica);
    harness.input(Input::Detach(ConnId(1)));

    stream_past_the_bound(&mut harness);

    let client = wide_client(&mut harness, 1, replica.since());
    let messages = drain(&client);
    assert!(
        !messages
            .iter()
            .any(|message| matches!(message, ServerMessage::Snapshot { .. })),
        "the log still covers the position, so the client replayed changes"
    );
    assert!(follow(&mut replica, messages), "the replay stayed in step");
    let now: Vec<EntryId> = ids(&replica);
    assert!(
        now.windows(2).all(|pair| pair[0] < pair[1]),
        "no entry shows twice"
    );
    assert_eq!(
        now,
        entry_ids(harness.transcript()),
        "the client shows what the session holds"
    );
    assert!(
        now.first() > shown.first(),
        "the cut moved the window past what the client had shown"
    );
    let kept = &harness.transcript().entries;
    assert!(kept.len() <= MAX_ENTRIES);
    assert!(
        kept.iter().map(entry_size).sum::<usize>() <= MAX_TRANSCRIPT_TEXT,
        "the retained entries stay within the text budget"
    );

    // What arrives after the replay is still the next change the client takes.
    say(&mut harness, MAX_ENTRIES + 4);
    assert!(
        follow(&mut replica, drain(&client)),
        "the stream stayed in step"
    );
    assert_eq!(ids(&replica), entry_ids(harness.transcript()));
}

#[test]
fn a_running_call_cut_by_the_trim_does_not_come_back_running() {
    let mut harness = ready();
    prompt(&mut harness, 0, "count the files");
    harness.update(
        json!({"sessionUpdate": "tool_call", "toolCallId": "count-1",
        "title": "Count", "kind": "execute", "status": "in_progress"}),
    );
    let client = wide_client(&mut harness, 1, None);
    let mut replica = Replica::default();
    assert!(follow(&mut replica, drain(&client)));
    harness.input(Input::Detach(ConnId(1)));

    stream_past_the_bound(&mut harness);
    assert!(
        cards(harness.transcript(), "count-1").is_empty(),
        "the call was cut with the rest"
    );

    // The call reports again while no client is attached.
    harness.update(json!({"sessionUpdate": "tool_call_update",
        "toolCallId": "count-1", "title": "Counted"}));

    let client = wide_client(&mut harness, 1, replica.since());
    assert!(follow(&mut replica, drain(&client)));
    assert_eq!(ids(&replica), entry_ids(harness.transcript()));
    let shown = cards(replica.transcript(), "count-1");
    assert_eq!(shown.len(), 1, "the call shows once");
    assert_eq!(shown[0].title, "Counted", "by the title it last reported");
    assert_ne!(
        shown[0].status,
        ToolStatus::InProgress,
        "a card cut and brought back does not claim to still be running"
    );
}
