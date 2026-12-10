//! Pins how a run pi retries, compacts, or follows up keeps the turn open
//! until `agent_settled`, and how older pi builds still end a turn.
use super::*;

/// The `agent_end` of a run pi is about to retry.
fn retrying(bridge: &mut Bridge) -> Vec<Out> {
    bridge.on_harness(
        &json!({"type": "agent_end", "willRetry": true, "messages": [
            {"role": "assistant", "stopReason": "error", "errorMessage": "413 request_too_large"},
        ]}),
    )
}

#[test]
fn a_retried_run_keeps_the_turn_open() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    assert!(
        retrying(&mut bridge).is_empty(),
        "no reply until pi has no more work for the turn"
    );
    let busy = bridge.on_session(request(
        3,
        "session/prompt",
        json!({"sessionId": SESSION, "prompt": [{"type": "text", "text": "again"}]}),
    ));
    assert_eq!(
        response(&busy[0], 3).as_ref().unwrap_err().message,
        out::BUSY
    );
}

#[test]
fn a_deferred_run_never_answers_the_next_turn() {
    let mut bridge = opened();
    let outs = bridge.on_session(request(
        2,
        "session/prompt",
        json!({"sessionId": SESSION, "prompt": [{"type": "text", "text": "Look"}]}),
    ));
    let command = harness(&outs[0]).clone();
    assert!(retrying(&mut bridge).is_empty());
    // pi refuses the command after that run, so the turn is over before pi
    // settles the run it deferred.
    let late = bridge.on_harness(&json!({"type": "response", "id": command["id"],
        "success": false, "error": "late"}));
    assert_eq!(response(&late[0], 2).as_ref().unwrap_err().message, "late");
    let next = prompt(&mut bridge, 3);
    assert_eq!(next["streamingBehavior"], "followUp");
    assert!(
        bridge
            .on_harness(&json!({"type": "agent_settled", "aborted": false}))
            .is_empty(),
        "the deferred run belonged to the turn before"
    );
    let ended = bridge.on_harness(
        &json!({"type": "agent_end", "willRetry": false, "messages": [
            {"role": "assistant", "stopReason": "stop"},
        ]}),
    );
    assert_eq!(
        response(&ended[0], 3).as_ref().unwrap()["stopReason"],
        "end_turn"
    );
}

#[test]
fn a_retry_ends_with_the_attempt_that_finished() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    assert!(retrying(&mut bridge).is_empty());
    let notice = bridge.on_harness(&json!({"type": "auto_retry_start", "attempt": 1,
        "maxAttempts": 3, "delayMs": 2000, "errorMessage": "413 request_too_large"}));
    assert_eq!(
        update(&notice[0])["title"],
        "Retrying after an error: 413 request_too_large"
    );
    let outs = bridge.on_harness(
        &json!({"type": "agent_end", "willRetry": false, "messages": [
            {"role": "assistant", "stopReason": "stop", "usage": {"input": 10, "output": 2}},
        ]}),
    );
    let answer = response(&outs[0], 2).as_ref().unwrap();
    assert_eq!(answer["stopReason"], "end_turn");
    let tokens = crate::project::tokens(answer).unwrap();
    assert_eq!(
        (tokens.input, tokens.output),
        (10, 2),
        "only the attempt that finished counts"
    );
    assert_eq!(harness(&outs[1])["type"], "get_session_stats");
    assert!(
        bridge
            .on_harness(&json!({"type": "agent_settled", "aborted": false}))
            .is_empty(),
        "the turn already ended"
    );
}

#[test]
fn a_settled_compaction_failure_ends_the_deferred_turn() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    assert!(retrying(&mut bridge).is_empty());
    assert!(
        bridge
            .on_harness(&json!({"type": "compaction_start", "reason": "overflow"}))
            .is_empty()
    );
    assert!(
        bridge
            .on_harness(&json!({"type": "compaction_end", "reason": "overflow",
                "aborted": false, "errorMessage": "summarizer down"}))
            .is_empty(),
        "a failed compaction has no result to report"
    );
    let outs = bridge.on_harness(&json!({"type": "agent_settled", "aborted": false}));
    assert_eq!(
        response(&outs[0], 2).as_ref().unwrap_err().message,
        "413 request_too_large"
    );
    assert_eq!(harness(&outs[1])["type"], "get_session_stats");
}

#[test]
fn a_successful_compaction_recovery_reports_the_final_run() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    assert!(retrying(&mut bridge).is_empty());
    let notice = bridge.on_harness(&json!({"type": "compaction_end", "willRetry": true,
        "aborted": false, "result": {"summary": "short"}}));
    assert_eq!(
        update(&notice[0])["title"],
        "pi compacted the conversation."
    );
    assert!(
        bridge
            .on_harness(&json!({"type": "agent_start"}))
            .is_empty()
    );
    let outs = bridge.on_harness(
        &json!({"type": "agent_end", "willRetry": false, "messages": [
            {"role": "assistant", "stopReason": "stop", "usage": {"input": 5, "output": 1}},
        ]}),
    );
    assert_eq!(
        response(&outs[0], 2).as_ref().unwrap()["stopReason"],
        "end_turn"
    );
    assert!(
        bridge
            .on_harness(&json!({"type": "agent_settled", "aborted": true}))
            .is_empty(),
        "a settled turn replies once"
    );
}

#[test]
fn a_cancel_during_a_retry_settles_cancelled() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    assert!(retrying(&mut bridge).is_empty());
    let abort = bridge.on_session(Inbound::Notification {
        method: "session/cancel".to_owned(),
        params: json!({}),
    });
    assert_eq!(harness(&abort[0])["type"], "abort");
    let outs = bridge.on_harness(&json!({"type": "agent_settled", "aborted": true}));
    assert_eq!(
        response(&outs[0], 2).as_ref().unwrap()["stopReason"],
        "cancelled",
        "the abort, not the error the deferred run stopped with"
    );
}

#[test]
fn an_agent_end_without_will_retry_still_ends_the_turn() {
    let mut bridge = opened();
    prompt(&mut bridge, 2);
    let outs = bridge.on_harness(&json!({"type": "agent_end", "messages": [
        {"role": "assistant", "stopReason": "stop"},
    ]}));
    assert_eq!(
        response(&outs[0], 2).as_ref().unwrap()["stopReason"],
        "end_turn",
        "an older pi never sends agent_settled"
    );
}

#[test]
fn a_settled_with_no_turn_is_ignored() {
    let mut bridge = opened();
    assert!(
        bridge
            .on_harness(&json!({"type": "agent_settled", "aborted": true}))
            .is_empty()
    );
    prompt(&mut bridge, 2);
}
