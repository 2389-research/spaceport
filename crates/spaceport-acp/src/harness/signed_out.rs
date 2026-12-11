//! A provider saying it has no credentials left, in each provider's words.
//!
//! Claude, Codex and pi each answer a signed-out provider with their own
//! sentence, and none of them flags it in a field this program reads. A turn
//! refused this way is not a failed turn to retry: it needs someone to sign
//! in, so the session answers with the sign-in it already knows how to say.

/// Wording a provider uses when it has no credentials to answer with, in
/// lower case and as the providers print it.
// keep-sorted start
const PHRASES: [&str; 12] = [
    // Claude Code's answer to a call with no working token.
    "authentication_failed",
    "invalid api key",
    "logged out",
    "missing bearer",
    // pi's answer when a provider has no key or model to answer with.
    "no api key",
    "no authentication method configured",
    "no models available",
    "not logged in",
    "oauth token has expired",
    "please run /login",
    // Codex names its own sign-in.
    "please run `codex login`",
    // A provider's `401 Unauthorized`, however it is spelled around.
    "unauthorized",
];
// keep-sorted end

/// Whether `message`, a provider's refusal, says it has to sign in first.
pub(super) fn says(message: &str) -> bool {
    let message = message.to_ascii_lowercase();
    PHRASES.iter().any(|phrase| message.contains(phrase))
}

#[cfg(test)]
mod tests;
