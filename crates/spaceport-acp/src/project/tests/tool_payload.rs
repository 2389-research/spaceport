//! A call keeps what it was given and what it returned, bounded and marked,
//! so a reader can tell what a tool ran even when this program does not know
//! the tool.

use super::*;

/// The call `id` as the transcript now holds it.
fn tool(transcript: &Transcript, id: &str) -> Tool {
    transcript
        .entries
        .iter()
        .find_map(|entry| match &entry.kind {
            EntryKind::Tool(tool) if tool.call_id == id => Some(tool.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no call {id}"))
}

fn detail(tool: &Tool) -> &ToolDetail {
    tool.detail.as_ref().unwrap_or_else(|| panic!("no detail"))
}

#[test]
fn structured_input_and_output_reach_the_transcript() {
    let mut projector = Projector::default();
    let mut transcript = Transcript::default();
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "Read",
        "kind": "read", "status": "pending",
        "rawInput": {"file_path": "/work/a.rs", "limit": 5}}),
    );
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "c",
        "status": "completed", "rawOutput": "one\ntwo"}),
    );
    let tool = tool(&transcript, "c");
    let detail = detail(&tool);
    let input = detail.input.as_ref().unwrap();
    assert!(
        input.text.contains("\"file_path\": \"/work/a.rs\""),
        "{input:?}"
    );
    assert!(input.text.contains("\"limit\": 5"), "{input:?}");
    assert!(!input.cut);
    let output = detail.output.as_ref().unwrap();
    assert_eq!(output.text, "one\ntwo");
    assert!(!output.cut);
}

#[test]
fn an_unknown_tool_keeps_what_it_was_given() {
    let mut projector = Projector::default();
    let mut transcript = Transcript::default();
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "teleport",
        "rawInput": {"widget": {"size": 3}}}),
    );
    let tool = tool(&transcript, "c");
    assert_eq!(tool.kind, ToolKind::Other);
    let input = detail(&tool).input.as_ref().unwrap();
    assert!(input.text.contains("\"widget\""), "{input:?}");
    assert!(input.text.contains("\"size\": 3"), "{input:?}");
}

#[test]
fn a_command_named_by_a_call_is_kept_as_one_line() {
    let mut projector = Projector::default();
    let mut transcript = Transcript::default();
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "Run",
        "kind": "execute", "status": "in_progress",
        "rawInput": {"command": "cargo test\n  --locked", "description": "test"}}),
    );
    assert_eq!(
        detail(&tool(&transcript, "c")).command.as_deref(),
        Some("cargo test --locked")
    );
}

#[test]
fn a_call_whose_title_is_empty_is_titled_by_its_name_or_id() {
    let mut projector = Projector::default();
    let mut transcript = Transcript::default();
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "",
        "name": "mcp__notes__search", "rawInput": {"query": "x"}}),
    );
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "d", "title": "  "}),
    );
    assert_eq!(tool(&transcript, "c").title, "mcp__notes__search");
    assert_eq!(tool(&transcript, "d").title, "d");
}

#[test]
fn a_payload_past_what_is_kept_is_cut_and_marked() {
    let mut projector = Projector::default();
    let mut transcript = Transcript::default();
    let big = "é".repeat(payload::MAX_PAYLOAD);
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "Read",
        "kind": "read", "rawInput": {"text": big}}),
    );
    let tool = tool(&transcript, "c");
    let input = detail(&tool).input.as_ref().unwrap();
    assert!(input.cut, "the cut is marked");
    assert!(
        input.text.len() <= payload::MAX_PAYLOAD,
        "{}",
        input.text.len()
    );
    assert!(input.text.starts_with('{'), "{}", &input.text[..8]);
}

#[test]
fn an_oversized_json_payload_is_cut_without_holding_it_whole() {
    let value: Value = serde_json::from_str(&format!(
        "{{\"items\": [{}]}}",
        vec!["{\"n\": 1}"; payload::MAX_PAYLOAD / 4].join(",")
    ))
    .unwrap();
    let kept = payload::of(Some(&value)).unwrap();
    assert!(kept.cut);
    assert!(kept.text.len() <= payload::MAX_PAYLOAD);
    assert!(!kept.text.trim().is_empty());
}

#[test]
fn a_payload_keeps_its_lines_and_drops_the_characters_no_client_draws() {
    let mut projector = Projector::default();
    let mut transcript = Transcript::default();
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "Run",
        "kind": "execute", "status": "in_progress"}),
    );
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "c",
        "rawOutput": "a\u{1b}[31mred\na\tb"}),
    );
    let tool = tool(&transcript, "c");
    let output = detail(&tool).output.as_ref().unwrap();
    assert_eq!(output.text, "a[31mred\na    b");
}

#[test]
fn a_payload_that_says_no_text_is_no_detail() {
    let mut projector = Projector::default();
    let mut transcript = Transcript::default();
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "Read",
        "kind": "read", "rawInput": "", "rawOutput": null}),
    );
    let tool = tool(&transcript, "c");
    assert_eq!(tool.detail, None);
}

#[test]
fn an_update_that_leaves_out_what_earlier_ones_said_keeps_it() {
    let mut projector = Projector::default();
    let mut transcript = Transcript::default();
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "Read",
        "kind": "read", "rawInput": {"file_path": "/work/a.rs"}}),
    );
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "c",
        "status": "completed"}),
    );
    let tool = tool(&transcript, "c");
    let detail = detail(&tool);
    assert!(detail.input.is_some());
    assert!(detail.output.is_none());
}

#[test]
fn an_exit_status_a_bridge_reports_reaches_the_card() {
    let mut projector = Projector::default();
    let mut transcript = Transcript::default();
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "Run",
        "kind": "execute", "status": "in_progress",
        "rawInput": {"command": "false"}}),
    );
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "c",
        "status": "failed", "_meta": Tag::exit(2).meta()}),
    );
    let tool = tool(&transcript, "c");
    let detail = detail(&tool);
    assert_eq!(detail.exit_code, Some(2));
    assert_eq!(detail.command.as_deref(), Some("false"));
}
