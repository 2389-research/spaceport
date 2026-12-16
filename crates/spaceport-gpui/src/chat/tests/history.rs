//! A conversation the program trimmed: the boundary above the oldest entry it
//! kept says so, and a conversation whole from its start shows none. Up and
//! Down step through earlier prompts too, each with the files it went out
//! with, and browsing alone never spends a prompt a person may still want.

use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::{
    SpaceportWindow,
    chat::{
        draft_store::{self, Recovery, Store},
        session::Delivery,
    },
    window::MockPeer,
};
use gpui::{ClipboardItem, Entity, TestAppContext, VisualTestContext, px};
use spaceport_chat_protocol::{Attachment, Command, Rejection};
use spaceport_client::ConnectTarget;

mod identity;
mod timing;

/// The oldest entries of a conversation longer than the transcript's budget.
fn trimmed() -> ServerMessage {
    let mut message = snapshot(
        cursor(1, 0),
        vec![
            agent(1, "An answer from earlier."),
            agent(2, "Another answer from earlier."),
            agent(3, "The answer kept at the top."),
        ],
    );
    if let ServerMessage::Snapshot { transcript, .. } = &mut message {
        transcript.truncated = true;
    }
    message
}

fn redraw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// Opens the chat with `message` and draws it.
fn opened(
    cx: &mut TestAppContext,
    message: ServerMessage,
) -> (Entity<SpaceportWindow>, MockPeer, &mut VisualTestContext) {
    let (view, peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, message, cx);
    redraw(&view, cx);
    (view, peer, cx)
}

#[gpui::test]
fn a_trimmed_conversation_says_so_above_the_oldest_entry_it_kept(cx: &mut TestAppContext) {
    let (_view, _peer, cx) = opened(cx, trimmed());
    let boundary = cx
        .debug_bounds("chat-history-boundary")
        .expect("the boundary shows");
    let oldest = cx.debug_bounds("chat-prose").expect("an entry");
    assert!(
        boundary.size.height > px(0.),
        "the boundary takes its own line: {boundary:?}"
    );
    assert!(
        boundary.bottom() <= oldest.top(),
        "the boundary sits above the oldest entry kept: {boundary:?} {oldest:?}"
    );
    let transcript = cx.debug_bounds("chat-transcript").expect("the transcript");
    assert!(
        boundary.top() >= transcript.top() && boundary.bottom() <= transcript.bottom(),
        "the boundary scrolls with the conversation: {boundary:?} {transcript:?}"
    );
}

#[gpui::test]
fn a_conversation_whole_from_its_start_shows_no_boundary(cx: &mut TestAppContext) {
    let (_view, _peer, cx) = opened(
        cx,
        snapshot(
            cursor(1, 0),
            vec![agent(1, "The first thing said."), agent(2, "The answer.")],
        ),
    );
    assert!(
        cx.debug_bounds("chat-history-boundary").is_none(),
        "nothing was dropped, so nothing is stated"
    );
}

#[gpui::test]
fn the_boundary_appears_where_the_oldest_entries_are_dropped(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let entries = (1..=6)
        .map(|id| agent(id, "An answer kept so far."))
        .collect();
    let mut stream = attach_with(&view, &program, snapshot(cursor(1, 0), entries), cx);
    redraw(&view, cx);
    assert!(
        cx.debug_bounds("chat-history-boundary").is_none(),
        "the conversation still starts at its first entry"
    );
    // The program trims the transcript while the reader keeps it open.
    send(
        &mut stream,
        &change(Change::Truncate { before: EntryId(5) }, cursor(1, 1)),
    );
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p1")
                .unwrap()
                .session
                .transcript()
                .entries
                .first()
                .is_some_and(|entry| entry.id == EntryId(5))
        })
    });
    redraw(&view, cx);
    let boundary = cx
        .debug_bounds("chat-history-boundary")
        .expect("the boundary follows the trim");
    let oldest = cx.debug_bounds("chat-prose").expect("an entry");
    assert!(
        boundary.bottom() <= oldest.top(),
        "{boundary:?} above {oldest:?}"
    );
}

#[gpui::test]
fn a_trimmed_conversation_still_opens_at_its_end_and_follows(cx: &mut TestAppContext) {
    let (view, _peer, cx) = opened(cx, trimmed());
    let behind = view.read_with(cx, |view, _| {
        let list = &view.chats.pane("w1:p1").unwrap().list;
        f32::from(list.max_offset_for_scrollbar().y + list.scroll_px_offset_for_scrollbar().y)
    });
    assert!(
        behind <= 1.,
        "the boundary does not stop the list following: {behind}"
    );
    let boundary = cx.debug_bounds("chat-history-boundary").unwrap();
    let oldest = cx.debug_bounds("chat-prose").unwrap();
    assert!(
        boundary.bottom() <= oldest.top(),
        "the oldest entry kept follows the boundary: {boundary:?} {oldest:?}"
    );
}

/// The pane every chat regression fixture reports.
const PANE: &str = "w1:p1";

/// A passed millisecond, so every stamp in these tests is chosen, not read.
const NOW: u64 = 1_700_000_000_000;

fn idle() -> ServerMessage {
    snapshot(cursor(1, 0), vec![agent(1, "Ready.")])
}

/// A prompt the session already shows, as another client sent it.
fn asked(id: u64, text: &str) -> Entry {
    Entry {
        id: EntryId(id),
        kind: EntryKind::User {
            text: text.into(),
            files: 0,
        },
    }
}

/// A prompt a launch submitted and never saw answered, with its files.
fn sent(text: &str, files: &[&str], created_ms: u64) -> Recovery {
    Recovery {
        attachments: files.iter().map(PathBuf::from).collect(),
        created_ms,
        epoch: None,
        text: text.into(),
    }
}

/// Installs a store holding `record`, as a launch that ended would leave it.
fn install_record(mut record: draft_store::Record, cx: &mut TestAppContext) {
    let target = record.target.clone();
    let now = now_ms();
    record.updated_ms = now;
    cx.update(|cx| {
        let mut store = Store::at(None, now);
        store
            .write(std::slice::from_ref(&target), vec![record], now)
            .unwrap();
        store.install(cx);
    });
}

/// What the chat's composer holds, as a person reads it.
fn composer_text(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        view.chats
            .pane(PANE)
            .and_then(|pane| pane.composer.clone())
            .map(|input| input.read(cx).text().to_owned())
            .unwrap_or_default()
    })
}

/// The files the chat would send with its next prompt.
fn composer_files(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Vec<PathBuf> {
    view.read_with(cx, |view, _| {
        view.chats
            .pane(PANE)
            .map(|pane| pane.attachments.clone())
            .unwrap_or_default()
    })
}

/// Every payload the chat still holds, with the files each carried.
fn held(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Vec<(String, Vec<PathBuf>)> {
    view.read_with(cx, |view, _| {
        view.chats
            .pane(PANE)
            .map(|pane| {
                pane.outbox
                    .submissions
                    .iter()
                    .map(|held| (held.text.clone(), held.files()))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// How far the prompt `text` the chat holds for its person has got.
fn delivery(
    view: &Entity<SpaceportWindow>,
    text: &str,
    cx: &mut VisualTestContext,
) -> Option<Delivery> {
    view.read_with(cx, |view, _| {
        view.chats.pane(PANE).and_then(|pane| {
            pane.outbox
                .submissions
                .iter()
                .find(|held| held.text == text)
                .map(|held| held.delivery)
        })
    })
}

/// Attaches one file to the chat's next prompt.
fn attach(view: &Entity<SpaceportWindow>, path: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.attach_chat_files(PANE, vec![PathBuf::from(path)], window, cx);
        });
    });
}

/// Sends `text` with `path` attached and has the program refuse it, until the
/// chat holds the prompt as one a person may take back.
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

#[gpui::test]
fn stepping_back_and_forth_keeps_each_prompt_with_its_own_files(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, idle(), cx);
    let target = view.read_with(cx, |view, _| view.chats.pane(PANE).unwrap().target.clone());
    // A launch ended with two prompts it could not confirm, so no transcript
    // shows either of them.
    install_record(
        draft_store::Record {
            attachments: Vec::new(),
            draft: String::new(),
            epoch: None,
            parked: Vec::new(),
            target,
            unanswered: vec![
                sent("first", &["/work/one.md"], NOW - 2_000),
                sent("second", &["/work/two.png"], NOW - 1_000),
            ],
            updated_ms: NOW,
        },
        cx,
    );
    poll(&view, &program, cx);
    assert_eq!(composer_text(&view, cx), "");
    // The newest prompt comes first, with the files it went out with.
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "second");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "first");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/one.md")]);
    // Stepping back onto the newer prompt pairs it with its own files again,
    // not the ones the prompt before it carried.
    cx.simulate_keystrokes("down");
    assert_eq!(composer_text(&view, cx), "second");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    // Past the newest prompt nothing is recalled, and no files either.
    cx.simulate_keystrokes("down");
    assert_eq!(composer_text(&view, cx), "");
    assert!(composer_files(&view, cx).is_empty());
    // Browsing took nothing: both prompts are still the chat's to give back.
    assert_eq!(
        held(&view, cx),
        [
            ("first".to_owned(), vec![PathBuf::from("/work/one.md")]),
            ("second".to_owned(), vec![PathBuf::from("/work/two.png")]),
        ]
    );
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "second");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
}

#[gpui::test]
fn a_step_shows_only_the_files_the_prompt_it_shows_went_out_with(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(
        &view,
        &program,
        snapshot(
            cursor(1, 0),
            vec![asked(1, "from the session"), agent(2, "Done.")],
        ),
        cx,
    );
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    // The session's own prompt carried no files this window could hold, so
    // stepping onto it brings none: the ones before it do not stay.
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "from the session");
    assert!(composer_files(&view, cx).is_empty());
    // And stepping forward pairs the newer prompt with its files again.
    cx.simulate_keystrokes("down");
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    // The prompt is still the chat's, exactly as it went out.
    assert_eq!(
        held(&view, cx),
        [("mine".to_owned(), vec![PathBuf::from("/work/two.png")])]
    );
}

#[gpui::test]
fn stepping_out_of_a_browse_gives_the_draft_its_own_files_back(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    // A draft of the person's own, holding a file and nothing typed.
    attach(&view, "/work/mine.pdf", cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    // Stepping out of the browse leaves their own attachment attached, in
    // place of the files the prompt that was shown carried.
    cx.simulate_keystrokes("down");
    assert_eq!(composer_text(&view, cx), "");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/mine.pdf")]);
}

#[gpui::test]
fn typing_into_a_recalled_prompt_takes_its_payload_once(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("first", "/work/one.md"), cx);
    refused(
        &view,
        &program,
        &mut stream,
        ("second", "/work/two.png"),
        cx,
    );
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "second");
    // Writing into it makes it the person's own draft: its words and files
    // stay, and the prompt the chat held for them is taken back once.
    cx.simulate_input("x");
    assert_eq!(composer_text(&view, cx), "secondx");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    assert_eq!(
        held(&view, cx),
        [("first".to_owned(), vec![PathBuf::from("/work/one.md")])]
    );
}

#[gpui::test]
fn sending_a_recalled_prompt_spends_the_payload_it_came_from(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    // Enter sends the prompt as it was recalled, files and all, and the
    // payload the box held for it is spent: the send holds it from here.
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(
        command,
        Command::Prompt {
            text: "mine".into(),
            attachments: vec![Attachment {
                path: "/work/two.png".into()
            }],
        }
    );
    assert_eq!(
        held(&view, cx),
        [("mine".to_owned(), vec![PathBuf::from("/work/two.png")])]
    );
    assert_eq!(delivery(&view, "mine", cx), Some(Delivery::Pending));
}

/// The paste key this machine's fields bind, so a paste is a real one.
fn paste_key() -> &'static str {
    if cfg!(target_os = "macos") {
        "cmd-v"
    } else {
        "ctrl-shift-v"
    }
}

/// A connector that answers every attempt with a closed program, so a pane
/// exists for a target with nothing behind it.
fn closed() -> impl FnMut(&Target, Option<Cursor>) -> Result<spaceport_chat_core::link::Link> {
    |_: &Target, _: Option<Cursor>| Err(Error::Attach(spaceport_chat_core::Error::Closed))
}

/// Detaches every chat from the window and returns `target`, as a reconcile
/// does when its pane leaves the daemon's report and comes back.
fn leave_and_return(view: &Entity<SpaceportWindow>, target: &Target, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let mut connect = closed();
        view.update(cx, |view, cx| {
            view.chats
                .reconcile(Vec::new(), Instant::now(), &mut connect);
            assert!(view.chats.pane(PANE).is_none(), "the chat left the window");
            view.chats
                .reconcile(vec![target.clone()], Instant::now(), &mut connect);
            assert!(view.chats.pane(PANE).is_some(), "the chat came back");
            // Nothing polls between the two, so the keyboard goes back by
            // hand, as the pane takes it again.
            view.focus_chat(PANE, window, cx);
        });
    });
}

/// The record this launch saved for the chat, as a restart would read it.
fn saved_record(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
) -> Option<draft_store::Record> {
    let target = view.read_with(cx, |view, _| {
        view.chats.pane(PANE).map(|pane| pane.target.clone())
    })?;
    cx.update(|_, cx| {
        Store::of(cx)
            .and_then(|store| store.record(&target))
            .cloned()
    })
}

#[gpui::test]
fn a_chat_that_leaves_and_returns_in_a_browse_keeps_the_draft_it_parked(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    // A draft of the person's own, holding a file and nothing typed.
    attach(&view, "/work/mine.pdf", cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    let target = view.read_with(cx, |view, _| view.chats.pane(PANE).unwrap().target.clone());
    leave_and_return(&view, &target, cx);
    // Both come back with the chat: the prompt the browse shows, and the
    // draft it parked under it, either of which alone would be a loss.
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    cx.simulate_keystrokes("down");
    assert_eq!(composer_text(&view, cx), "");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/mine.pdf")]);
    // And browsing took nothing: the prompt is still the chat's to give back.
    assert_eq!(
        held(&view, cx),
        [("mine".to_owned(), vec![PathBuf::from("/work/two.png")])]
    );
}

#[gpui::test]
fn a_save_during_a_browse_keeps_the_draft_it_parked_and_not_the_prompt_it_shows(
    cx: &mut TestAppContext,
) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    // A draft of the person's own, holding a file and nothing typed.
    attach(&view, "/work/mine.pdf", cx);
    cx.update(|_, cx| Store::at(None, NOW).install(cx));
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    // The poll saves while the browse is open. What a restart must keep is
    // the draft under the prompt: its file, and the empty field it had, never
    // the prompt the composer only shows.
    poll(&view, &program, cx);
    let record = saved_record(&view, cx).expect("a record for this chat");
    assert_eq!(record.draft, "");
    assert_eq!(record.attachments, [PathBuf::from("/work/mine.pdf")]);
    // The prompt is kept apart, as it went out, and is taken back with it.
    assert_eq!(
        record
            .unanswered
            .iter()
            .map(|recovery| (recovery.text.as_str(), recovery.attachments.clone()))
            .collect::<Vec<_>>(),
        [("mine", vec![PathBuf::from("/work/two.png")])]
    );
}

#[gpui::test]
fn enter_sends_only_the_files_the_prompt_it_shows_carried(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(
        &view,
        &program,
        snapshot(
            cursor(1, 0),
            vec![asked(1, "from the session"), agent(2, "Done.")],
        ),
        cx,
    );
    // A draft of the person's own, holding a file and nothing typed.
    attach(&view, "/work/mine.pdf", cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "from the session");
    assert!(composer_files(&view, cx).is_empty());
    // Enter sends the prompt as it is shown, and only the files it shows: the
    // draft's own never went with it.
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(
        command,
        Command::Prompt {
            text: "from the session".into(),
            attachments: Vec::new(),
        }
    );
    // The send cleared the composer, and the draft's own file is still
    // attached for the next prompt rather than gone with this one.
    assert_eq!(composer_text(&view, cx), "");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/mine.pdf")]);
}

#[gpui::test]
fn pasting_lines_into_a_recalled_prompt_keeps_the_draft_it_parked(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("first", "/work/one.md"), cx);
    refused(
        &view,
        &program,
        &mut stream,
        ("second", "/work/two.png"),
        cx,
    );
    attach(&view, "/work/mine.pdf", cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "second");
    // Pasted lines make the prompt the person's own: the files it showed stay
    // with it and the payload the box held for its words is spent once.
    cx.write_to_clipboard(ClipboardItem::new_string("more\nlines".into()));
    cx.simulate_keystrokes(paste_key());
    assert_eq!(composer_text(&view, cx), "secondmore\nlines");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    assert_eq!(
        held(&view, cx),
        [("first".to_owned(), vec![PathBuf::from("/work/one.md")])]
    );
    // The draft's own file went with neither: it comes back to the composer
    // the send clears.
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(
        command,
        Command::Prompt {
            text: "secondmore\nlines".into(),
            attachments: vec![Attachment {
                path: "/work/two.png".into()
            }],
        }
    );
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/mine.pdf")]);
}

#[gpui::test]
fn attaching_during_a_browse_takes_the_prompt_it_shows(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    // A file attached to the prompt a browse shows makes it the person's own,
    // so its files stay beside the new one and the payload is spent once.
    attach(&view, "/work/mine.pdf", cx);
    assert_eq!(composer_text(&view, cx), "mine");
    assert_eq!(
        composer_files(&view, cx),
        [
            PathBuf::from("/work/two.png"),
            PathBuf::from("/work/mine.pdf")
        ]
    );
    assert!(held(&view, cx).is_empty());
}

#[gpui::test]
fn enter_after_an_edit_no_key_handler_saw_spends_the_recalled_prompt(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    attach(&view, "/work/mine.pdf", cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    // A one-line paste edits the words through the field itself, which the
    // chat's own key handling never sees, so the browse still shows the
    // prompt it was recalled from.
    cx.write_to_clipboard(ClipboardItem::new_string("!".into()));
    cx.simulate_keystrokes(paste_key());
    assert_eq!(composer_text(&view, cx), "mine!");
    // Enter sends the edited words with the files the browse shows, and the
    // payload the box held for the words it came from is spent all the same:
    // it is not left to be recalled again with the same files.
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(
        command,
        Command::Prompt {
            text: "mine!".into(),
            attachments: vec![Attachment {
                path: "/work/two.png".into()
            }],
        }
    );
    assert_eq!(
        held(&view, cx),
        [("mine!".to_owned(), vec![PathBuf::from("/work/two.png")])]
    );
    // And the draft's own file was never sent: it is still attached.
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/mine.pdf")]);
}

#[gpui::test]
fn a_step_after_an_edit_no_key_handler_saw_keeps_the_edit(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("first", "/work/one.md"), cx);
    refused(
        &view,
        &program,
        &mut stream,
        ("second", "/work/two.png"),
        cx,
    );
    attach(&view, "/work/mine.pdf", cx);
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "second");
    cx.write_to_clipboard(ClipboardItem::new_string("!".into()));
    cx.simulate_keystrokes(paste_key());
    assert_eq!(composer_text(&view, cx), "second!");
    // Up would replace the words written in the prompt with the one before
    // it, so the browse ends instead: the edit stays with the files it shows.
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "second!");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    assert_eq!(
        held(&view, cx),
        [("first".to_owned(), vec![PathBuf::from("/work/one.md")])]
    );
    // The draft's parked file is not one of them: the send that clears the
    // composer gives it back.
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(
        command,
        Command::Prompt {
            text: "second!".into(),
            attachments: vec![Attachment {
                path: "/work/two.png".into()
            }],
        }
    );
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/mine.pdf")]);
}

#[gpui::test]
fn a_prompt_sent_just_before_a_quit_is_kept_by_the_send_itself(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    cx.update(|_, cx| Store::at(None, NOW).install(cx));
    attach(&view, "/work/mine.pdf", cx);
    cx.simulate_input("look at this");
    cx.simulate_keystrokes("enter");
    assert!(read(&mut stream).is_some(), "a prompt went out");
    // The launch ends here, before the poll that would have saved anything:
    // the box's copy of the prompt is the only one left, so the send itself
    // must have handed it to the file.
    let record = saved_record(&view, cx).expect("a record for this chat");
    assert_eq!(record.draft, "");
    assert!(record.attachments.is_empty());
    assert_eq!(
        record
            .unanswered
            .iter()
            .map(|recovery| (recovery.text.as_str(), recovery.attachments.clone()))
            .collect::<Vec<_>>(),
        [("look at this", vec![PathBuf::from("/work/mine.pdf")])]
    );
}

#[gpui::test]
fn a_save_after_an_edit_no_key_handler_saw_keeps_what_was_written(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    attach(&view, "/work/mine.pdf", cx);
    cx.update(|_, cx| Store::at(None, NOW).install(cx));
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "mine");
    // A one-line paste writes in the prompt through the field itself.
    cx.write_to_clipboard(ClipboardItem::new_string("!".into()));
    cx.simulate_keystrokes(paste_key());
    assert_eq!(composer_text(&view, cx), "mine!");
    // The poll saves what was written with the file the browse shows, which
    // is the one a send would carry, and leaves the prompt it came from where
    // it is: a save spends nothing and hands nothing to the next send.
    poll(&view, &program, cx);
    let record = saved_record(&view, cx).expect("a record for this chat");
    assert_eq!(record.draft, "mine!");
    assert_eq!(record.attachments, [PathBuf::from("/work/two.png")]);
    // The draft's own file waits apart from it, for the send that clears the
    // composer rather than the one the edit is about to make.
    assert_eq!(record.parked, [PathBuf::from("/work/mine.pdf")]);
    assert_eq!(
        record
            .unanswered
            .iter()
            .map(|recovery| (recovery.text.as_str(), recovery.attachments.clone()))
            .collect::<Vec<_>>(),
        [("mine", vec![PathBuf::from("/work/two.png")])]
    );
}

#[gpui::test]
fn a_save_after_the_browse_ends_keeps_its_two_lists_apart(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    refused(&view, &program, &mut stream, ("mine", "/work/two.png"), cx);
    attach(&view, "/work/mine.pdf", cx);
    cx.update(|_, cx| Store::at(None, NOW).install(cx));
    cx.simulate_keystrokes("up");
    cx.write_to_clipboard(ClipboardItem::new_string("!".into()));
    cx.simulate_keystrokes(paste_key());
    assert_eq!(composer_text(&view, cx), "mine!");
    // Stepping on ends the browse with the edit as the person's own draft, and
    // the save must still keep the two files apart.
    cx.simulate_keystrokes("up");
    poll(&view, &program, cx);
    let record = saved_record(&view, cx).expect("a record for this chat");
    assert_eq!(record.draft, "mine!");
    assert_eq!(record.attachments, [PathBuf::from("/work/two.png")]);
    assert_eq!(record.parked, [PathBuf::from("/work/mine.pdf")]);
}
