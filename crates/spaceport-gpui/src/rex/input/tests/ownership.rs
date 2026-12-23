// ABOUTME: Keep one window's keys, IME and paste in one pane that two windows draw.
// ABOUTME: Let the other window paint that stream, say where the keys are and take them.
use super::*;
use crate::rex::tests::spaces::workspace_sample;
use spaceport_backend::{FrameData, SurfaceUpdate};

fn frame() -> FrameData {
    FrameData {
        cells: Vec::new(),
        width: 80,
        height: 24,
        cursor: None,
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    }
}

fn generation() -> spaceport_rex_runtime::epoch::Epoch {
    spaceport_rex_runtime::subscription::open::<(), ()>(
        spaceport_rex_runtime::device::DeviceKey::new("-fixture"),
    )
    .0
}

/// Registers one live, pinned device whose split holds pane `b`, so a pick
/// reaches the attachment request and the status names its keys.
fn device(cx: &mut App) -> Key {
    cx.set_global(crate::menu::devices::RexDevices::default());
    let key: Key = ("s".into(), "b".into());
    let mut sample = workspace_sample();
    for pane in &mut sample.spaces[0].tabs[1].panes {
        pane.supported = true;
    }
    let Ok(pin) = spaceport_rex_client::control::Pin::decode(sample.roster.to_string().as_bytes())
    else {
        panic!("invalid fixture")
    };
    let mut monitor = Monitor {
        device: Some("-fixture".into()),
        ..Monitor::default()
    };
    monitor.accept_input(pin);
    monitor.session.connect(generation());
    monitor.publish(sample);
    monitor.register(cx);
    key
}

/// The live attachment `host`'s window holds on `key`, over a link with no
/// worker, as picking the pane opens one.
fn attached(
    host: &SpaceportWindow,
    key: &Key,
    cx: &mut Context<SpaceportWindow>,
) -> (Entity<CoreTerminalView>, Arc<worker::Mailbox>) {
    let link = worker::Link::for_test();
    let mailbox = link.mailbox.clone();
    let Ok(id) = TerminalId::new(key.1.as_ref()) else {
        panic!("invalid terminal ID")
    };
    let view = terminal_view(host, id, link, cx);
    view.update(cx, |view, _| {
        view.shared_grid = Some((host.config.terminal.size, host.terminal_theme().clone()));
    });
    Monitor::current_mut(cx).activate(Active {
        #[cfg(all(target_os = "macos", feature = "integration-test"))]
        socket: Arc::default(),
        key: key.clone(),
        mailbox: mailbox.clone(),
        surface: host.window_id,
        view: view.clone(),
        window: "w1".into(),
        ended: false,
        _pending: Arc::new(()),
    });
    (view, mailbox)
}

#[gpui::test]
fn the_window_beside_the_owner_paints_the_pane_and_takes_no_keys(cx: &mut gpui::TestAppContext) {
    let key = cx.update(device);
    let first = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let second = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_window_resize(first.into(), gpui::size(gpui::px(1280.), gpui::px(780.)));
    cx.simulate_window_resize(second.into(), gpui::size(gpui::px(720.), gpui::px(520.)));
    // The second window picked the pane and draws it without a stream of its
    // own, which is where a second view of one pane starts.
    assert!(
        second
            .update(cx, |host, window, cx| host
                .preview_rex_pane(&key, window, cx))
            .is_ok_and(|shown| shown),
        "the second window could not show the pane"
    );
    let Ok((view, mailbox)) = first.update(cx, |host, window, cx| {
        assert!(host.preview_rex_pane(&key, window, cx));
        attached(host, &key, cx)
    }) else {
        panic!("the first window could not show the pane");
    };
    let (first_id, second_id) = (first.window_id(), second.window_id());
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(monitor.input.owner(&key), Some(first_id));
        assert!(monitor.input.view(&key, first_id).is_some());
        assert!(monitor.input.view(&key, second_id).is_none());
        assert!(monitor.input.watched(&key, second_id).is_some());
        assert!(monitor.input.watched(&key, first_id).is_none());
        assert_eq!(
            monitor.input_status(second_id, cx),
            Some(fl!("sidebar-rex-input-elsewhere"))
        );
        assert_eq!(
            monitor.input_status(first_id, cx),
            Some(fl!("sidebar-rex-input-start"))
        );
    });
    mailbox.publish_for_test(SurfaceUpdate::Frame(frame()));
    assert!(
        first
            .update(cx, |_, _, cx| {
                view.update(cx, |view, cx| {
                    view.poll(cx);
                });
            })
            .is_ok(),
        "the owner's view did not take its frame"
    );
    cx.update(|cx| {
        assert_eq!(
            Monitor::current(cx).input_status(first_id, cx),
            Some(fl!("sidebar-rex-input-live"))
        );
    });
    // Only the owner lays its stream out. The window beside it paints the same
    // cells, so its own size never rewrites the grid the keys go to.
    let drawn = |handle: gpui::WindowHandle<SpaceportWindow>, cx: &mut gpui::TestAppContext| {
        gpui::VisualTestContext::from_window(handle.into(), cx).update(|window, cx| {
            crate::sidebar::layout_tests::full_draw(window, cx).clear(cx);
        });
    };
    drawn(first, cx);
    let owned = cx.update(|cx| (view.read(cx).bounds(), view.read(cx).size()));
    assert!(owned.0.is_some(), "the owner never laid its pane out");
    drawn(second, cx);
    cx.update(|cx| {
        assert_eq!(
            (view.read(cx).bounds(), view.read(cx).size()),
            owned,
            "a window beside the owner resized the stream it does not type into"
        );
    });
}

#[gpui::test]
fn picking_the_pane_in_the_second_window_moves_the_one_stream(cx: &mut gpui::TestAppContext) {
    let key = cx.update(device);
    let first = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let second = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let Ok((view, mailbox)) = first.update(cx, |host, window, cx| {
        assert!(host.preview_rex_pane(&key, window, cx));
        attached(host, &key, cx)
    }) else {
        panic!("the first window could not show the pane");
    };
    // A second attachment could not open here: every input worker is taken, so
    // only moving the stream this window already holds can succeed.
    let pool: Vec<_> = cx.update(|cx| {
        std::iter::from_fn(|| {
            cx.global_mut::<crate::menu::devices::RexDevices>()
                .track_input()
        })
        .collect()
    });
    assert_eq!(pool.len(), budget::INPUT_WORKERS);
    assert!(
        second
            .update(cx, |host, window, cx| host
                .select_rex_pane(&key, window, cx))
            .is_ok_and(|taken| taken),
        "the second window refused the pane"
    );
    let (first_id, second_id) = (first.window_id(), second.window_id());
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(monitor.input.owner(&key), Some(second_id));
        assert_eq!(monitor.surface_holder(), Some(second_id));
        assert!(
            monitor.input.view(&key, second_id).is_some(),
            "the window that took the pane types nowhere"
        );
        assert!(monitor.input.view(&key, first_id).is_none());
        assert_eq!(
            monitor.input_status(first_id, cx),
            Some(fl!("sidebar-rex-input-elsewhere"))
        );
        assert!(monitor.parked.is_empty(), "the pane was left parked");
        assert!(!mailbox.stopped(), "taking the pane cut the stream");
        assert!(Arc::ptr_eq(
            &Monitor::current(cx)
                .input
                .stream(&key)
                .map(|active| active.mailbox.clone())
                .unwrap_or_else(|| panic!("the pane lost its stream")),
            &mailbox
        ));
    });
    // The keys are in the window that took the pane, not beside it.
    assert!(
        second
            .update(cx, |_, window, cx| {
                assert_eq!(
                    window.focused(cx),
                    Some(view.read(cx).focus_handle().clone())
                );
            })
            .is_ok(),
        "the taking window did not focus the pane"
    );
    drop(pool);
}

#[gpui::test]
fn a_refused_shared_resize_keeps_the_pane_typing(cx: &mut gpui::TestAppContext) {
    let key = cx.update(device);
    let first = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let Ok((view, mailbox)) = first.update(cx, |host, window, cx| {
        assert!(host.preview_rex_pane(&key, window, cx));
        attached(host, &key, cx)
    }) else {
        panic!("the window could not show the pane");
    };
    mailbox.publish_for_test(SurfaceUpdate::Frame(frame()));
    assert!(
        first
            .update(cx, |_, _, cx| {
                view.update(cx, |view, cx| {
                    view.poll(cx);
                });
            })
            .is_ok(),
        "the view did not take its frame"
    );
    // Rex owns the pane's grid elsewhere, so the size never applies. The keys
    // still do, so the line the user types must stay theirs.
    mailbox.resize_refused(Some(Refusal::Denied));
    assert!(
        first
            .update(cx, |_, _, cx| {
                view.update(cx, |view, cx| {
                    view.poll(cx);
                    assert!(!view.holds_input(), "a refused resize shut the line");
                });
            })
            .is_ok(),
        "the view did not take its refusal"
    );
    cx.update(|cx| {
        assert_eq!(
            Monitor::current(cx).input_status(first.window_id(), cx),
            Some(fl!("sidebar-rex-input-live"))
        );
    });
}
