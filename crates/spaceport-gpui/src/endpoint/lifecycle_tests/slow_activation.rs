// ABOUTME: Keeps a remote host selected while a slow link finishes loading its terminal.
// ABOUTME: Holds a surface activation past its budget, then completes the load.
use super::*;
use crate::state::activation::Fence;

/// Spends the activation's budget now, as a slow link does while the person
/// waits: the barrier is old enough for a client to give it up.
fn spend_budget(view: &mut SpaceportWindow) {
    let now = Instant::now();
    past_due(&mut view.live.activation, now);
    let inbox = view.endpoints[view.selected_endpoint]
        .connection
        .inbox
        .clone();
    if let Ok(mut state) = inbox.try_lock() {
        past_due(&mut state.activation, now);
    }
}

fn past_due(activation: &mut Fence, now: Instant) {
    match activation {
        Fence::Sent { deadline, .. } | Fence::Acknowledged { deadline, .. } => *deadline = now,
        _ => {}
    }
}

/// The surface activation the host was asked for, as its id.
fn activation_of(server: &mut Server) -> String {
    assert!(matches!(
        server.receive(),
        ClientMessage::ClientShellResize { .. }
    ));
    let ClientMessage::ClientShellEndpointRequest { request, .. } = server.receive() else {
        panic!("missing surface activation");
    };
    let activation: serde_json::Value = serde_json::from_str(&request).unwrap();
    assert_eq!(activation["method"], Method::ClientShellSurfaceSet.as_str());
    activation["id"].as_str().unwrap().to_owned()
}

/// The source the person left releases its surface first; the host's
/// activation is queued behind it.
fn release_source(server: &mut Server) {
    assert!(matches!(
        server.receive(),
        ClientMessage::ClientShellFocus { focused: false }
    ));
    let ClientMessage::ClientShellEndpointRequest { request, .. } = server.receive() else {
        panic!("missing source release");
    };
    let release: serde_json::Value = serde_json::from_str(&request).unwrap();
    let id = release["id"].as_str().unwrap();
    write_message(
        &mut server.stream,
        &ServerMessage::ClientShellEndpointResponseChunk {
            boot_id: snapshot().boot_id,
            request_id: id.into(),
            final_chunk: true,
            data: serde_json::to_vec(&serde_json::json!({"id": id, "result": {
                "type": "client_shell_surface_set", "active": false,
                "projection_revision": snapshot().revision
            }}))
            .unwrap(),
        },
        MAX_GRAPHICS_FRAME_SIZE,
    )
    .unwrap();
}

/// Answers the host's activation, so the load waits only on its first frame.
fn answer_activation(server: &mut Server, activation: &str) {
    let response = serde_json::json!({"id": activation, "result": {
        "type": "client_shell_surface_set", "active": true,
        "projection_revision": snapshot().revision
    }});
    write_message(
        &mut server.stream,
        &ServerMessage::ClientShellEndpointResponseChunk {
            boot_id: snapshot().boot_id,
            request_id: activation.into(),
            final_chunk: true,
            data: serde_json::to_vec(&response).unwrap(),
        },
        MAX_GRAPHICS_FRAME_SIZE,
    )
    .unwrap();
}

/// Selecting a host over a slow link shows a blank terminal while the resize,
/// its answer, and the first full frame arrive. One barrier's budget can run
/// out before any of them lands; the host must stay selected through the load
/// (#525) rather than be given up for Local under the person's click, and
/// changing the selection must still work once it has loaded.
#[gpui::test]
fn a_slow_remote_activation_keeps_the_host_selected(cx: &mut gpui::TestAppContext) {
    let (fixture, cx) = cx.add_window_view(|window, cx| {
        Fixture(cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx)))
    });
    let view = fixture.update(cx, |fixture, _| fixture.0.clone());
    let (source, mut source_server) = connected_endpoint("ssh:source");
    let (mut target, mut target_server) = connected_endpoint("ssh:slow");
    // Online in the background with nothing asked of its surface yet: the
    // host is still loading its terminal.
    target.initial_surface = false;
    view.update(cx, |view, cx| {
        prepare_mouse(view, source, cx);
        view.endpoints.push(target);
        view.select_endpoint("ssh:slow", cx).unwrap();
    });

    release_source(&mut source_server);
    view.update(cx, |view, cx| {
        poll_until(view, cx, |view, cx| {
            view.poll_endpoints(cx);
            view.endpoints[view.selected_endpoint].id == "ssh:slow"
                && view.endpoints[2].surface_requested()
        });
        assert!(!view.navigation_ready(), "the terminal is still loading");
    });
    let activation = activation_of(&mut target_server);

    // The barrier goes unanswered past the budget: a slow link, not a lost
    // selection. Nobody has taken the host away.
    view.update(cx, |view, cx| {
        spend_budget(view);
        view.poll_endpoints(cx);
        assert_eq!(view.selected_endpoint, 2, "gave the host up while loading");
        assert!(!view.live.activation.failed());
        assert!(!view.navigation_ready());
        assert!(
            view.live
                .activation
                .deadline()
                .is_some_and(|deadline| deadline > Instant::now()),
            "the loading activation keeps a budget to spend"
        );
    });

    // Answered, but the first frame has not arrived yet: still loading.
    answer_activation(&mut target_server, &activation);
    view.update(cx, |view, cx| {
        project_until(view, cx, "answered activation", |view| {
            view.live.activation.revision().is_some()
        });
        assert_eq!(view.selected_endpoint, 2);
        assert!(!view.navigation_ready(), "the frame under test is missing");
        spend_budget(view);
        view.poll_endpoints(cx);
        assert_eq!(
            view.selected_endpoint, 2,
            "gave the host up awaiting the frame"
        );
        assert!(!view.live.activation.failed());
    });

    // The frame lands: the load completes on the host the person chose, and
    // the terminal takes input again.
    view.update(cx, |view, cx| {
        view.endpoints[2].connection.inbox.lock().unwrap().apply(
            ClientEvent::Surface(surface(&snapshot())),
            crate::state::describe,
            crate::state::localize,
        );
        poll_until(view, cx, |view, cx| {
            view.poll_endpoints(cx);
            view.input_ready()
        });
        assert_eq!(view.selected_endpoint, 2);
        assert!(view.live.activation.revision().is_some());
    });

    // Changing the selection still works.
    view.update(cx, |view, cx| {
        view.select_endpoint(LOCAL, cx).unwrap();
        assert_eq!(view.selected_endpoint, 0);
    });
}
