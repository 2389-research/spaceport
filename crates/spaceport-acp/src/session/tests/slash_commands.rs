use super::*;
use spaceport_chat_protocol::Attachment;

/// The text blocks of the prompt the agent received, in order. An ACP agent
/// joins them and runs a slash command only when the first character is `/`,
/// so anything ahead of the person's words hides the command.
fn text_blocks(request: &Value) -> Vec<&str> {
    request["params"]["prompt"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|block| block["type"] == "text")
        .map(|block| block["text"].as_str().unwrap())
        .collect()
}

fn attached(path: &std::path::Path) -> Attachment {
    Attachment {
        path: path.display().to_string(),
    }
}

/// A command the person typed reaches the agent as the first text block,
/// word for word, with nothing ahead of it.
#[test]
fn a_slash_command_is_the_first_text_block_the_agent_gets() {
    let mut harness = ready();
    let client = harness.subscribe(1, false, None);
    harness.command(
        1,
        Command::Prompt {
            text: "/review pr".to_owned(),
            attachments: Vec::new(),
        },
    );
    let request = harness.last_request("session/prompt");
    assert_eq!(
        request["params"]["prompt"][0],
        json!({"type": "text", "text": "/review pr"})
    );
    assert_eq!(text_blocks(&request).join(""), "/review pr");
    assert_eq!(
        drain(&client)
            .iter()
            .filter(|message| matches!(message, ServerMessage::Ack { .. }))
            .count(),
        1,
        "the command is taken, not refused"
    );
    assert!(matches!(
        &harness.transcript().entries[0].kind,
        EntryKind::User { text, files: 0 } if text == "/review pr"
    ));
}

/// Files sent with a command do not come between the person's words and the
/// agent, even though the transcript lists them under those words.
#[test]
fn a_slash_command_keeps_its_leading_slash_when_files_go_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let diff = dir.path().join("pr.diff");
    std::fs::write(&diff, "--- a\n+++ b\n").unwrap();
    for accepts in [
        crate::files::Accepts::default(),
        crate::files::Accepts {
            embedded: true,
            image: true,
        },
    ] {
        let mut harness = ready();
        harness.session.accepts = accepts;
        harness.command(
            0,
            Command::Prompt {
                text: "/review pr".to_owned(),
                attachments: vec![attached(&diff)],
            },
        );
        let request = harness.last_request("session/prompt");
        let blocks = request["params"]["prompt"].as_array().unwrap();
        assert_eq!(blocks[0]["type"], "text", "{accepts:?}");
        assert_eq!(blocks[0]["text"], "/review pr", "{accepts:?}");
        assert_eq!(
            text_blocks(&request).join(""),
            "/review pr",
            "the text an agent joins still starts with the command, {accepts:?}"
        );
        assert_eq!(blocks.len(), 2, "and the file follows it, {accepts:?}");
        // The transcript says a file went along, which the agent is not
        // told in the prompt's words.
        assert!(matches!(
            &harness.transcript().entries[0].kind,
            EntryKind::User { text, files: 1 } if text.starts_with("/review pr\n")
        ));
    }
}

/// A command sent while a turn runs goes out when the turn ends, still
/// leading its prompt.
#[test]
fn a_queued_slash_command_still_leads_when_it_goes() {
    let mut harness = ready();
    let turn = prompt(&mut harness, 0, "one");
    harness.command(
        0,
        Command::Prompt {
            text: "/review pr".to_owned(),
            attachments: Vec::new(),
        },
    );
    assert_eq!(harness.transcript().queued.len(), 1);
    harness.respond(turn, json!({"stopReason": "end_turn"}));
    let request = harness.last_request("session/prompt");
    assert_eq!(request["params"]["prompt"][0]["text"], "/review pr");
    assert_eq!(text_blocks(&request), ["/review pr"]);
}

/// Words that only mention a slash are the person's words: nothing is
/// stripped, and no command is put in front of them either.
#[test]
fn words_that_mention_a_slash_are_not_read_as_a_command() {
    for words in [
        "look at /etc/hosts, /review is wrong",
        "please run /review",
        "/",
    ] {
        let mut harness = ready();
        harness.command(
            0,
            Command::Prompt {
                text: words.to_owned(),
                attachments: Vec::new(),
            },
        );
        let request = harness.last_request("session/prompt");
        assert_eq!(request["params"]["prompt"][0]["text"], words);
        assert_eq!(text_blocks(&request), [words]);
        assert!(matches!(
            &harness.transcript().entries[0].kind,
            EntryKind::User { text, files: 0 } if text == words
        ));
    }
}
