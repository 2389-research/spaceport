// ABOUTME: Keeps the files a browse parked out of sight apart from a draft's.
// ABOUTME: Gives each list back to its owner across a restart, before and after a send.

use super::*;
use gpui::ClipboardItem;
use spaceport_chat_protocol::{Command, Rejection};

/// The pane every chat regression fixture reports.
const PANE: &str = "w1:p1";

/// The paste key this machine's fields bind, so a paste is a real one.
fn paste_key() -> &'static str {
    if cfg!(target_os = "macos") {
        "cmd-v"
    } else {
        "ctrl-shift-v"
    }
}

/// Attaches one file to the chat's next prompt.
fn attach(view: &Entity<SpaceportWindow>, path: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.attach_chat_files(PANE, vec![PathBuf::from(path)], window, cx);
        });
    });
}

/// Sends `text` with `path` and has the program refuse it, until the chat
/// holds the prompt as one a person may take back, with the files it carried.
fn refused(
    view: &Entity<SpaceportWindow>,
    program: &Program,
    stream: &mut Peer,
    (text, path): (&str, &str),
    cx: &mut VisualTestContext,
) {
    attach(view, path, cx);
    cx.simulate_input(text);
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, id }) = read(stream) else {
        panic!("a prompt")
    };
    assert_eq!(
        command,
        Command::Prompt {
            text: text.into(),
            attachments: vec![Attachment { path: path.into() }],
        }
    );
    send(
        stream,
        &ServerMessage::Ack {
            id,
            rejected: Some(Rejection::NotReady),
        },
    );
    wait_until(|| {
        poll(view, program, cx);
        view.read_with(cx, |view, _| {
            view.chats.pane(PANE).is_some_and(|pane| {
                pane.outbox
                    .submissions
                    .iter()
                    .all(|held| held.delivery != Delivery::Pending)
            })
        })
    });
}

#[test]
fn a_file_written_before_the_parked_field_reads_as_a_draft_with_none() {
    // A launch before this field existed wrote one list for a draft's files.
    let file = serde_json::json!({
        "version": 1,
        "records": [{
            "attachments": ["/work/draft.md"],
            "draft": "Half a thought",
            "target": target("p1", A),
            "unanswered": [],
            "updated_ms": NOW,
        }],
    })
    .to_string();
    let records = draft_store::parse(file.as_bytes(), NOW).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].attachments, [PathBuf::from("/work/draft.md")]);
    assert!(records[0].parked.is_empty());
}

#[test]
fn a_record_past_the_parked_limit_is_refused() {
    let many: Vec<PathBuf> = (0..=MAX_FILES)
        .map(|index| PathBuf::from(format!("/w/{index}")))
        .collect();
    let file = serde_json::json!({
        "version": 1,
        "records": [{
            "attachments": [],
            "draft": "",
            "parked": many,
            "target": target("p1", A),
            "unanswered": [],
            "updated_ms": NOW,
        }],
    })
    .to_string();
    assert!(matches!(
        draft_store::parse(file.as_bytes(), NOW),
        Err(draft_store::Error::Files {
            limit: MAX_FILES,
            ..
        })
    ));
}

#[gpui::test]
fn sending_after_restart_keeps_the_same_file_for_the_next_draft(cx: &mut TestAppContext) {
    restart_and_send(cx, "/work/two.png");
}

#[test]
fn a_restored_draft_still_keeps_a_parked_file_off_the_prompt_it_shows() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let first = target("p1", A);
    // A browse whose words the person deleted leaves no draft of their own,
    // and only the prompt's file on screen.
    let mut store = Store::at(Some(path.clone()), NOW);
    store
        .write(
            std::slice::from_ref(&first),
            vec![draft_store::Record {
                attachments: vec![PathBuf::from("/work/two.png")],
                draft: String::new(),
                epoch: None,
                parked: vec![PathBuf::from("/work/mine.pdf")],
                target: first.clone(),
                unanswered: Vec::new(),
                updated_ms: NOW,
            }],
            NOW,
        )
        .unwrap();
    store.finish();

    // The next launch puts each file back where it was: the prompt's in the
    // composer, the draft's still waiting under it.
    let mut chats = chats_showing(&first);
    let mut store = Store::at(Some(path), NOW + 1_000);
    poll_drafts(&mut chats, &mut store, &[], NOW + 1_000);
    let pane = chats.pane_mut("p1").unwrap();
    assert_eq!(pane.attachments, [PathBuf::from("/work/two.png")]);
    assert_eq!(pane.parked, [PathBuf::from("/work/mine.pdf")]);
}

#[gpui::test]
fn an_edited_recalled_prompt_sends_only_the_file_it_shows_after_a_restart(cx: &mut TestAppContext) {
    restart_and_send(cx, "/work/mine.pdf");
}

fn restart_and_send(cx: &mut TestAppContext, parked: &str) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    cx.update(|_, cx| Store::at(Some(path.clone()), NOW).install(cx));
    // A prompt the program never answered left the chat with its own file,
    // and the draft underneath may independently refer to the same path.
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    attach(&view, parked, cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    // One line pasted in edits the prompt through the field itself, which the
    // chat's own key handling never sees.
    cx.write_to_clipboard(ClipboardItem::new_string("!".into()));
    cx.simulate_keystrokes(paste_key());
    assert_eq!(composer_text(&view, cx), "mine!");
    poll(&view, &program, cx);
    // The poll keeps the file the edited prompt would carry apart from the one
    // the draft holds out of sight.
    let target = shown_target(&view, cx);
    let saved = cx
        .update(|_, cx| {
            Store::of(cx)
                .and_then(|store| store.record(&target))
                .cloned()
        })
        .expect("a record for this chat");
    assert_eq!(saved.draft, "mine!");
    assert_eq!(saved.attachments, [PathBuf::from("/work/two.png")]);
    assert_eq!(saved.parked, [PathBuf::from(parked)]);

    // The launch ends here, and what its file holds keeps the two lists apart.
    let ended = cx
        .update(|_, cx| Store::of_mut(cx).map(std::mem::take))
        .expect("the store");
    ended.finish();
    let written = draft_store::parse(&fs::read(&path).unwrap(), NOW).unwrap();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].attachments, [PathBuf::from("/work/two.png")]);
    assert_eq!(written[0].parked, [PathBuf::from(parked)]);

    // The next launch opens the same pane, takes the draft back, and sends it.
    cx.update(|_, cx| Store::at(Some(path), NOW + 1_000).install(cx));
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    assert_eq!(composer_text(&view, cx), "mine!");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    // Only the file the prompt it came from carried goes out.
    assert_eq!(
        command,
        Command::Prompt {
            text: "mine!".into(),
            attachments: vec![Attachment {
                path: "/work/two.png".into()
            }],
        }
    );
    // Sending one prompt does not consume the next draft's attachment.
    assert_eq!(composer_files(&view, cx), [PathBuf::from(parked)]);
}
