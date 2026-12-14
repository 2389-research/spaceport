//! What a call's result carries beyond its card, as Claude Code sends it: the
//! structured record it puts beside the result text.

use super::*;

fn tool_use(name: &str, input: Value) -> Value {
    json!({
        "type": "assistant",
        "parent_tool_use_id": null,
        "message": {"id": "msg_1", "role": "assistant", "content": [
            {"type": "tool_use", "id": "toolu_1", "name": name, "input": input},
        ]},
    })
}

fn tool_result(envelope: Value) -> Value {
    json!({
        "type": "user",
        "parent_tool_use_id": null,
        "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": "toolu_1", "content": "3 passed"},
        ]},
        "tool_use_result": envelope,
    })
}

#[test]
fn a_result_keeps_claude_codes_own_record_of_it() {
    let mut bridge = opened();
    prompt(&mut bridge, 2, "run it");
    bridge.on_harness(&tool_use(
        "Bash",
        json!({"command": "cargo test", "description": "Run tests"}),
    ));
    let outs = bridge.on_harness(&tool_result(json!({
        "stdout": "3 passed", "stderr": "", "interrupted": false,
    })));
    let done = update(&outs[0]);
    // The card shows the text, and the record keeps what Claude said of it.
    assert_eq!(done["content"][0]["content"]["text"], "3 passed");
    assert_eq!(done["rawOutput"]["stdout"], "3 passed");
    assert_eq!(done["rawOutput"]["interrupted"], false);
}

#[test]
fn a_result_without_a_record_keeps_none() {
    let mut bridge = opened();
    prompt(&mut bridge, 2, "run it");
    bridge.on_harness(&tool_use(
        "Bash",
        json!({"command": "cargo test", "description": "Run tests"}),
    ));
    let outs = bridge.on_harness(&json!({
        "type": "user",
        "parent_tool_use_id": null,
        "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": "toolu_1", "content": "3 passed"},
        ]},
    }));
    let done = update(&outs[0]);
    assert_eq!(done["status"], "completed");
    assert!(done.get("rawOutput").is_none());
}
