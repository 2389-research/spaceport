// ABOUTME: Redact the identities a capture carries and refuse the secrets it must not.
// ABOUTME: Sanitizing twice changes nothing, so a committed capture stays replayable.

use super::error::{Private, Result};
use super::fixture::Fixture;
use serde_json::Value;

/// Field names that only ever carry a credential, matched case-insensitively.
const CREDENTIALS: [&str; 9] = [
    "api_key",
    "authorization",
    "client_secret",
    "cookie",
    "credential",
    "password",
    "private_key",
    "secret",
    "token",
];
/// Account numbers that identify the machine a capture came from.
const NUMBERS: [&str; 2] = ["gid", "uid"];
/// Prefixes of tokens that must never be committed, even redacted.
const TOKENS: [&str; 5] = ["ghp_", "github_pat_", "sk-", "tskey-", "xoxb-"];
/// A PEM header, which marks key material rather than a fixture value.
const KEY: &str = "PRIVATE KEY-----";
/// Home directories name the person who recorded the capture.
const HOMES: [&str; 2] = ["/home/", "/Users/"];
const REDACTED: &str = "redacted";
const REDACTED_ID: u64 = 1000;

/// Refuse a capture that carries a credential, a token or key material.
pub fn check(fixture: &Fixture) -> Result<()> {
    for frame in &fixture.frames {
        refuse(&serde_json::from_str(frame.text.as_str())?)?;
    }
    Ok(())
}

/// Replace the identities a capture carries, then revalidate it.
pub fn sanitize(fixture: &Fixture) -> Result<Fixture> {
    check(fixture)?;
    let mut capture: Value = serde_json::from_slice(&fixture.encode()?)?;
    redact(&mut capture, &identities(fixture));
    Fixture::decode(&serde_json::to_vec(&capture)?)
}

// Every recorded identity, longest first so a short one cannot rewrite part of a long one.
fn identities(fixture: &Fixture) -> Vec<(String, &'static str)> {
    let target = &fixture.target;
    let mut pairs = vec![
        (target.account.clone(), "account"),
        (target.host_id.clone(), "host"),
        (target.instance_id.clone(), "instance"),
    ];
    if let Some(user) = &target.principal.user_id {
        pairs.push((user.clone(), "user"));
    }
    pairs.sort_by_key(|(recorded, _)| std::cmp::Reverse(recorded.len()));
    pairs
}

fn redact(value: &mut Value, identities: &[(String, &'static str)]) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(|item| redact(item, identities)),
        Value::Object(fields) => {
            for (key, value) in fields.iter_mut() {
                if NUMBERS.iter().any(|name| key.eq_ignore_ascii_case(name)) && value.is_u64() {
                    *value = Value::from(REDACTED_ID);
                } else {
                    redact(value, identities);
                }
            }
        }
        Value::String(text) => *text = replace(text, identities),
        _ => {}
    }
}

fn replace(text: &str, identities: &[(String, &'static str)]) -> String {
    let mut replaced = text.to_owned();
    for (recorded, placeholder) in identities {
        if !recorded.is_empty() {
            replaced = replaced.replace(recorded.as_str(), placeholder);
        }
    }
    homes(&replaced)
}

// Redact the account name that follows a home directory prefix.
fn homes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    while let Some((at, prefix)) = next_home(&text[cursor..]) {
        let start = cursor + at + prefix;
        out.push_str(&text[cursor..start]);
        out.push_str(REDACTED);
        // The name ends at the next path separator, space or end of string.
        cursor = text[start..]
            .find(['/', ' '])
            .map_or(text.len(), |offset| start + offset);
    }
    out.push_str(&text[cursor..]);
    out
}

fn next_home(text: &str) -> Option<(usize, usize)> {
    HOMES
        .iter()
        .filter_map(|home| text.find(home).map(|at| (at, home.len())))
        .min_by_key(|(at, _)| *at)
}

fn refuse(value: &Value) -> Result<()> {
    match value {
        Value::Array(items) => items.iter().try_for_each(refuse),
        Value::Object(fields) => {
            for (key, value) in fields {
                if let Some(name) = CREDENTIALS
                    .iter()
                    .find(|name| key.eq_ignore_ascii_case(name))
                {
                    return Err(Private::Field(name).into());
                }
                refuse(value)?;
            }
            Ok(())
        }
        Value::String(text) => {
            let lowered = text.to_ascii_lowercase();
            if let Some(prefix) = TOKENS.iter().find(|prefix| lowered.starts_with(*prefix)) {
                return Err(Private::Token(prefix).into());
            }
            if text.contains(KEY) {
                return Err(Private::Key.into());
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
