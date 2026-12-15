// ABOUTME: Recalls each prompt a launch kept by the exact submit it came from.
// ABOUTME: Keeps same-worded prompts apart and gives files back with their own.

use super::*;

/// The chat's target, as the record a launch kept names it.
fn chat_target(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Target {
    view.read_with(cx, |view, _| view.chats.pane(PANE).unwrap().target.clone())
}

/// The prompt `stream` last carried, with the files it went out with.
fn prompt_out(stream: &mut Peer) -> (String, Vec<Attachment>) {
    let Some(ClientMessage::Command {
        command: Command::Prompt { text, attachments },
        ..
    }) = read(stream)
    else {
        panic!("a prompt")
    };
    (text, attachments)
}

#[gpui::test]
fn two_restored_prompts_with_the_same_words_keep_their_own_files(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    let target = chat_target(&view, cx);
    // A launch ended with two prompts whose words are the same and whose
    // files are not. No transcript shows either of them.
    install_record(
        draft_store::Record {
            attachments: Vec::new(),
            draft: String::new(),
            epoch: None,
            parked: Vec::new(),
            target,
            unanswered: vec![
                sent("Review this", &["/work/a.md"], NOW - 2_000),
                sent("Review this", &["/work/b.md"], NOW - 1_000),
            ],
            updated_ms: NOW,
        },
        cx,
    );
    poll(&view, &program, cx);
    // The newest comes first, with the files that went with it.
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "Review this");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/b.md")]);
    // The one before it carries its own files, not the ones just shown.
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "Review this");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/a.md")]);
    // Sending from that step spends that prompt alone, and only its files go.
    cx.simulate_keystrokes("enter");
    assert_eq!(
        prompt_out(&mut stream),
        (
            "Review this".to_owned(),
            vec![Attachment {
                path: "/work/a.md".into()
            }]
        )
    );
    // The newer prompt is still the chat's to give back, whole.
    assert_eq!(
        held(&view, cx),
        [
            ("Review this".to_owned(), vec![PathBuf::from("/work/b.md")]),
            ("Review this".to_owned(), vec![PathBuf::from("/work/a.md")]),
        ]
    );
    // Step past the pending resend. The other submission is still reachable,
    // and the spent copy of a.md is no longer a step behind it.
    cx.simulate_keystrokes("up");
    assert!(composer_files(&view, cx).is_empty());
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "Review this");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/b.md")]);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/b.md")]);
}

#[gpui::test]
fn a_restored_prompt_whose_words_were_all_files_is_recalled_with_them(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    let target = chat_target(&view, cx);
    // A prompt carrying one file and no words is one the send guard allows,
    // so a launch that ended before it was answered kept it the same way.
    install_record(
        draft_store::Record {
            attachments: Vec::new(),
            draft: String::new(),
            epoch: None,
            parked: Vec::new(),
            target,
            unanswered: vec![
                sent("", &["/work/other.png"], NOW - 2_000),
                sent("", &["/work/only.png"], NOW - 1_000),
            ],
            updated_ms: NOW,
        },
        cx,
    );
    poll(&view, &program, cx);
    assert_eq!(composer_text(&view, cx), "");
    // Up steps onto it all the same, with the file it carried.
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/only.png")]);
    cx.simulate_keystrokes("enter");
    assert_eq!(
        prompt_out(&mut stream),
        (
            String::new(),
            vec![Attachment {
                path: "/work/only.png".into()
            }]
        )
    );
    cx.simulate_keystrokes("up up");
    assert_eq!(
        composer_files(&view, cx),
        [PathBuf::from("/work/other.png")]
    );
}

#[gpui::test]
fn a_prompt_that_carried_only_a_file_is_recalled_once_the_program_refuses_it(
    cx: &mut TestAppContext,
) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    // A prompt whose words were all in the file it carried went out, and the
    // program refused it: the send guard allows it, so it is recalled the same
    // way a prompt with words is.
    refused(&view, &program, &mut stream, ("", "/work/two.png"), cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
}

#[gpui::test]
fn a_prompt_only_the_transcript_shows_takes_no_files_from_a_launch_that_kept_it(
    cx: &mut TestAppContext,
) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(
        &view,
        &program,
        snapshot(
            cursor(1, 0),
            vec![asked(1, "review this"), agent(2, "Done.")],
        ),
        cx,
    );
    let target = chat_target(&view, cx);
    // The same words in the transcript cannot identify a restored submission.
    install_record(
        draft_store::Record {
            attachments: Vec::new(),
            draft: String::new(),
            epoch: None,
            parked: Vec::new(),
            target,
            unanswered: vec![sent("review this", &["/work/mine.md"], NOW - 1_000)],
            updated_ms: NOW,
        },
        cx,
    );
    poll(&view, &program, cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "review this");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/mine.md")]);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "review this");
    assert!(
        composer_files(&view, cx).is_empty(),
        "words alone never hand a prompt another submit's files"
    );
    // Nothing was spent either: the payload is still the chat's to give back.
    assert_eq!(
        held(&view, cx),
        [(
            "review this".to_owned(),
            vec![PathBuf::from("/work/mine.md")]
        )]
    );
}
