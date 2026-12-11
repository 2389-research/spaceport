// ABOUTME: Pins the provider wording that means a sign-in, not a failed turn.
use super::*;

#[test]
fn claudes_signed_out_wording_is_recognised() {
    for message in [
        "authentication_failed",
        "Invalid API key · Please run /login",
        "OAuth token has expired · Please run /login",
    ] {
        assert!(says(message), "{message}");
    }
}

#[test]
fn codexs_signed_out_wording_is_recognised() {
    for message in [
        "401 Unauthorized",
        "Not logged in. Run `codex login` to authenticate.",
        "Missing bearer or basic authentication in header",
    ] {
        assert!(says(message), "{message}");
    }
}

#[test]
fn pis_signed_out_wording_is_recognised() {
    for message in [
        "No API key found for anthropic.\n\nUse /login to log into a provider via OAuth or API key.",
        "No API key for openai/gpt-6",
        "No models available. Use /login to log into a provider via OAuth or API key.",
        "Provider anthropic: no authentication method configured.",
    ] {
        assert!(says(message), "{message}");
    }
}

#[test]
fn a_failure_that_is_not_a_sign_in_is_left_alone() {
    for message in [
        "No credit",
        "413 request_too_large",
        "Claude stopped: error_during_execution.",
        "Codex's turn failed.",
        "rate_limit_error: please retry after 20s",
        "permission denied for /etc/hosts",
    ] {
        assert!(!says(message), "{message}");
    }
}
