use super::*;

use crate::{
    project::{
        bounds::{MAX_COMMANDS, MAX_LOCATION_TEXT, MAX_LOCATIONS, MAX_MODES, MAX_TOOL_CONTENT},
        todos::MAX_PLAN,
    },
    session::MAX_TRANSCRIPT_MEDIA,
};
use spaceport_chat_protocol::{
    Cursor, MAX_ACTIVITY_TEXT, MAX_FRAME_SIZE, MAX_IMAGE_DATA, MAX_TOOL_TEXT, ServerMessage,
    encode_frame,
};

/// A picture as ACP sends one, at the largest size the program embeds.
fn image() -> Value {
    json!({"type": "content",
        "content": {"type": "image", "data": "A".repeat(MAX_IMAGE_DATA), "mimeType": "image/png"}})
}

fn words(size: usize) -> Value {
    json!({"type": "content", "content": {"type": "text", "text": "x".repeat(size)}})
}

/// The bytes the program would write for `change`: one frame.
fn frame(change: &Change) -> usize {
    encode_frame(&ServerMessage::Change {
        change: change.clone(),
        cursor: Cursor {
            epoch: uuid::Uuid::new_v4(),
            seq: 1,
        },
    })
    .map(|frame| frame.len())
    .unwrap_or_else(|_| panic!("a projected change fits in one frame"))
}

/// The change one update made to `transcript`.
fn only(projector: &mut Projector, transcript: &mut Transcript, value: Value) -> Change {
    let mut changes = projector.update(transcript, update(value), 1_000);
    assert_eq!(changes.len(), 1, "{changes:?}");
    let change = changes.remove(0);
    transcript.apply(&change).unwrap();
    change
}

#[test]
fn a_tool_call_with_more_than_one_frame_holds_is_cut_and_marked() {
    let mut content: Vec<Value> = (0..4).map(|_| image()).collect();
    content.extend((0..40).map(|_| words(MAX_ENTRY_TEXT)));
    let locations: Vec<Value> = (0..200)
        .map(|index| json!({"path": format!("/work/{index}").repeat(600)}))
        .collect();
    let update = json!({"sessionUpdate": "tool_call", "toolCallId": "big", "title": "Big",
        "kind": "execute", "status": "in_progress", "content": content, "locations": locations});
    let (mut projector, mut transcript) = (Projector::default(), Transcript::default());
    let change = only(&mut projector, &mut transcript, update);
    let Some(EntryKind::Tool(tool)) = transcript.entries.first().map(|entry| &entry.kind) else {
        panic!("the call shows");
    };
    assert!(
        tool.content.len() <= MAX_TOOL_CONTENT + 1,
        "{} items",
        tool.content.len()
    );
    let (text, media) = tool
        .content
        .iter()
        .fold((0, 0), |(text, media), content| match content {
            ToolContent::Text { text: kept } => (text + kept.len(), media),
            ToolContent::Image { image } => (text, media + image.data.len()),
            _ => (text, media),
        });
    assert!(text <= MAX_TOOL_TEXT, "{text}");
    assert!(media <= MAX_TRANSCRIPT_MEDIA, "{media}");
    assert!(tool.locations.len() <= MAX_LOCATIONS);
    assert!(
        tool.locations
            .iter()
            .all(|location| location.len() <= MAX_LOCATION_TEXT)
    );
    assert_eq!(
        tool.content.last(),
        Some(&ToolContent::Text {
            text: TRUNCATED.trim_start().to_owned()
        }),
        "what was cut is marked"
    );
    assert!(frame(&change) < MAX_FRAME_SIZE, "{} bytes", frame(&change));
}

#[test]
fn a_card_cut_to_one_frame_still_records_what_the_call_was_given() {
    let content: Vec<Value> = (0..40).map(|_| words(MAX_ENTRY_TEXT)).collect();
    let update = json!({"sessionUpdate": "tool_call", "toolCallId": "big", "title": "Big",
        "kind": "execute", "status": "in_progress", "content": content,
        "rawInput": {"command": "cargo test"},
        "rawOutput": "x".repeat(2 * payload::MAX_PAYLOAD)});
    let (mut projector, mut transcript) = (Projector::default(), Transcript::default());
    let change = only(&mut projector, &mut transcript, update);
    let Some(EntryKind::Tool(tool)) = transcript.entries.first().map(|entry| &entry.kind) else {
        panic!("the call shows");
    };
    let text: usize = tool
        .content
        .iter()
        .map(|content| match content {
            ToolContent::Text { text } => text.len(),
            _ => 0,
        })
        .sum();
    assert!(text <= MAX_TOOL_TEXT, "{text}");
    let detail = tool.detail.as_ref().unwrap_or_else(|| panic!("no detail"));
    assert_eq!(detail.command.as_deref(), Some("cargo test"));
    let output = detail
        .output
        .as_ref()
        .unwrap_or_else(|| panic!("no output"));
    assert!(output.cut, "the record is cut where its room ends");
    assert!(frame(&change) < MAX_FRAME_SIZE, "{} bytes", frame(&change));
}

#[test]
fn a_plan_with_more_than_one_frame_holds_is_cut() {
    let steps: Vec<Value> = (0..(MAX_PLAN * 4))
        .map(|index| {
            json!({"content": format!("{index} {}", "s".repeat(4 * 1024)),
            "priority": "high", "status": "pending"})
        })
        .collect();
    let (mut projector, mut transcript) = (Projector::default(), Transcript::default());
    let change = only(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "plan", "entries": steps}),
    );
    assert_eq!(transcript.plan.len(), MAX_PLAN);
    assert!(
        transcript
            .plan
            .iter()
            .all(|step| step.content.len() <= MAX_ACTIVITY_TEXT)
    );
    assert!(frame(&change) < MAX_FRAME_SIZE, "{} bytes", frame(&change));
}

#[test]
fn more_commands_than_one_frame_holds_are_cut() {
    let commands: Vec<Value> = (0..(MAX_COMMANDS * 4))
        .map(|index| json!({"name": format!("c{index}"), "description": "d".repeat(4 * 1024)}))
        .collect();
    let (mut projector, mut transcript) = (Projector::default(), Transcript::default());
    let change = only(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "available_commands_update", "availableCommands": commands}),
    );
    assert_eq!(transcript.commands.len(), MAX_COMMANDS);
    assert!(
        transcript
            .commands
            .iter()
            .all(|command| command.description.len() <= MAX_ACTIVITY_TEXT)
    );
    assert!(frame(&change) < MAX_FRAME_SIZE, "{} bytes", frame(&change));
}

#[test]
fn more_modes_than_a_session_offers_are_cut() {
    let available: Vec<Value> = (0..(MAX_MODES * 4))
        .map(|index| json!({"id": format!("m{index}"), "name": "n".repeat(4 * 1024)}))
        .collect();
    let state = serde_json::from_value(json!({
        "currentModeId": "m0", "availableModes": available}))
    .unwrap();
    let modes = modes(state);
    assert_eq!(modes.available.len(), MAX_MODES);
    assert!(
        modes
            .available
            .iter()
            .all(|mode| mode.name.len() <= MAX_ACTIVITY_TEXT)
    );
}
