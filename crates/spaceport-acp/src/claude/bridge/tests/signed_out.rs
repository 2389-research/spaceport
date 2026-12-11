// ABOUTME: Pins a signed-out Claude to auth_required, and any other failure to a failed turn.
use super::*;

/// The error a turn ended with, for the prompt `id`.
fn ended(bridge: &mut Bridge, id: i64, subtype: &str, errors: Value) -> wire::Error {
    let mut message = result(subtype, None);
    message["errors"] = errors;
    let outs = bridge.on_harness(&message);
    response(outs.last().unwrap(), id)
        .as_ref()
        .unwrap_err()
        .clone()
}

#[test]
fn a_signed_out_claude_ends_the_turn_needing_auth() {
    let mut bridge = opened();
    prompt(&mut bridge, 2, "hi");
    let error = ended(
        &mut bridge,
        2,
        "error_during_execution",
        json!(["Invalid API key · Please run /login"]),
    );
    assert_eq!(error.code, wire::Error::auth_required().code);
    assert!(
        error.message.contains("/login"),
        "the provider's own words are kept: {}",
        error.message
    );
}

#[test]
fn another_claude_failure_is_still_a_failed_turn() {
    let mut bridge = opened();
    prompt(&mut bridge, 2, "hi");
    let error = ended(
        &mut bridge,
        2,
        "error_during_execution",
        json!(["MCP server died"]),
    );
    assert_eq!(error.code, wire::Error::internal_error().code);
    assert_eq!(error.message, "MCP server died");
}
