// ABOUTME: Orders the events a recalled prompt meets: a late refusal, a poll.
// ABOUTME: Keeps the files a prompt showed and the files a browse kept apart.

use super::*;

/// Empties the composer through the field itself, as deleting every word
/// would, so a browse may begin over it again.
fn empty_composer(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    let input = view
        .read_with(cx, |view, _| {
            view.chats.pane(PANE).and_then(|pane| pane.composer.clone())
        })
        .expect("a composer");
    cx.update(|_, cx| input.update(cx, |input, cx| input.clear(cx)));
}

/// Refuses the prompt `stream` last carried.
fn refuse(stream: &mut Peer, id: spaceport_chat_protocol::CommandId) {
    send(
        stream,
        &ServerMessage::Ack {
            id,
            rejected: Some(Rejection::NotReady),
        },
    );
}

/// Polls until the prompt `text` the chat holds is no longer waiting on a
/// write nothing answered.
fn settled(
    view: &Entity<SpaceportWindow>,
    program: &Program,
    text: &str,
    cx: &mut VisualTestContext,
) {
    wait_until(|| {
        poll(view, program, cx);
        delivery(view, text, cx).is_some_and(|delivery| delivery != Delivery::Pending)
    });
}

#[gpui::test]
fn a_refusal_that_lands_while_a_browse_shows_the_words_keeps_its_files(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    // The prompt goes out with its file, and nothing has answered it when Up
    // recalls its words.
    attach(&view, "/work/two.png", cx);
    cx.simulate_input("mine");
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { id, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    assert!(
        composer_files(&view, cx).is_empty(),
        "the prompt may still run, so its files are not offered back"
    );
    // The program refuses it while the browse still shows its words.
    refuse(&mut stream, id);
    settled(&view, &program, "mine", cx);
    // Writing into the prompt makes it the person's own draft.
    cx.simulate_input("!");
    assert_eq!(composer_text(&view, cx), "mine!");
    assert!(composer_files(&view, cx).is_empty());
    // The refusal was never on screen, so the edit spends nothing: the prompt
    // and its file are still the chat's to give back.
    assert_eq!(
        held(&view, cx),
        [("mine".to_owned(), vec![PathBuf::from("/work/two.png")])]
    );
    // And the next browse shows them with the words they went out with.
    empty_composer(&view, cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    assert_eq!(
        held(&view, cx),
        [("mine".to_owned(), vec![PathBuf::from("/work/two.png")])],
        "browsing takes nothing"
    );
}

#[gpui::test]
fn a_send_after_a_late_refusal_carries_only_the_files_the_browse_showed(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    attach(&view, "/work/two.png", cx);
    cx.simulate_input("mine");
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { id, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    cx.simulate_keystrokes("up");
    refuse(&mut stream, id);
    settled(&view, &program, "mine", cx);
    // Enter sends the prompt as the browse shows it, with no files, since it
    // showed none. The refusal keeps its own.
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(
        command,
        Command::Prompt {
            text: "mine".into(),
            attachments: Vec::new(),
        }
    );
    assert_eq!(
        held(&view, cx),
        [
            ("mine".to_owned(), vec![PathBuf::from("/work/two.png")]),
            ("mine".to_owned(), Vec::new()),
        ]
    );
}

/// What a send from a recalled prompt left: the prompt that went out, the
/// composer it cleared, and what the chat still owes for its words.
struct SentPrompt {
    command: Command,
    files: Vec<PathBuf>,
    owed: Vec<(String, Vec<PathBuf>)>,
    text: String,
}

/// Recalls a refused prompt with a draft's own file parked under it, pastes
/// one line into the prompt it shows, and sends. `polled` puts the poll that
/// saves drafts between the paste and the send.
fn pasted_into_a_browse_and_sent(cx: &mut TestAppContext, polled: bool) -> SentPrompt {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    // A draft of the person's own, holding a file and nothing typed.
    attach(&view, "/work/mine.pdf", cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    // A one-line paste edits the field through itself, which no handler of
    // this window sees.
    cx.write_to_clipboard(ClipboardItem::new_string("!".into()));
    cx.simulate_keystrokes(paste_key());
    assert_eq!(composer_text(&view, cx), "mine!");
    if polled {
        poll(&view, &program, cx);
        assert_eq!(
            held(&view, cx),
            [("mine".to_owned(), vec![PathBuf::from("/work/two.png")])],
            "a poll saves and spends nothing"
        );
        assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    }
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    SentPrompt {
        command,
        files: composer_files(&view, cx),
        owed: held(&view, cx),
        text: composer_text(&view, cx),
    }
}

#[gpui::test]
fn a_paste_sent_at_once_carries_only_the_files_the_prompt_it_shows_carried(
    cx: &mut TestAppContext,
) {
    let sent = pasted_into_a_browse_and_sent(cx, false);
    assert_eq!(
        sent.command,
        Command::Prompt {
            text: "mine!".into(),
            attachments: vec![Attachment {
                path: "/work/two.png".into()
            }],
        }
    );
    // The send cleared the composer, and the draft's own file is back beside
    // it rather than gone with the prompt.
    assert_eq!(sent.text, "");
    assert_eq!(sent.files, [PathBuf::from("/work/mine.pdf")]);
    assert_eq!(
        sent.owed,
        [("mine!".to_owned(), vec![PathBuf::from("/work/two.png")])]
    );
}

#[gpui::test]
fn a_paste_sent_after_a_poll_carries_the_same_files(cx: &mut TestAppContext) {
    let sent = pasted_into_a_browse_and_sent(cx, true);
    assert_eq!(
        sent.command,
        Command::Prompt {
            text: "mine!".into(),
            attachments: vec![Attachment {
                path: "/work/two.png".into()
            }],
        }
    );
    assert_eq!(sent.text, "");
    assert_eq!(sent.files, [PathBuf::from("/work/mine.pdf")]);
    assert_eq!(
        sent.owed,
        [("mine!".to_owned(), vec![PathBuf::from("/work/two.png")])]
    );
}
