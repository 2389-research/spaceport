use super::*;
use spaceport_chat_protocol::ToolContent;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

fn kinds(harness: &Harness) -> Vec<&'static str> {
    harness
        .transcript()
        .entries
        .iter()
        .map(|entry| match &entry.kind {
            EntryKind::User { .. } => "user",
            EntryKind::Agent { .. } => "agent",
            EntryKind::Image { .. } => "image",
            EntryKind::Tool(_) => "tool",
            EntryKind::Turn(_) => "turn",
            _ => "other",
        })
        .collect()
}

#[test]
fn a_message_s_linked_pictures_follow_it_once_it_closes() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("chart.png"), PNG).unwrap();
    let mut harness = ready();
    harness.session.config.cwd = dir.path().to_owned();
    let id = prompt(&mut harness, 0, "draw it");
    harness.agent_says("Here it is: ![chart](chart.png)");
    harness.agent_says(" and ![gone](missing.png)");
    assert_eq!(kinds(&harness), ["user", "agent"], "still streaming");
    harness.update(json!({"sessionUpdate": "tool_call", "toolCallId": "t",
        "title": "ls", "kind": "execute", "status": "pending"}));
    assert_eq!(kinds(&harness), ["user", "agent", "image", "tool"]);
    harness.respond(id, json!({"stopReason": "end_turn"}));
    assert_eq!(kinds(&harness), ["user", "agent", "image", "tool", "turn"]);
}

#[test]
fn a_finished_tool_call_shows_the_picture_it_wrote() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("plot.png"), PNG).unwrap();
    let mut harness = ready();
    harness.session.config.cwd = dir.path().to_owned();
    let _id = prompt(&mut harness, 0, "plot");
    harness.update(json!({"sessionUpdate": "tool_call", "toolCallId": "w",
        "title": "Write plot.png", "kind": "edit", "status": "in_progress",
        "locations": [{"path": dir.path().join("plot.png")}]}));
    let images = |harness: &Harness| {
        harness
            .transcript()
            .entries
            .iter()
            .filter_map(|entry| match &entry.kind {
                EntryKind::Tool(tool) => Some(
                    tool.content
                        .iter()
                        .filter(|content| matches!(content, ToolContent::Image { .. }))
                        .count(),
                ),
                _ => None,
            })
            .sum::<usize>()
    };
    assert_eq!(images(&harness), 0, "not finished");
    harness.update(
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "w",
        "status": "completed"}),
    );
    assert_eq!(images(&harness), 1);
    harness.update(
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "w",
        "status": "completed"}),
    );
    assert_eq!(images(&harness), 1, "read once");
}

#[test]
fn a_message_nobody_prompted_shows_its_pictures_once_quiet() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.png"), PNG).unwrap();
    let mut harness = ready();
    harness.session.config.cwd = dir.path().to_owned();
    let id = prompt(&mut harness, 0, "build it");
    harness.respond(id, json!({"stopReason": "end_turn"}));
    let quiet = pictures::QUIET_MS;

    // A background task woke the agent: no turn entry follows its message.
    harness.agent_says("Drawing");
    harness.input(Input::Deadline {
        now_ms: now_ms() + quiet + 10,
    });
    harness.agent_says(" done: ![A](a.png)");
    harness.input(Input::Deadline { now_ms: now_ms() });
    assert_eq!(
        kinds(&harness),
        ["user", "turn", "agent"],
        "still streaming"
    );
    assert!(harness.session.wake_at().is_some());

    harness.input(Input::Deadline {
        now_ms: now_ms() + quiet + 10,
    });
    assert_eq!(kinds(&harness), ["user", "turn", "agent", "image"]);

    // Neither a later tick nor the next prompt shows it again.
    harness.input(Input::Deadline {
        now_ms: now_ms() + quiet * 2,
    });
    prompt(&mut harness, 1, "thanks");
    assert_eq!(kinds(&harness), ["user", "turn", "agent", "image", "user"]);
}

#[test]
fn a_quiet_message_in_a_turn_stays_open() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.png"), PNG).unwrap();
    let mut harness = ready();
    harness.session.config.cwd = dir.path().to_owned();
    let id = prompt(&mut harness, 0, "draw it");
    harness.agent_says("![A](a.png)");
    harness.input(Input::Deadline {
        now_ms: now_ms() + pictures::QUIET_MS + 10,
    });
    assert_eq!(
        kinds(&harness),
        ["user", "agent"],
        "a message in a turn waits for the turn to end"
    );
    harness.respond(id, json!({"stopReason": "end_turn"}));
    assert_eq!(kinds(&harness), ["user", "agent", "image", "turn"]);
}
