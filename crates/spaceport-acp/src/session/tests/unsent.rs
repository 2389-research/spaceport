//! What a prompt's request does not carry the way the file was attached is
//! named in the transcript, at the boundary where it happened: the picture
//! the agent was not given, the file it read as a link, the one that went
//! with nothing at all.
use super::*;
use crate::files::{Accepts, MAX_IMAGE};
use crate::harness::Out;
use spaceport_chat_protocol::{Attachment, Command, NoticeLevel};

const ALL: Accepts = Accepts {
    embedded: true,
    image: true,
};

fn attach(path: &std::path::Path) -> Attachment {
    Attachment {
        path: path.display().to_string(),
    }
}

/// The session hears that the agent left the pictures at `pictures` out of
/// the request it was given.
fn omitted(harness: &mut Harness, session: &str, pictures: &[usize]) {
    let Out::Session(Inbound::Notification { method, params }) =
        crate::harness::omitted::omitted(session, pictures)
    else {
        panic!("an omission is a notification");
    };
    harness.input(Input::Agent(Inbound::Notification { method, params }));
}

/// Whether the transcript shows a picture the person attached.
fn shows_a_picture(harness: &Harness) -> bool {
    harness
        .transcript()
        .entries
        .iter()
        .any(|entry| matches!(&entry.kind, EntryKind::Image { .. }))
}

/// A session whose agent takes pictures, sent a prompt with the pictures
/// `names` in `dir`.
fn pictured(dir: &tempfile::TempDir, names: &[&str]) -> Harness {
    let attachments: Vec<Attachment> = names
        .iter()
        .map(|name| {
            let path = dir.path().join(name);
            std::fs::write(&path, b"\x89PNG\r\n\x1a\nfake").unwrap();
            attach(&path)
        })
        .collect();
    let mut harness = ready();
    harness.session.accepts = ALL;
    harness.command(
        0,
        Command::Prompt {
            text: "compare".to_owned(),
            attachments,
        },
    );
    harness
}

#[test]
fn a_picture_the_agent_takes_no_images_for_is_not_shown_as_sent() {
    let dir = tempfile::tempdir().unwrap();
    let shot = dir.path().join("shot.png");
    std::fs::write(&shot, b"\x89PNG\r\n\x1a\nfake").unwrap();
    let mut harness = ready();
    harness.command(
        0,
        Command::Prompt {
            text: "look".to_owned(),
            attachments: vec![attach(&shot)],
        },
    );
    assert_eq!(
        harness.last_request("session/prompt")["params"]["prompt"][1]["type"],
        "resource_link",
        "the agent was given a link, not the picture"
    );
    assert!(!shows_a_picture(&harness));
    assert!(matches!(
        &harness.transcript().entries[0].kind,
        EntryKind::User { text, files: 1 } if text == "look\n\u{1f4ce} shot.png"
    ));
    assert_eq!(
        harness.notices(),
        [(
            NoticeLevel::Warning,
            "Not sent as attached: shot.png (this agent takes no images).".to_owned(),
        )]
    );
}

#[test]
fn a_picture_over_the_bytes_a_prompt_carries_is_not_shown_as_sent() {
    let dir = tempfile::tempdir().unwrap();
    let shot = dir.path().join("big.png");
    std::fs::write(&shot, vec![b'a'; MAX_IMAGE as usize + 1]).unwrap();
    let mut harness = ready();
    harness.session.accepts = ALL;
    harness.command(
        0,
        Command::Prompt {
            text: String::new(),
            attachments: vec![attach(&shot)],
        },
    );
    assert_eq!(
        harness.last_request("session/prompt")["params"]["prompt"][0]["type"],
        "resource_link"
    );
    assert!(!shows_a_picture(&harness));
    assert_eq!(
        harness.notices(),
        [(
            NoticeLevel::Warning,
            "Not sent as attached: big.png (larger than a prompt carries).".to_owned(),
        )]
    );
}

#[test]
fn a_file_gone_before_a_queued_prompt_goes_is_not_shown_as_sent() {
    let dir = tempfile::tempdir().unwrap();
    let notes = dir.path().join("notes.md");
    std::fs::write(&notes, "# Notes\n").unwrap();
    let mut harness = ready();
    harness.session.accepts = ALL;
    let running = prompt(&mut harness, 0, "go");
    harness.command(
        0,
        Command::Prompt {
            text: "and this".to_owned(),
            attachments: vec![attach(&notes)],
        },
    );
    // The prompt waits for the turn, and the file goes in the meantime.
    std::fs::remove_file(&notes).unwrap();
    assert!(harness.notices().is_empty(), "nothing was sent yet");
    harness.respond(running, json!({"stopReason": "end_turn"}));
    assert_eq!(
        harness.notices(),
        [(
            NoticeLevel::Warning,
            "Not sent as attached: notes.md (unreadable when the prompt went out).".to_owned(),
        )]
    );
}

#[test]
fn pictures_the_agent_left_out_are_named_where_they_were_shown() {
    let dir = tempfile::tempdir().unwrap();
    let mut harness = pictured(&dir, &["first.png", "second.png"]);
    assert!(
        shows_a_picture(&harness),
        "the transcript keeps both pictures the person attached"
    );
    omitted(&mut harness, "s1", &[0]);
    assert_eq!(
        harness.notices(),
        [(
            NoticeLevel::Warning,
            "Not sent as attached: first.png (past the pictures one request carries).".to_owned(),
        )],
        "the one pi left out is named, and the other is not"
    );
}

#[test]
fn the_omission_report_names_the_picture_at_its_position() {
    let dir = tempfile::tempdir().unwrap();
    let mut harness = pictured(&dir, &["first.png", "second.png"]);
    omitted(&mut harness, "s1", &[1]);
    assert_eq!(
        harness.notices(),
        [(
            NoticeLevel::Warning,
            "Not sent as attached: second.png (past the pictures one request carries).".to_owned(),
        )],
        "a position names the picture that came there, not the first"
    );
    // A report of no picture, or of one the request never had, says nothing.
    let mut harness = pictured(&dir, &["first.png", "second.png"]);
    omitted(&mut harness, "s1", &[]);
    omitted(&mut harness, "s1", &[7]);
    assert!(harness.notices().is_empty());
}

#[test]
fn an_omission_in_another_session_names_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut harness = pictured(&dir, &["shot.png"]);
    omitted(&mut harness, "another", &[0]);
    assert!(harness.notices().is_empty());
}

#[test]
fn files_that_go_as_attached_say_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let notes = dir.path().join("notes.md");
    let shot = dir.path().join("shot.png");
    std::fs::write(&notes, "# Notes\n").unwrap();
    std::fs::write(&shot, b"\x89PNG\r\n\x1a\nfake").unwrap();
    let mut harness = ready();
    harness.session.accepts = ALL;
    harness.command(
        0,
        Command::Prompt {
            text: "look".to_owned(),
            attachments: vec![attach(&notes), attach(&shot)],
        },
    );
    let prompt = &harness.last_request("session/prompt")["params"]["prompt"];
    let kinds: Vec<&str> = prompt
        .as_array()
        .unwrap()
        .iter()
        .map(|block| block["type"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["text", "resource", "image"]);
    assert!(shows_a_picture(&harness));
    assert!(
        harness.notices().is_empty(),
        "nothing was left out, so nothing is said"
    );
}
