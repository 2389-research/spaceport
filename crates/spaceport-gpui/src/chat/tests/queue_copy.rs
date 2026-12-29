//! A queued prompt opens in place to its whole text, copies it complete, and
//! keeps its own state and place in the queue.

use super::overlay::{attach_with, open, poll};
use super::*;
use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};
use spaceport_chat_protocol::{Command, CommandId, Queued};
use spaceport_client::ConnectTarget;

/// A queued prompt with a stable id, so a test can name the one it removes.
fn queued(id: u128, text: &str) -> Queued {
    Queued {
        attachments: Vec::new(),
        id: CommandId(uuid::Uuid::from_u128(id)),
        text: text.to_owned(),
    }
}

/// A chat whose turn runs with `queued` prompts behind it.
fn running(queued: Vec<Queued>) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Working;
    transcript.entries = vec![agent(1, "Thinking.")];
    transcript.queued = queued;
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

/// What the program reads next: a command that reached it at all is the one
/// a test asked for, since nothing else in these tests sends.
fn next_command(stream: &mut Peer) -> Command {
    match read(stream) {
        Some(ClientMessage::Command { command, .. }) => command,
        other => panic!("a command, got {other:?}"),
    }
}

/// The clipboard's text as the person would paste it.
fn clipboard(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
}

/// A click at the centre of the control with `selector`.
fn click(selector: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(bounds.center(), Modifiers::default());
}

/// Two prompts whose first 160 characters match open to their own endings,
/// copy each whole including its line breaks, and keep the queue's order.
#[gpui::test]
fn two_prompts_with_the_same_preview_copy_their_own_full_text(cx: &mut TestAppContext) {
    let shared = "the same long opening that runs past the preview limit; ".repeat(4);
    assert!(shared.chars().count() > 160);
    let first = format!("{shared}\nend of the first\nsecond line of the first");
    let second = format!("{shared}\nend of the second\nsecond line of the second");
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(
        &view,
        &program,
        running(vec![queued(1, &first), queued(2, &second)]),
        cx,
    );
    poll(&view, &program, cx);

    // Folded, both rows show the same start and neither offers Copy.
    assert!(cx.debug_bounds("chat-queued-0").is_some());
    assert!(cx.debug_bounds("chat-queued-1").is_some());
    assert!(cx.debug_bounds("chat-queue-copy-0").is_none());
    assert!(cx.debug_bounds("chat-queue-copy-1").is_none());

    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_some());
    assert!(cx.debug_bounds("chat-queue-open-1").is_none());
    click("chat-queue-copy-0", cx);
    assert_eq!(clipboard(cx).as_deref(), Some(first.as_str()));

    // Folding the first and opening the second copies the second's ending.
    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_none());
    click("chat-queued-1", cx);
    poll(&view, &program, cx);
    let first_row = cx.debug_bounds("chat-queued-0").unwrap();
    let second_row = cx.debug_bounds("chat-queued-1").unwrap();
    assert!(
        first_row.center().y < second_row.center().y,
        "the queue keeps its order: {first_row:?} vs {second_row:?}"
    );
    click("chat-queue-copy-1", cx);
    assert_eq!(clipboard(cx).as_deref(), Some(second.as_str()));

    // Opening, folding and copying sent nothing: the removal asked for now is
    // the first command the program reads.
    click("chat-unqueue-1", cx);
    assert_eq!(
        next_command(&mut stream),
        Command::Unqueue {
            id: CommandId(uuid::Uuid::from_u128(2)),
        }
    );
}

/// The row is a button a screen reader names, and Enter and Space on it fold
/// and open the prompt as a click does. Tab reaches removal and Copy, and
/// Enter on Copy puts the whole prompt on the clipboard.
#[gpui::test]
fn the_keyboard_opens_folds_and_copies_a_queued_prompt(cx: &mut TestAppContext) {
    let text = "first line\nsecond line of the queued prompt";
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, running(vec![queued(1, text)]), cx);
    poll(&view, &program, cx);

    // A click gives the row the keyboard and opens it.
    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_some());
    // Enter folds it and Space opens it again, on the row itself.
    cx.simulate_keystrokes("enter");
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_none());
    cx.simulate_keystrokes("space");
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_some());

    // What a screen reader reads: the row and its state, removal, and Copy.
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a screen reader asked for the window and a tree was built");
    let plain = tree.replace(['\u{2068}', '\u{2069}'], "");
    for label in [
        format!(
            "Queued prompt: {}",
            crate::notifications::safe_text(text, 160)
        ),
        "Remove queued prompt".to_owned(),
        "Copy prompt".to_owned(),
    ] {
        assert!(
            plain.contains(&format!("\"label\": \"{label}\"")),
            "{label:?} is named in the tree: {plain}"
        );
    }

    // Tab reaches Copy, which Enter activates, and the copy made no command.
    cx.simulate_keystrokes("tab");
    poll(&view, &program, cx);
    cx.simulate_keystrokes("enter");
    poll(&view, &program, cx);
    assert_eq!(clipboard(cx).as_deref(), Some(text));
    // Shift-Tab returns to the row, which Space folds again.
    cx.simulate_keystrokes("shift-tab");
    poll(&view, &program, cx);
    cx.simulate_keystrokes("space");
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_none());
    assert_eq!(clipboard(cx).as_deref(), Some(text));

    // Removal stays its own control beside the opened row, and asking for it
    // now is the first command the program reads.
    assert!(cx.debug_bounds("chat-unqueue-0").is_some());
    click("chat-unqueue-0", cx);
    assert_eq!(
        next_command(&mut stream),
        Command::Unqueue {
            id: CommandId(uuid::Uuid::from_u128(1)),
        }
    );
}

/// Tab walks past the queue's last control into the chat's input, and
/// Shift-Tab before the first row goes back the same way.
#[gpui::test]
fn the_queue_keyboard_ends_at_the_chat_input(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, running(vec![queued(1, "waiting")]), cx);
    poll(&view, &program, cx);
    let composer = view.read_with(cx, |view, _| {
        view.chats.pane("w1:p1").unwrap().composer.clone().unwrap()
    });
    // Click opens the row and gives it the keyboard: its stops are the row
    // and the Copy under it.
    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_some());
    // Tab reaches Copy, and one more Tab past the last control returns the
    // keyboard to the chat's input.
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("tab");
    poll(&view, &program, cx);
    cx.update(|window, cx| {
        assert!(
            composer.read(cx).focus.is_focused(window),
            "Tab past the last queued control returns to the chat's input"
        );
    });
    // Clicking the open row folds it and focuses it: Shift-Tab before the
    // first row returns the keyboard to the chat's input as well, instead of
    // wrapping to a control further down.
    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_none());
    cx.simulate_keystrokes("shift-tab");
    poll(&view, &program, cx);
    cx.update(|window, cx| {
        assert!(
            composer.read(cx).focus.is_focused(window),
            "Shift-Tab before the first queued control returns to the chat's input"
        );
    });
}

/// A prompt past the client's copy bound is refused with a warning rather
/// than copied, and the clipboard keeps what it held.
#[gpui::test]
fn a_prompt_past_the_copy_bound_is_not_copied(cx: &mut TestAppContext) {
    let too_big = "a".repeat(spaceport_client::text::MAX_COPY_BYTES + 1);
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, running(vec![queued(1, &too_big)]), cx);
    poll(&view, &program, cx);
    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_some());
    click("chat-queue-copy-0", cx);
    assert_eq!(clipboard(cx), None, "nothing was copied");
    view.read_with(cx, |view, _| {
        let (flash, _) = view.flash.as_ref().expect("the person is told why");
        assert!(flash.text.contains("not copied"), "{}", flash.text);
    });
}

/// A prompt longer than the opened text draws offers the cut note and copies
/// every character; a prompt of wide, combining and non-Latin characters
/// copies whole as well.
#[gpui::test]
fn a_cut_prompt_and_a_unicode_prompt_copy_whole(cx: &mut TestAppContext) {
    let long = format!("{}\nlast line before the end", "a".repeat(5_000));
    let unicode = format!("{}tail 中文\nsecond line", "cafe\u{301} 中文 ".repeat(40));
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(
        &view,
        &program,
        running(vec![queued(1, &long), queued(2, &unicode)]),
        cx,
    );
    poll(&view, &program, cx);

    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    assert!(
        cx.debug_bounds("chat-queue-cut-0").is_some(),
        "the drawn text stops before the prompt's end"
    );
    click("chat-queue-copy-0", cx);
    assert_eq!(clipboard(cx).as_deref(), Some(long.as_str()));

    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_none());
    click("chat-queued-1", cx);
    poll(&view, &program, cx);
    assert!(
        cx.debug_bounds("chat-queue-cut-1").is_none(),
        "the unicode prompt fits the opened text"
    );
    click("chat-queue-copy-1", cx);
    assert_eq!(clipboard(cx).as_deref(), Some(unicode.as_str()));
}

/// The first prompt leaving while it is open takes its open state with it:
/// the next prompt is folded in row 0, not shown as if it had been opened.
#[gpui::test]
fn a_departed_prompts_open_state_does_not_move_to_the_next(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(
        &view,
        &program,
        running(vec![
            queued(1, "first waiting"),
            queued(2, "second waiting"),
        ]),
        cx,
    );
    poll(&view, &program, cx);
    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-open-0").is_some());

    send(
        &mut stream,
        &change(
            Change::Queue {
                queued: vec![queued(2, "second waiting")],
                hold: None,
            },
            cursor(1, 1),
        ),
    );
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p1")
                .is_some_and(|pane| pane.session.transcript().queued.len() == 1)
        })
    });
    assert!(cx.debug_bounds("chat-queued-0").is_some());
    assert!(
        cx.debug_bounds("chat-queue-open-0").is_none(),
        "the open state left with the prompt that went"
    );
    assert!(cx.debug_bounds("chat-queue-copy-0").is_none());
    assert!(
        view.read_with(cx, |view, _| view.chats.pane("w1:p1").is_some_and(|pane| {
            !pane.queue.is_open(CommandId(uuid::Uuid::from_u128(1)))
        })),
        "the open state forgets prompts that no longer wait"
    );
}

/// In a narrow pane the opened text wraps inside the pane, the list keeps its
/// bounded height and the composer stays in the pane, with removal in reach.
#[gpui::test]
fn an_opened_prompt_wraps_in_a_narrow_pane(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    view.update(cx, |view, cx| {
        view.sidebar_width = Some(150.);
        view.config.sidebar_style.activity_bar = false;
        cx.notify();
    });
    cx.simulate_resize(size(px(650.), px(860.)));
    cx.run_until_parked();
    let text = "a narrow pane needs a prompt long enough that its words wrap onto \
        several lines instead of running past the chat column, and the opened \
        text stays inside the pane";
    let program = Program::new();
    let _stream = attach_with(&view, &program, running(vec![queued(1, text)]), cx);
    poll(&view, &program, cx);
    let chat = cx.debug_bounds("chat-view").unwrap();

    click("chat-queued-0", cx);
    poll(&view, &program, cx);
    let opened = cx.debug_bounds("chat-queue-open-0").unwrap();
    assert!(
        opened.left() >= chat.left() && opened.right() <= chat.right(),
        "{opened:?} in {chat:?}"
    );
    assert!(
        opened.size.height > px(30.),
        "the opened text wraps: {opened:?}"
    );
    assert!(
        cx.debug_bounds("chat-unqueue-0").is_some(),
        "removal stays beside the opened row"
    );
    let queue = cx.debug_bounds("chat-queue").unwrap();
    assert!(
        queue.size.height <= chat.size.height / 2.0,
        "the queue keeps its bounded height: {queue:?} in {chat:?}"
    );
    let composer = cx.debug_bounds("chat-composer").unwrap();
    assert!(
        composer.bottom() <= chat.bottom(),
        "{composer:?} in {chat:?}"
    );
}
