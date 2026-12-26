// ABOUTME: Prove the resume parse keeps three states, a bounded record and no saved command.
// ABOUTME: A missing, malformed or oversized record is refused, never guessed at.
use super::*;
use serde_json::{Value, json};

fn reply(body: Value) -> Result<Resume> {
    record(&Reply {
        body: serde_json::value::to_raw_value(&body)?,
        seq: 0,
    })
}

fn one(record: Value) -> Value {
    json!({"records": [record]})
}

#[test]
fn a_chosen_trusted_record_is_expected() -> Result<()> {
    let resume = reply(one(json!({
        "program": "claude",
        "chosen": true,
        "trusted": true,
        "command": "claude --continue",
        "reported_command": "claude",
        "paths": ["/home/clint/code/rex"],
    })))?;
    assert_eq!(
        resume,
        Resume::Expected {
            program: "claude".into()
        }
    );
    Ok(())
}

#[test]
fn a_chosen_record_no_rule_trusts_is_a_shell() -> Result<()> {
    for (reason, expected) in [
        ("untrusted", Reason::Untrusted),
        ("rule_gone", Reason::RuleGone),
        ("changed", Reason::Changed),
        ("something_rex_added", Reason::Unknown),
        ("rex-4", Reason::Unknown),
    ] {
        let resume = reply(one(json!({
            "program": "vim",
            "chosen": true,
            "trusted": false,
            "reason": reason,
        })))?;
        assert_eq!(
            resume,
            Resume::Shell {
                program: "vim".into(),
                reason: expected,
            },
            "{reason}"
        );
    }
    Ok(())
}

#[test]
fn another_records_choice_is_named_as_such() -> Result<()> {
    let resume = reply(json!({"records":[
        {"program":"vim", "chosen":false, "trusted":false, "reason":"not_chosen"},
        {"program":"claude", "chosen":true, "trusted":true},
    ]}))?;
    assert_eq!(
        resume,
        Resume::Expected {
            program: "claude".into()
        }
    );
    let none = reply(json!({"records":[
        {"program":"vim", "chosen":false, "trusted":true, "reason":"not_chosen"},
    ]}))?;
    assert_eq!(
        none,
        Resume::Shell {
            program: "vim".into(),
            reason: Reason::NotChosen,
        }
    );
    let bare = reply(json!({"records":[
        {"program":"vim", "chosen":false, "trusted":true},
    ]}))?;
    assert_eq!(
        bare,
        Resume::Shell {
            program: "vim".into(),
            reason: Reason::NotChosen,
        }
    );
    Ok(())
}

#[test]
fn a_terminal_without_a_record_is_unknown() -> Result<()> {
    for body in [json!({"records": []}), json!({"records": {}}), json!({})] {
        assert_eq!(reply(body)?, Resume::Unknown { gap: Gap::NoRecord });
    }
    Ok(())
}

#[test]
fn a_malformed_record_is_refused_rather_than_guessed() {
    for body in [
        json!({"records": [{"chosen": true, "trusted": true}]}),
        json!({"records": [{"program": "", "chosen": true, "trusted": true}]}),
        json!({"records": [{"program": "cl\u{1b}[31m", "chosen": true, "trusted": true}]}),
        json!({"records": [{"program": 42, "chosen": true, "trusted": true}]}),
        json!({"records": ["claude"]}),
        json!({"records": [{"program": "claude", "chosen": "yes", "trusted": true}]}),
        json!({"records": 7}),
        json!({"records": [{"program": "claude", "chosen": true, "reason": 3}]}),
    ] {
        assert!(
            matches!(
                reply(body.clone()),
                Err(Error::Resume) | Err(Error::Malformed(_))
            ),
            "{body}"
        );
    }
}

#[test]
fn too_many_or_too_long_records_are_refused() {
    let records: Vec<Value> = (0..=MAX_RECORDS)
        .map(|index| json!({"program": format!("program{index}"), "chosen": true, "trusted": true}))
        .collect();
    assert!(matches!(
        reply(json!({"records": records})),
        Err(Error::Resume)
    ));
    let long = "p".repeat(spaceport_backend::resume::MAX_PROGRAM_CHARS + 1);
    assert!(matches!(
        reply(one(
            json!({"program": long, "chosen": true, "trusted": true})
        )),
        Err(Error::Resume)
    ));
}

#[test]
fn a_saved_command_never_survives_the_parse() -> Result<()> {
    const SECRET: &str = "export API_TOKEN=sk-live-not-a-real-secret-1234";
    let parsed = reply(one(json!({
        "program": "claude",
        "chosen": true,
        "trusted": false,
        "reason": "untrusted",
        "command": SECRET,
        "reported_command": SECRET,
        "paths": ["/home/clint/.ssh/id_ed25519", SECRET],
    })))?;
    // Nothing the value carries, and nothing it prints, may hold the command
    // or a path the record named.
    let shown = format!("{parsed:?} {}", serde_json::to_string(&parsed)?);
    assert!(!shown.contains("API_TOKEN"), "{shown}");
    assert!(!shown.contains("sk-live"), "{shown}");
    assert!(!shown.contains("id_ed25519"), "{shown}");
    // A record this client refuses names no payload in its error either.
    let refused = reply(one(json!({
        "program": "p".repeat(spaceport_backend::resume::MAX_PROGRAM_CHARS + 1),
        "chosen": true,
        "trusted": true,
        "command": SECRET,
        "paths": [SECRET],
    })));
    let error = match refused {
        Err(error) => error.to_string(),
        Ok(_) => return Err(Error::Resume),
    };
    assert!(!error.contains("API_TOKEN"), "{error}");
    assert!(!error.contains("sk-live"), "{error}");
    let shape = reply(json!({"records": 7, "command": SECRET}));
    let error = match shape {
        Err(error) => error.to_string(),
        Ok(_) => return Err(Error::Resume),
    };
    assert!(!error.contains("API_TOKEN"), "{error}");
    Ok(())
}

#[test]
fn only_the_resume_change_event_is_noticed() {
    let change = json!({"type":"session_event","payload":{
        "session_id":"session:web",
        "event":{"type":"block_event","payload":{
            "block_id":"block:b-4f2a",
            "creator_name":"com.superlogical.terminal",
            "name":RESUME_CHANGED,
            "payload":{"command":"never read"}
        }}
    }});
    assert!(names_resume_change(&change.to_string()));
    for other in [
        json!({"type":"session_event","payload":{
            "session_id":"session:web",
            "event":{"type":"block_event","payload":{
                "block_id":"block:b-4f2a",
                "creator_name":"com.superlogical.terminal",
                "name":"program_status_changed","payload":{}
            }}
        }}),
        json!({"type":"session_event","payload":{"session_id":"session:web","event":{"type":"session_view_changed"}}}),
        json!({"type":"session_destroyed","payload":{}}),
        json!({"payload":{"type":"block_event","payload":{"name":RESUME_CHANGED}}}),
        json!("not an object"),
    ] {
        assert!(!names_resume_change(&other.to_string()), "{other}");
    }
}
