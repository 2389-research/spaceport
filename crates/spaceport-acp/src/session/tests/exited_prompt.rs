//! A prompt the session accepted is never lost in silence: what waits for the
//! agent started again survives its exit, and what will not be sent is named.
use super::*;

fn exit(harness: &mut Harness, code: i32) {
    harness.input(Input::AgentExited {
        code: Some(code),
        stderr: Vec::new(),
    });
}

fn send(harness: &mut Harness, text: &str) {
    harness.command(
        1,
        Command::Prompt {
            text: text.to_owned(),
            attachments: Vec::new(),
        },
    );
}

/// What the last command was answered with: `None` when it was accepted.
fn last_ack(harness: &Harness) -> Option<Rejection> {
    harness
        .session
        .handled
        .back()
        .expect("a command was handled")
        .1
}

fn queued(harness: &Harness) -> Vec<&str> {
    harness
        .transcript()
        .queued
        .iter()
        .map(|queued| queued.text.as_str())
        .collect()
}

fn asked(harness: &Harness, text: &str) -> usize {
    harness
        .transcript()
        .entries
        .iter()
        .filter(|entry| matches!(&entry.kind, EntryKind::User { text: said, .. } if said == text))
        .count()
}

fn prompts(harness: &Harness) -> Vec<Value> {
    harness
        .sent()
        .into_iter()
        .filter(|message| message["method"] == "session/prompt")
        .collect()
}

fn queued_prompt(text: &str, files: usize) -> Queued {
    Queued {
        attachments: (0..files)
            .map(|file| spaceport_chat_protocol::Attachment {
                path: format!("/work/file{file}.png"),
            })
            .collect(),
        id: CommandId::random(),
        text: text.to_owned(),
    }
}

#[test]
fn a_long_prompt_is_cut_to_120_characters_with_an_ellipsis() {
    let text = "word ".repeat(40);

    let shown = unsent_prompt(&queued_prompt(&text, 0));

    let kept: String = text.chars().take(UNSENT_SHOWN).collect();
    assert_eq!(shown, format!("{kept}…"));
    assert_eq!(shown.chars().count(), UNSENT_SHOWN + 1);
}

#[test]
fn a_prompt_at_the_limit_is_shown_whole() {
    let text = "a".repeat(UNSENT_SHOWN);

    assert_eq!(unsent_prompt(&queued_prompt(&text, 0)), text);
}

#[test]
fn a_prompt_drops_control_characters_from_the_line_it_shows() {
    assert_eq!(
        unsent_prompt(&queued_prompt("  first\u{1b}[31m line  \nsecond line", 0)),
        "first[31m line"
    );
}

#[test]
fn a_line_of_control_characters_alone_does_not_hide_the_line_below_it() {
    assert_eq!(
        unsent_prompt(&queued_prompt("\u{1b}\u{7}\n\n  real words  \nlast", 0)),
        "real words"
    );
}

#[test]
fn a_prompt_shows_only_its_first_line() {
    assert_eq!(
        unsent_prompt(&queued_prompt("\n\nkeep going\nand more", 0)),
        "keep going"
    );
}

#[test]
fn a_prompt_with_no_words_and_no_files_says_so() {
    assert_eq!(unsent_prompt(&queued_prompt("  \n\t\n", 0)), "no words");
}

#[test]
fn a_prompt_without_words_names_the_files_it_carried() {
    assert_eq!(unsent_prompt(&queued_prompt("", 1)), "a file it carried");
    assert_eq!(
        unsent_prompt(&queued_prompt("\u{1b}\n", 3)),
        "3 files it carried"
    );
    // Words win when the prompt has both.
    assert_eq!(
        unsent_prompt(&queued_prompt("look at this", 2)),
        "look at this"
    );
}

#[test]
fn a_prompt_queued_behind_a_turn_is_kept_when_the_agent_exits() {
    let mut harness = ready();
    prompt(&mut harness, 1, "first");
    send(&mut harness, "second");
    assert_eq!(last_ack(&harness), None);
    assert_eq!(queued(&harness), ["second"]);

    exit(&mut harness, 137);

    // The turn ended, and the prompt that waited behind it waits for the
    // agent that starts again rather than vanishing with the exit.
    assert_eq!(harness.transcript().turn, None);
    assert_eq!(queued(&harness), ["second"]);
    assert!(harness.transcript().status.accepts_prompts());
}

#[test]
fn a_prompt_queued_for_a_restart_survives_the_agent_exiting_again() {
    let mut harness = ready();
    exit(&mut harness, 1);
    send(&mut harness, "keep going");
    assert_eq!(last_ack(&harness), None);
    assert_eq!(queued(&harness), ["keep going"]);

    // The agent it started again exits before it opens the session.
    assert_eq!(harness.again(), Some(Some("s1".to_owned())));
    exit(&mut harness, 1);
    assert_eq!(queued(&harness), ["keep going"]);

    // A newer prompt starts it once more, behind the one already waiting.
    send(&mut harness, "and again");
    assert_eq!(last_ack(&harness), None);
    assert_eq!(queued(&harness), ["keep going", "and again"]);
    assert_eq!(harness.again(), Some(Some("s1".to_owned())));
    let initialize = harness.last_request("initialize");
    harness.respond(
        initialize["id"].as_i64().unwrap(),
        json!({"protocolVersion": 1, "agentCapabilities": {"loadSession": true}}),
    );
    let load = harness.last_request("session/load");
    harness.respond(load["id"].as_i64().unwrap(), json!({}));

    // The older prompt goes first, alone; the newer one follows its turn.
    let first = prompts(&harness);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0]["params"]["prompt"][0]["text"], "keep going");
    assert_eq!(queued(&harness), ["and again"]);
    harness.respond(
        first[0]["id"].as_i64().unwrap(),
        json!({"stopReason": "end_turn"}),
    );
    let second = prompts(&harness);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0]["params"]["prompt"][0]["text"], "and again");
    assert!(harness.transcript().queued.is_empty());
    // Each prompt reached the agent exactly once, and shows once.
    assert_eq!(
        (asked(&harness, "keep going"), asked(&harness, "and again")),
        (1, 1)
    );
}

#[test]
fn a_prompt_is_named_when_the_restart_cannot_open_the_session() {
    let mut harness = ready();
    exit(&mut harness, 1);
    send(&mut harness, "keep going");
    assert_eq!(last_ack(&harness), None);
    assert_eq!(queued(&harness), ["keep going"]);

    // The agent starts, and refuses the handshake, so nothing will send it.
    assert_eq!(harness.again(), Some(Some("s1".to_owned())));
    let initialize = harness.last_request("initialize");
    harness.fail(
        initialize["id"].as_i64().unwrap(),
        wire::Error::internal_error(),
    );

    assert!(matches!(harness.transcript().status, Status::Failed { .. }));
    assert!(harness.transcript().queued.is_empty());
    assert!(
        harness
            .notices()
            .iter()
            .any(|(level, text)| *level == NoticeLevel::Warning
                && text.contains("keep going")
                && text.contains("not sent")),
        "{:?}",
        harness.notices()
    );
}

#[test]
fn a_prompt_a_failed_session_never_sent_is_named() {
    let mut harness = ready();
    prompt(&mut harness, 1, "first");
    send(&mut harness, "second");
    assert_eq!(queued(&harness), ["second"]);

    // The agent's output ends mid-turn: the session cannot continue.
    harness.input(Input::Agent(Inbound::Closed(Some(crate::Error::Io(
        std::io::Error::other("the agent's output could not be read"),
    )))));

    assert!(matches!(harness.transcript().status, Status::Failed { .. }));
    assert!(harness.transcript().queued.is_empty());
    assert!(
        harness
            .notices()
            .iter()
            .any(|(_, text)| text.contains("second") && text.contains("not sent")),
        "{:?}",
        harness.notices()
    );
}
