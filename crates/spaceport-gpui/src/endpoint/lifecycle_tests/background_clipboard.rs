use super::*;

/// Like bells, OSC 52 copies are applied only from the selected host: a
/// background host's program cannot replace what the user will paste.
#[gpui::test]
fn only_the_selected_hosts_clipboard_writes_reach_the_pasteboard(cx: &mut gpui::TestAppContext) {
    let (local, mut local_server) = connected_endpoint("local-copy");
    let (remote, mut remote_server) = connected_endpoint("ssh:copy");
    let (fixture, cx) = cx.add_window_view(|window, cx| {
        Fixture(cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx)))
    });
    let view = fixture.read_with(cx, |fixture, _| fixture.0.clone());
    view.update(cx, |view, cx| {
        view.endpoints = vec![local, remote];
        view.selected_endpoint = 0;
        view.reset_selected(cx);
    });
    let send = |server: &mut Server, message: ServerMessage| {
        write_message(&mut server.stream, &message, MAX_GRAPHICS_FRAME_SIZE).unwrap();
    };
    // "remote" in base64, then a title that marks the copy as drained: the
    // connection applies its events in order.
    send(
        &mut remote_server,
        ServerMessage::Clipboard {
            data: "cmVtb3Rl".into(),
        },
    );
    send(
        &mut remote_server,
        ServerMessage::WindowTitle {
            title: Some("after the copy".into()),
        },
    );
    view.update(cx, |view, cx| {
        project_until(view, cx, "the background title", |view| {
            view.endpoints[1].live().window_title.is_some()
        });
        assert!(view.endpoints[1].live().clipboard_writes.is_empty());
    });
    assert_eq!(
        cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text())),
        None,
        "a background host's copy never lands"
    );

    // "local" in base64: the selected host's copy still lands.
    send(
        &mut local_server,
        ServerMessage::Clipboard {
            data: "bG9jYWw=".into(),
        },
    );
    view.update(cx, |view, cx| {
        poll_until(view, cx, |view, cx| {
            view.poll_endpoints(cx);
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .is_some()
        });
    });
    assert_eq!(
        cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text())),
        Some("local".into())
    );
}
