#![allow(clippy::unwrap_used)]
use super::*;
use crate::diagnostics::Record;
use tracing::Level;

mod crashes;

fn redactor() -> Redactor {
    Redactor::new(Some(Path::new("/Users/someone")))
}

#[test]
fn the_home_directory_reads_as_a_tilde() {
    assert_eq!(
        redactor().redact("local: /Users/someone/.config/herdr/config-gpui.local.toml\n"),
        "local: ~/.config/herdr/config-gpui.local.toml\n"
    );
    // Without a usable home, paths are kept.
    assert_eq!(
        Redactor::new(Some(Path::new("/"))).redact("/etc/x"),
        "/etc/x"
    );
}

#[test]
fn settings_that_name_a_secret_keep_only_their_key() {
    let text = "[coder]\noauth_client_secret = \"abc def\"\nurl = \"https://coder.example\"\ngithub.token=\"x\"\ntheme = \"Nord\"";
    assert_eq!(
        redactor().redact(text),
        "[coder]\noauth_client_secret = \"[redacted]\"\nurl = \"https://coder.example\"\ngithub.token= \"[redacted]\"\ntheme = \"Nord\""
    );
}

#[test]
fn log_fields_and_words_that_look_like_credentials_are_replaced() {
    let redactor = redactor();
    for (text, expected) in [
        (
            "INFO x request token=\"abc\" pane=w_1",
            "INFO x request token=[redacted] pane=w_1",
        ),
        // A quoted secret that does not close inside its word runs to the end
        // of the line: its own quote cannot end it, so the rest of the line goes
        // too rather than risk printing the tail of the secret.
        (
            "WARN x api_key=\"two words\" kept",
            "WARN x api_key=[redacted] [redacted] [redacted]",
        ),
        ("password: hunter2 later", "password: [redacted] later"),
        (
            "Authorization Bearer abc.def.ghi done",
            "Authorization Bearer [redacted] done",
        ),
        (
            "pushed with ghp_0123456789abcdefABCDEF0123",
            "pushed with [redacted]",
        ),
        (
            "key 9f8e7d6c5b4a39281706f5e4d3c2b1a0ffeeddcc",
            "key [redacted]",
        ),
        (
            "build branch=worktree-agent-ac102c3bf717d7bb5",
            "build branch=worktree-agent-ac102c3bf717d7bb5",
        ),
        (
            "aws wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            "aws [redacted]",
        ),
        (
            "id=550e8400e29b41d4a716446655440000 next",
            "[redacted] next",
        ),
        (
            "clone https://user:pa55@github.com/a/b.git",
            "clone https://[redacted]@github.com/a/b.git",
        ),
        // A pair past a harmless one keeps its name and loses its value: a
        // query parameter, a JSON field, and a field carrying JSON text.
        (
            "GET https://api.example.test/items?page=2&access_token=abc123",
            "GET https://api.example.test/items?page=2&access_token=[redacted]",
        ),
        (
            "body {\"detail\":\"refused\",\"api_key\":\"short\"}",
            "body {\"detail\":\"refused\",\"api_key\":\"[redacted]\"}",
        ),
        (
            "detail=\"{\\\"password\\\":\\\"hunter2\\\"}\"",
            "detail=\"{\\\"password\\\":\\\"[redacted]\\\"}\"",
        ),
        (
            "url=\"https://example.test/a?page=2\" theme=Nord",
            "url=\"https://example.test/a?page=2\" theme=Nord",
        ),
        ("flags {\"ok\":true,\"n\":1}", "flags {\"ok\":true,\"n\":1}"),
        // A quoted value holds the words after it: only its own last quote
        // ends it, so a space or an escaped quote inside it leaks nothing.
        (
            "detail=\"{\\\"password\\\":\\\"seed pass\\\"}\"",
            "detail=\"{\\\"password\\\":\\\"[redacted] [redacted]",
        ),
        (
            "{\"a\":\"b\",\"password\":\"ab\\\"cd\"}",
            "{\"a\":\"b\",\"password\":\"[redacted]\"}",
        ),
        (
            "{\"a\":\"b\",\"password\":\"ab\\\\\\\"cd\"}",
            "{\"a\":\"b\",\"password\":\"[redacted]\"}",
        ),
        ("B=--password='x'", "B=--password='[redacted]'"),
        (
            "path /Users/someone/code/a-very-long-directory-name-with-digits-0123456789",
            "path ~/code/a-very-long-directory-name-with-digits-0123456789",
        ),
        (
            "[2025-09-26 15:03:45] INFO plain",
            "[2025-09-26 15:03:45] INFO plain",
        ),
    ] {
        assert_eq!(redactor.redact(text), expected, "{text}");
    }
}

/// A bundle quotes the newest log records through the same redactor, so a
/// synthetic secret planted in one never reaches the file, wherever its pair
/// sits in the line: a typed field, a query parameter after a harmless one, or
/// a JSON body inside a message.
#[test]
fn seeded_secrets_in_quoted_log_records_do_not_reach_the_bundle() {
    let dir = tempfile::tempdir().unwrap();
    let current = dir.path().join("spaceport.jsonl");
    let previous = dir.path().join("spaceport.1.jsonl");
    let token = "ghp_16C7e42F292c6912E7710c838347Ae178B4a";
    let password = "seedpass-Xq72Lm";
    let mut field = Record::fixture(Level::DEBUG, "connected");
    field.target = "spaceport_client::worker".into();
    field
        .fields
        .insert("token".into(), serde_json::Value::String(token.into()));
    let mut message = Record::fixture(Level::INFO, "request finished");
    message.target = "spaceport_client::request".into();
    message.fields.insert(
        "url".into(),
        serde_json::Value::String(format!(
            "https://api.example.test/v1/items?page=2&access_token={token}"
        )),
    );
    let mut body = Record::fixture(Level::WARN, "refused");
    body.target = "spaceport_acp::session".into();
    body.fields.insert(
        "detail".into(),
        serde_json::Value::String(format!(
            "{{\"detail\":\"refused\",\"password\":\"{password}\"}}"
        )),
    );
    // A value with a space and a value with a quote inside it: the record
    // keeps both, so each splits or escapes inside the word the bundle quotes.
    let spaced = "seedalpha seedomega";
    let mut with_space = Record::fixture(Level::WARN, "spaced value");
    with_space.target = "spaceport_acp::session".into();
    with_space.fields.insert(
        "spaced".into(),
        serde_json::Value::String(format!("{{\"password\":\"{spaced}\"}}")),
    );
    let quoted = "zin\"zap";
    let mut with_quote = Record::fixture(Level::WARN, "quoted value");
    with_quote.target = "spaceport_acp::session".into();
    with_quote.fields.insert(
        "quoted".into(),
        serde_json::Value::String(format!(
            "{{\"password\":\"{}\"}}",
            quoted.replace('"', "\\\"")
        )),
    );
    // A value holding both: a passphrase's own quotes end the words the record
    // splits on, so the rest of it would print unless redaction holds the line.
    let mut with_both = Record::fixture(Level::WARN, "quoted passphrase");
    with_both.target = "spaceport_acp::session".into();
    with_both.fields.insert(
        "passphrase".into(),
        serde_json::Value::String("{\"password\":\"seedquoted \\\"seedsaid\\\" seedtail\"}".into()),
    );
    // A first-pair single-quoted value with a space inside it: the opening
    // quote arms the continuation, so neither word of the secret survives.
    let mut with_single = Record::fixture(Level::WARN, "single quoted password='seedone seedtwo'");
    with_single.target = "spaceport_acp::session".into();
    std::fs::write(&previous, "").unwrap();
    for record in [
        &field,
        &message,
        &body,
        &with_space,
        &with_quote,
        &with_both,
        &with_single,
    ] {
        let line = serde_json::to_string(record).unwrap();
        let mut text = std::fs::read_to_string(&current).unwrap_or_default();
        text.push_str(&line);
        text.push('\n');
        std::fs::write(&current, text).unwrap();
    }
    let records = logs::tail(&previous, &current, 10).unwrap();
    let quoted: Vec<_> = records.iter().map(Arc::as_ref).collect();
    let bundle = redactor().redact(&logs::lines_of(&quoted));
    // The records are quoted, so a redacted value is missing and not the line.
    for kept in ["request finished", "refused", "spaceport_client::worker"] {
        assert!(bundle.contains(kept), "{kept} was lost:\n{bundle}");
    }
    for secret in [token, password] {
        assert!(!bundle.contains(secret), "{secret} reached:\n{bundle}");
    }
    // Neither half of a value that the record split or escaped survives.
    for fragment in [
        "seedalpha",
        "seedomega",
        "zin",
        "zap",
        "seedquoted",
        "seedsaid",
        "seedtail",
        "seedone",
        "seedtwo",
    ] {
        assert!(!bundle.contains(fragment), "{fragment} reached:\n{bundle}");
    }
}

#[test]
fn a_bundle_never_replaces_an_existing_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bundle.txt");
    write_new(&path, "first").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "first");
    assert!(matches!(
        write_new(&path, "second"),
        Err(crate::Error::BundleExists { .. })
    ));
    assert!(matches!(
        diagnostics(&path),
        Err(crate::Error::BundleExists { .. })
    ));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "first");
    // Nothing is left behind beside it.
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn overrides_are_summarized_and_never_quoted() {
    let file = "theme = \"Nord\"\n[terminal]\nsize = 14\n[github]\nprofile = { token = \"short\" }\nnote = \"hunter2\"\ntoken_mode = \"x\"\nhosts = [\"a\", \"b\"]\n";
    assert_eq!(
        summary(file),
        "github.hosts = <list of 2>\ngithub.note = <text, 7 characters>\ngithub.profile.token = <text, 5 characters>\ngithub.token_mode = <text, 1 characters>\nterminal.size = 14\ntheme = \"Nord\"\n"
    );
    for leaked in ["short", "hunter2"] {
        assert!(!summary(file).contains(leaked), "{leaked}");
    }
    // A parser error would quote the file, so none is shown.
    assert_eq!(summary("token = \"oops"), "(does not parse as TOML)\n");
}

/// A quoted secret value holds the words after it until its own unescaped
/// closer: every opening quote form arms the continuation, and a value with no
/// opening quote ends at its own word — pinned so the accepted leak stays
/// visible.
#[test]
fn quoted_secret_values_redact_to_the_end_of_the_line() {
    let redactor = redactor();
    for (text, expected) in [
        // The word's first pair arms the same continuation for every quote
        // form: a single-quoted or escaped-quote value left open here holds
        // the words after it, so no tail of the secret prints.
        (
            "WARN x password='ab cd'",
            "WARN x password=[redacted] [redacted]",
        ),
        (
            "WARN x cookie=\"say \\\"hi\\\" there\"",
            "WARN x cookie=[redacted] [redacted] [redacted]",
        ),
        // An escaped quote inside the value is part of the value, not its
        // closer, and a lone quote opens nothing: neither prints a tail.
        (
            "WARN x --password=\"ab\\\"cd ef\"",
            "WARN x --password=[redacted] [redacted]",
        ),
        (
            "WARN x password=\" hunter2\"",
            "WARN x password=[redacted] [redacted]",
        ),
        // A bare value ends at its own word: a secret with no opening quote
        // keeps its tail, by design (the same rule that keeps `later` in
        // `password: hunter2 later`). Pinned here so the accepted leak stays
        // visible.
        (
            "WARN x password=say \\\"hi\\\" there",
            "WARN x password=[redacted] \\\"hi\\\" there",
        ),
        (
            "detail=\"{\\\"password\\\":\\\"say \\\\\\\"hi\\\\\\\" there\\\"}\"",
            "detail=\"{\\\"password\\\":\\\"[redacted] [redacted] [redacted]",
        ),
    ] {
        assert_eq!(redactor.redact(text), expected, "{text}");
    }
}
