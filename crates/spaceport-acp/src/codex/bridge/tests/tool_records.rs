//! What a call's result carries beyond its card, as Codex sends it: the
//! output it printed and how its process ended.

use super::*;

/// The `_meta` a bridge attaches to a call or an update.
fn tag(update: &Value) -> &Value {
    &update["_meta"]["herdr"]
}

fn command(command: &str, output: &str, exit_code: i64) -> Value {
    json!({
        "type": "commandExecution", "id": "exec-1", "command": command,
        "status": "completed", "aggregatedOutput": output, "exitCode": exit_code,
    })
}

#[test]
fn a_finished_command_keeps_its_output_and_its_exit_status() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    let started = notify(
        &mut bridge,
        "item/started",
        json!({"threadId": THREAD, "item": {"type": "commandExecution", "id": "exec-1",
            "command": "cargo test", "status": "inProgress"}}),
    );
    assert_eq!(update(&started[0])["toolCallId"], "exec-1");
    let completed = notify(
        &mut bridge,
        "item/completed",
        json!({"threadId": THREAD, "item": command("cargo test", "3 passed", 2)}),
    );
    let done = update(&completed[0]);
    // The card still shows the output as text, and its record keeps it whole.
    assert_eq!(done["content"][0]["content"]["text"], "3 passed");
    assert_eq!(done["rawOutput"], "3 passed");
    assert_eq!(tag(done)["exit_code"], 2);
}

#[test]
fn an_item_with_no_exit_status_keeps_no_tag() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    notify(
        &mut bridge,
        "item/started",
        json!({"threadId": THREAD, "item": {"type": "webSearch", "id": "web-1",
            "query": "acp"}}),
    );
    let completed = notify(
        &mut bridge,
        "item/completed",
        json!({"threadId": THREAD, "item": {"type": "webSearch", "id": "web-1", "query": "acp"}}),
    );
    let done = update(&completed[0]);
    assert!(done.get("rawOutput").is_none());
    assert!(done.get("_meta").is_none());
}
