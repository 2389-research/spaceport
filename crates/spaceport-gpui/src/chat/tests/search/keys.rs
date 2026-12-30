//! The keys the bar takes: printable keys stay with the field, and the Find
//! commands open and step the chat search before they fall back to the terminal.

use super::*;

#[gpui::test]
fn the_field_takes_printable_keys_and_no_command_reaches_the_composer_or_terminal(
    cx: &mut TestAppContext,
) {
    let (view, mut peer, program, _stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    assert!(cx.update(|window, cx| view.read(cx).chat_focused(window, cx)));
    cx.simulate_input("needle");
    wait_for_answer(&view, &program, cx);
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("shift-enter");
    redraw(&view, cx);

    let (field, draft, outbox, stopping) = view.read_with(cx, |view, cx| {
        let pane = view.chats.pane(PANE).unwrap();
        let field = pane
            .search
            .input()
            .map(|input| input.read(cx).text().to_owned());
        let draft = pane
            .composer
            .as_ref()
            .map(|input| input.read(cx).text().to_owned());
        (
            field,
            draft,
            pane.outbox.submissions.is_empty(),
            pane.session.stopping(),
        )
    });
    assert_eq!(
        field.as_deref(),
        Some("needle"),
        "the field kept the typing"
    );
    assert_eq!(draft.as_deref(), Some(""), "the composer kept its draft");
    assert!(outbox, "no prompt or command was submitted");
    assert!(!stopping, "no stop was sent");
    assert!(
        cx.update(|window, cx| !view.read(cx).focus.is_focused(window)),
        "the hidden terminal does not hold the keyboard"
    );

    // A real daemon peer proves no typed key preceded this sentinel.
    view.read_with(cx, |view, _| {
        crate::connection::ConnectionBridge::send_input(
            view.endpoints[0].connection.handle.as_ref().unwrap(),
            &view.live.snapshot.as_ref().unwrap().boot_id,
            &crate::terminal::InputTarget::Pane(PANE.into()),
            ClientPaneInputEvent::TextCommit("sentinel".into()),
        )
        .unwrap();
    });
    loop {
        if let HerdrMessage::ClientShellPaneInput { events, .. } = peer.receive() {
            assert_eq!(
                events,
                [ClientPaneInputEvent::TextCommit("sentinel".into())]
            );
            break;
        }
    }
}

#[gpui::test]
fn the_find_commands_open_and_step_the_chat_search_then_fall_back_to_the_terminal(
    cx: &mut TestAppContext,
) {
    let (view, _peer, program, _stream, cx) = opened(cx, tall(20, &[(4, "needle"), (9, "needle")]));
    scroll_to(&view, 5, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-search").is_some());
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);

    // The find shortcuts step the chat search while it is open.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.command(Command::FindNext, window, cx));
    });
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(9)));
    assert_eq!(place(&view, cx).item_ix, 8);

    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::FindPrevious, window, cx)
        });
    });
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(4)));
    assert_eq!(place(&view, cx).item_ix, 3);

    // With the chat turned back to its terminal, Find is the terminal bar
    // again rather than a second chat search.
    cx.simulate_keystrokes("escape");
    redraw(&view, cx);
    view.update(cx, |view, _| view.live.supports_copy_search = true);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.set_chat_raw(PANE, true, window, cx);
        });
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.command(Command::Find, window, cx));
    });
    assert!(
        view.read_with(cx, |view, _| view.find.is_some()),
        "the terminal find bar opened instead"
    );
    assert!(!view.read_with(cx, |view, _| {
        view.chats.pane(PANE).unwrap().search.is_open()
    }));
}

#[gpui::test]
fn find_keeps_the_terminal_bar_while_its_field_holds_the_keyboard(cx: &mut TestAppContext) {
    let (view, _peer, _program, _stream, cx) = opened(cx, tall(20, &[(4, "needle")]));
    view.update(cx, |view, _| view.live.supports_copy_search = true);
    cx.update(|window, cx| view.update(cx, |view, cx| view.open_find(window, cx)));
    redraw(&view, cx);
    assert!(
        view.read_with(cx, |view, _| view.find.is_some()),
        "the terminal find bar is open"
    );

    // Find pressed again while the terminal bar's field holds the keyboard
    // returns to that field, even though a chat is drawn over the pane.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.command(Command::Find, window, cx));
    });
    redraw(&view, cx);
    assert!(
        !view.read_with(cx, |view, _| {
            view.chats.pane(PANE).unwrap().search.is_open()
        }),
        "Find did not open the chat search over the bar that had the keyboard"
    );
}
