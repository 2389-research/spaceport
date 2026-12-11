// ABOUTME: Pins a signed-out pi to auth_required, and any other failure to a failed turn.
use super::*;

/// A prompt the bridge sends on, for the refusal that follows it.
fn asked(bridge: &mut Bridge, id: i64) -> Value {
    let outs = bridge.on_session(request(
        id,
        "session/prompt",
        json!({"sessionId": SESSION, "prompt": [{"type": "text", "text": "Look"}]}),
    ));
    harness(&outs[0]).clone()
}

/// The error a run ended with, from the message pi stopped it with.
fn ended(bridge: &mut Bridge, id: i64, error: &str) -> wire::Error {
    let outs = bridge.on_harness(&json!({"type": "agent_end", "messages": [
        {"role": "assistant", "stopReason": "error", "errorMessage": error},
    ]}));
    response(&outs[0], id).as_ref().unwrap_err().clone()
}

#[test]
fn a_prompt_pi_cannot_run_needing_auth_ends_the_turn_needing_auth() {
    let mut bridge = opened();
    let command = asked(&mut bridge, 2);
    let outs = bridge.on_harness(&json!({"type": "response", "id": command["id"],
        "success": false,
        "error": "No API key found for anthropic.\n\nUse /login to log into a provider via OAuth or API key."}));
    let error = response(&outs[0], 2).as_ref().unwrap_err();
    assert_eq!(error.code, wire::Error::auth_required().code);
    assert!(error.message.contains("/login"), "{}", error.message);
}

#[test]
fn a_run_that_stopped_signed_out_ends_the_turn_needing_auth() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    let error = ended(&mut bridge, 2, "401 Unauthorized");
    assert_eq!(error.code, wire::Error::auth_required().code);
    assert_eq!(error.message, "401 Unauthorized");
}

#[test]
fn another_pi_failure_is_still_a_failed_turn() {
    let mut bridge = opened();
    let command = asked(&mut bridge, 2);
    let outs = bridge.on_harness(&json!({"type": "response", "id": command["id"],
        "success": false, "error": "No credit"}));
    let error = response(&outs[0], 2).as_ref().unwrap_err();
    assert_eq!(error.code, wire::Error::internal_error().code);
    assert_eq!(error.message, "No credit");
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    let error = ended(&mut bridge, 2, "413 request_too_large");
    assert_eq!(error.code, wire::Error::internal_error().code);
    assert_eq!(error.message, "413 request_too_large");
}
