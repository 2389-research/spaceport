// ABOUTME: Check the exact chat excerpts that a person can approve.
// ABOUTME: Refuse an earlier reply, private metadata, attachment paths and unbounded content.
use super::*;
use spaceport_chat_protocol::{CommandId, Entry, EntryId, Question, QuestionId, Queued};

fn exchange() -> Transcript {
    let mut chat = Transcript::new("Claude");
    for kind in [
        EntryKind::User {
            text: "superseded".into(),
            files: 0,
        },
        EntryKind::Agent {
            text: "previous answer".into(),
        },
        EntryKind::User {
            text: "Check release\n📎 /tmp/private".into(),
            files: 1,
        },
        EntryKind::Thought {
            text: "private reasoning".into(),
        },
        EntryKind::Agent {
            text: "First pass".into(),
        },
        EntryKind::Agent {
            text: "Smoke checks passed".into(),
        },
    ] {
        chat.entries.push(Entry {
            id: EntryId(chat.entries.len() as u64 + 1),
            kind,
        });
    }
    chat.questions.push(Question {
        call_id: None,
        fields: vec![],
        id: QuestionId(2),
        message: "Test the updater first?".into(),
    });
    chat.queued.push(Queued {
        attachments: vec![],
        id: CommandId::random(),
        text: "unsent".into(),
    });
    chat
}

#[::std::prelude::v1::test]
fn only_current_turn_and_actual_questions_reach_the_preview() {
    let mut chat = exchange();
    let text = excerpt(&chat).lines().join("\n");
    for fact in [
        "Check release",
        "Smoke checks passed",
        "Test the updater first?",
    ] {
        assert!(text.contains(fact));
    }
    for hidden in [
        "superseded",
        "previous answer",
        "private",
        "unsent",
        "First pass",
    ] {
        assert!(!text.contains(hidden));
    }
    chat.entries.push(Entry {
        id: EntryId(7),
        kind: EntryKind::User {
            text: "New task".into(),
            files: 0,
        },
    });
    assert!(
        !excerpt(&chat)
            .lines()
            .join("\n")
            .contains("Smoke checks passed")
    );
}

#[::std::prelude::v1::test]
fn filter_private_lines_and_bound_unicode_before_generation() {
    let block = [
        "-----BEGIN EXAMPLE PRIVATE KEY-----",
        "sample-body",
        "-----END EXAMPLE PRIVATE KEY-----",
    ]
    .join("\n");
    assert_eq!(clean(&block, 120), "[omitted]");
    assert_eq!(clean(&block, 13), "[omitted]");
    let sample = "check the build\napi_key=sensitive\nread /Users/me/private\n\u{1b}finished";
    let text = clean(sample, 120);
    assert!(text.contains("check the build"));
    assert!(text.contains("finished"));
    assert!(!text.contains("sensitive") && !text.contains("private") && !text.contains('\u{1b}'));
    assert!(clean(&"無".repeat(1000), 24).chars().count() <= 24);
}

#[::std::prelude::v1::test]
fn reviewed_replies_keep_their_caveats() {
    let mut chat = exchange();
    chat.entries[5].kind = EntryKind::Agent {
        text: "Smoke checks passed on 1.2. I haven't tested the updater.".into(),
    };
    let Some(quote) = excerpt(&chat).reply else {
        panic!("missing reply")
    };
    assert_eq!(
        quote,
        "Smoke checks passed on 1.2. I haven't tested the updater."
    );
}

#[::std::prelude::v1::test]
fn editorial_handoff_is_bounded_prose_and_rejects_old_indices_and_controls() {
    let prose = "Signing blocks the build. Reconnect passed.";
    assert_eq!(
        paragraph(&serde_json::json!(prose).to_string())
            .as_deref()
            .ok(),
        Some(prose)
    );
    for invalid in [
        "[0]",
        "{}",
        "null",
        "unframed",
        r#"" ""#,
        r#""bad\u001b[31m""#,
        r#""bad\u202etext""#,
    ] {
        assert!(paragraph(invalid).is_err());
    }
    assert!(paragraph(&serde_json::json!("a".repeat(2000)).to_string()).is_err());
}
