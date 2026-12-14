use super::*;

/// The queued prompts' words, oldest first.
fn texts(harness: &Harness) -> Vec<&str> {
    harness
        .transcript()
        .queued
        .iter()
        .map(|queued| queued.text.as_str())
        .collect()
}

/// Sends `text` from `conn` as a prompt that waits behind the running turn.
fn wait_prompt(harness: &mut Harness, conn: u64, text: &str) {
    harness.command(
        conn,
        Command::Prompt {
            text: text.to_owned(),
            attachments: Vec::new(),
        },
    );
}

/// The words of every prompt the agent was sent since the last call.
fn sent_prompts(harness: &mut Harness) -> Vec<String> {
    harness
        .sent()
        .into_iter()
        .filter(|message| message["method"] == "session/prompt")
        .map(|message| {
            message["params"]["prompt"][0]["text"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect()
}

#[test]
fn stopping_holds_the_queue_and_drops_nothing() {
    let mut harness = ready();
    let turn = prompt(&mut harness, 0, "one");
    wait_prompt(&mut harness, 0, "two");
    wait_prompt(&mut harness, 0, "three");
    harness.command(0, Command::Stop);
    let cancel = harness.last_request("session/cancel");
    assert_eq!(cancel["params"]["sessionId"], "s1");
    assert_eq!(harness.transcript().hold, Some(QueueHold::Stopped));
    assert_eq!(texts(&harness), ["two", "three"]);
    // A stop is done when the agent settles the turn; nothing else goes out
    // before that.
    harness.respond(turn, json!({"stopReason": "cancelled"}));
    assert!(sent_prompts(&mut harness).is_empty());
    assert_eq!(texts(&harness), ["two", "three"]);
    assert!(harness.transcript().turn.is_none());
    assert_eq!(harness.transcript().status, Status::Idle);
}

#[test]
fn resume_sends_each_held_prompt_once_in_order() {
    let mut harness = ready();
    let turn = prompt(&mut harness, 0, "one");
    wait_prompt(&mut harness, 0, "two");
    wait_prompt(&mut harness, 0, "three");
    harness.command(0, Command::Stop);
    harness.respond(turn, json!({"stopReason": "cancelled"}));
    harness.command(0, Command::ResumeQueue);
    let request = harness.last_request("session/prompt");
    assert_eq!(request["params"]["prompt"][0]["text"], "two");
    assert_eq!(harness.transcript().hold, None);
    assert_eq!(texts(&harness), ["three"]);
    let two = request["id"].as_i64().unwrap();
    harness.respond(two, json!({"stopReason": "end_turn"}));
    let request = harness.last_request("session/prompt");
    assert_eq!(request["params"]["prompt"][0]["text"], "three");
    let three = request["id"].as_i64().unwrap();
    harness.respond(three, json!({"stopReason": "end_turn"}));
    assert!(harness.transcript().queued.is_empty());
    assert!(sent_prompts(&mut harness).is_empty());
}

#[test]
fn a_prompt_written_while_held_waits_behind_the_queue() {
    let mut harness = ready();
    let turn = prompt(&mut harness, 0, "one");
    wait_prompt(&mut harness, 0, "two");
    harness.command(0, Command::Stop);
    harness.respond(turn, json!({"stopReason": "cancelled"}));
    wait_prompt(&mut harness, 0, "three");
    assert!(sent_prompts(&mut harness).is_empty());
    assert_eq!(texts(&harness), ["two", "three"]);
    assert_eq!(harness.transcript().hold, Some(QueueHold::Stopped));
}

#[test]
fn a_signed_out_agent_holds_the_queue_instead_of_advancing_it() {
    let mut harness = ready();
    let turn = prompt(&mut harness, 0, "one");
    wait_prompt(&mut harness, 0, "two");
    harness.fail(turn, wire::Error::auth_required());
    assert!(sent_prompts(&mut harness).is_empty());
    assert_eq!(texts(&harness), ["two"]);
    assert_eq!(harness.transcript().hold, Some(QueueHold::SignIn));
    assert!(
        harness
            .notices()
            .iter()
            .any(|(level, text)| *level == NoticeLevel::Error && text.contains("sign in")),
        "{:?}",
        harness.notices()
    );
    // Signed in: an explicit resume sends it once, and nothing after it.
    harness.command(0, Command::ResumeQueue);
    let request = harness.last_request("session/prompt");
    assert_eq!(request["params"]["prompt"][0]["text"], "two");
    let two = request["id"].as_i64().unwrap();
    harness.respond(two, json!({"stopReason": "end_turn"}));
    assert!(sent_prompts(&mut harness).is_empty());
    assert!(harness.transcript().queued.is_empty());
}

#[test]
fn clearing_the_queue_names_every_prompt_it_drops() {
    let mut harness = ready();
    let _turn = prompt(&mut harness, 0, "one");
    wait_prompt(&mut harness, 0, "two");
    wait_prompt(&mut harness, 0, "three");
    harness.command(0, Command::ClearQueue);
    assert!(harness.transcript().queued.is_empty());
    let warnings: Vec<String> = harness
        .notices()
        .into_iter()
        .filter(|(level, _)| *level == NoticeLevel::Warning)
        .map(|(_, text)| text)
        .collect();
    assert!(
        warnings.iter().any(|text| text.contains("two")),
        "{warnings:?}"
    );
    assert!(
        warnings.iter().any(|text| text.contains("three")),
        "{warnings:?}"
    );
}

#[test]
fn stopping_with_no_turn_is_refused_and_holds_nothing() {
    let mut harness = ready();
    harness.command(0, Command::Stop);
    assert_eq!(
        harness.session.handled.back().unwrap().1,
        Some(Rejection::NotWorking)
    );
    assert_eq!(harness.transcript().hold, None);
}

#[test]
fn withdrawing_one_held_prompt_keeps_the_others_and_the_hold() {
    let mut harness = ready();
    let turn = prompt(&mut harness, 0, "one");
    wait_prompt(&mut harness, 0, "two");
    wait_prompt(&mut harness, 0, "three");
    harness.command(0, Command::Stop);
    harness.respond(turn, json!({"stopReason": "cancelled"}));
    let id = harness.transcript().queued[0].id;
    harness.command(0, Command::Unqueue { id });
    assert_eq!(texts(&harness), ["three"]);
    assert_eq!(harness.transcript().hold, Some(QueueHold::Stopped));
    assert!(sent_prompts(&mut harness).is_empty());
}

#[test]
fn cancel_still_drops_a_held_queue_and_lets_prompts_through() {
    let mut harness = ready();
    let turn = prompt(&mut harness, 0, "one");
    wait_prompt(&mut harness, 0, "two");
    harness.command(0, Command::Stop);
    harness.respond(turn, json!({"stopReason": "cancelled"}));
    assert_eq!(harness.transcript().hold, Some(QueueHold::Stopped));
    harness.command(0, Command::Cancel);
    assert!(harness.transcript().queued.is_empty());
    assert_eq!(harness.transcript().hold, None);
    prompt(&mut harness, 0, "next");
    assert_eq!(harness.transcript().status, Status::Working);
    assert!(harness.transcript().queued.is_empty());
}
