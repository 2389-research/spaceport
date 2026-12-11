// ABOUTME: Pins a signed-out Codex to auth_required, and any other failure to a failed turn.
use super::*;

/// The error a turn ended with, from a `turn/completed` naming `error`.
fn ended(bridge: &mut Bridge, id: i64, error: Option<&str>) -> wire::Error {
    let turn = match error {
        Some(message) => json!({"id": "turn-1", "status": "failed", "error": {"message": message}}),
        None => json!({"id": "turn-1", "status": "failed"}),
    };
    let outs = bridge.on_harness(
        &json!({"method": "turn/completed", "params": {"threadId": THREAD, "turn": turn}}),
    );
    response(outs.last().unwrap(), id)
        .as_ref()
        .unwrap_err()
        .clone()
}

#[test]
fn a_signed_out_codex_ends_the_turn_needing_auth() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    let error = ended(
        &mut bridge,
        2,
        Some("401 Unauthorized: Not logged in. Run `codex login`."),
    );
    assert_eq!(error.code, wire::Error::auth_required().code);
    assert!(error.message.contains("401"), "{}", error.message);
}

#[test]
fn a_turn_codex_refuses_to_start_needing_auth_says_so() {
    let mut bridge = opened();
    let outs = bridge.on_session(request(
        2,
        "session/prompt",
        json!({"sessionId": THREAD, "prompt": [{"type": "text", "text": "Fix it"}]}),
    ));
    let start = harness(&outs[0]).clone();
    let refused = bridge.on_harness(&json!({"id": start["id"],
        "error": {"code": -32000, "message": "Missing bearer or basic authentication in header"}}));
    let error = response(&refused[0], 2).as_ref().unwrap_err();
    assert_eq!(error.code, wire::Error::auth_required().code);
}

#[test]
fn another_codex_failure_is_still_a_failed_turn() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    let error = ended(&mut bridge, 2, Some("Model overloaded"));
    assert_eq!(error.code, wire::Error::internal_error().code);
    assert_eq!(error.message, "Model overloaded");
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    let error = ended(&mut bridge, 2, None);
    assert_eq!(error.code, wire::Error::internal_error().code);
    assert_eq!(error.message, "Codex's turn failed.");
}
