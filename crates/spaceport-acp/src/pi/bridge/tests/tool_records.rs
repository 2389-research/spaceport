//! What a call's result carries beyond its card, as pi sends it.

use super::*;

/// A bridge that ran `bash` and got `result` back.
fn ran(result: Value) -> Vec<Out> {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    let started = bridge.on_harness(
        &json!({"type": "tool_execution_start", "toolCallId": "call_1", "toolName": "bash",
        "args": {"command": "cargo test"}}),
    );
    assert_eq!(update(&started[0])["toolCallId"], "call_1");
    bridge.on_harness(
        &json!({"type": "tool_execution_end", "toolCallId": "call_1", "toolName": "bash",
        "result": result, "isError": false}),
    )
}

#[test]
fn a_result_keeps_pis_own_record_of_it() {
    let outs = ran(json!({"content": [{"type": "text", "text": "3 passed"}]}));
    let ended = update(&outs[0]);
    // The card shows the text, and the record keeps what pi sent whole.
    assert_eq!(ended["content"][0]["content"]["text"], "3 passed");
    assert_eq!(
        ended["rawOutput"],
        json!({"content": [{"type": "text", "text": "3 passed"}]})
    );
}

#[test]
fn a_result_that_says_nothing_keeps_no_record() {
    let outs = ran(Value::Null);
    let ended = update(&outs[0]);
    assert_eq!(ended["status"], "completed");
    assert!(ended.get("rawOutput").is_none());
}
