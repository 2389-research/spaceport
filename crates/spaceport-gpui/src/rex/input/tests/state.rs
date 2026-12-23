// ABOUTME: Report a Rex pane as taking keys only while they reach its shell.
// ABOUTME: Keep the last screen when a stream's program ended, and drop a stream that failed.
use super::*;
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

fn reborn_sample() -> crate::rex::Observation {
    let mut sample = crate::rex::tests::spaces::workspace_sample();
    for pane in &mut sample.spaces[0].tabs[1].panes {
        pane.supported = true;
    }
    sample
}

fn active_for(
    host: &SpaceportWindow,
    key: &Key,
    window: &str,
    cx: &mut Context<SpaceportWindow>,
) -> (Active, Entity<CoreTerminalView>, Arc<worker::Mailbox>) {
    let link = worker::Link::for_test();
    let mailbox = link.mailbox.clone();
    let Ok(id) = TerminalId::new(key.1.as_ref()) else {
        panic!("invalid terminal ID");
    };
    let view = terminal_view(host, id, link, cx);
    (
        Active {
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            socket: Arc::default(),
            key: key.clone(),
            mailbox: mailbox.clone(),
            surface: host.window_id,
            view: view.clone(),
            window: window.into(),
            ended: false,
            _pending: Arc::new(()),
        },
        view,
        mailbox,
    )
}

#[::std::prelude::v1::test]
fn a_pane_takes_keys_only_after_its_stream_paints() {
    // Nothing typed before the first frame reaches the shell, so it is read only.
    assert_eq!(attached_state(false, false), (Health::Connecting, true));
    assert_eq!(attached_state(true, false), (Health::Live, false));
    // A held line drops typing until Ctrl-C abandons it.
    assert_eq!(attached_state(true, true), (Health::Live, true));
}

/// One split of the shared sample, attached as the picking flow attaches it.
fn attached_split(
    host: &SpaceportWindow,
    cx: &mut Context<SpaceportWindow>,
) -> (Key, Arc<worker::Mailbox>) {
    let picked: Key = ("s".into(), "c".into());
    let mut monitor = Monitor::default();
    let mut sample = crate::rex::tests::spaces::workspace_sample();
    for pane in &mut sample.spaces[0].tabs[1].panes {
        pane.supported = true;
    }
    monitor.publish(sample);
    assert!(monitor.select(&picked, host.window_id));
    let link = worker::Link::for_test();
    let mailbox = link.mailbox.clone();
    let Ok(id) = TerminalId::new(picked.1.as_ref()) else {
        panic!("invalid terminal ID")
    };
    monitor.activate(Active {
        #[cfg(all(target_os = "macos", feature = "integration-test"))]
        socket: Arc::default(),
        key: picked.clone(),
        mailbox: mailbox.clone(),
        surface: host.window_id,
        view: terminal_view(host, id, link, cx),
        window: "w1".into(),
        ended: false,
        _pending: Arc::new(()),
    });
    monitor.register(cx);
    (picked, mailbox)
}

#[gpui::test]
fn a_failed_replacement_preserves_only_its_own_pending_scroll(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let (picked, mailbox) = attached_split(&host, cx);
        mailbox.stop();
        let other = ("s".into(), "different".into());
        Monitor::current_mut(cx).hold_restore_scroll(&other, 12);
        assert_eq!(Monitor::current(cx).recovery_scroll(cx), None);
        Monitor::current_mut(cx).hold_restore_scroll(&picked, 40);
        assert_eq!(Monitor::current(cx).recovery_scroll(cx), Some((picked, 40)));
        host
    });
}

#[gpui::test]
fn a_program_that_ended_keeps_its_last_screen_on_view(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let (picked, mailbox) = attached_split(&host, cx);
        let Some(view) = Monitor::current(cx).input_view().cloned() else {
            panic!("missing input view")
        };
        view.update(cx, |view, cx| view.end_for_test(cx));
        // Its worker stops as it reports that exit.
        mailbox.stop();
        poll(&host, window, cx);
        let monitor = Monitor::current(cx);
        assert!(monitor.input.view(&picked, host.window_id).is_some());
        assert!(monitor.input_view().is_some());
        assert_eq!(monitor.input_health(cx), Some(Health::Stale));
        let mut report = serde_json::json!({"selected": {}});
        monitor.input.describe(&mut report, cx);
        assert_eq!(
            report["selected"]["state"],
            serde_json::json!(Health::Stale)
        );
        assert_eq!(report["selected"]["read_only"], serde_json::json!(true));
        // An attempted key during a gap cannot discard a program's final screen.
        Monitor::current_mut(cx).interrupt_resume();
        poll(&host, window, cx);
        assert!(Monitor::current(cx).input_view().is_some());
        host
    });
}

#[gpui::test]
fn a_clean_read_loss_waits_for_the_menu_without_giving_it_the_terminal(
    cx: &mut gpui::TestAppContext,
) {
    cx.add_window_view(|window, cx| {
        let mut host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let (key, mailbox) = attached_split(&host, cx);
        mailbox.expired_read_for_test();
        assert!(!Monitor::current(cx).can_resume_input(cx));
        Monitor::current_mut(cx).mark_replacement(Some(&key));
        host.menu.page = Some(crate::menu::Page::Devices);
        assert!(Monitor::current(cx).can_resume_input(cx));
        poll(&host, window, cx);
        assert!(Monitor::current(cx).can_resume_input(cx));
        Monitor::current_mut(cx).interrupt_resume();
        assert!(!Monitor::current(cx).can_resume_input(cx));
        host
    });
}

#[gpui::test]
fn another_window_cannot_consume_the_owners_stream_loss(cx: &mut gpui::TestAppContext) {
    let owner = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let other = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    assert!(
        owner
            .update(cx, |host, _, cx| {
                let (_, mailbox) = attached_split(host, cx);
                mailbox.stop();
            })
            .is_ok()
    );
    for (handle, attached) in [(other, true), (owner, false)] {
        assert!(
            handle
                .update(cx, |host, window, cx| {
                    poll(host, window, cx);
                    // A stopped stream is hidden immediately. Only the owner
                    // may consume its failure and retire the attachment.
                    assert_eq!(
                        matches!(Monitor::current(cx).input, Input::Attached(_)),
                        attached
                    );
                })
                .is_ok()
        );
    }
}

#[gpui::test]
fn a_stream_that_stopped_without_ending_hands_the_pane_back(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let (picked, mailbox) = attached_split(&host, cx);
        mailbox.stop();
        poll(&host, window, cx);
        let monitor = Monitor::current(cx);
        assert!(monitor.input.view(&picked, host.window_id).is_none());
        assert!(monitor.input_view().is_none());
        assert_eq!(monitor.input_health(cx), Some(Health::Error));
        let mut report = serde_json::json!({"selected": {}});
        monitor.input.describe(&mut report, cx);
        assert_eq!(
            report["selected"]["state"],
            serde_json::json!(Health::Error)
        );
        assert_eq!(report["selected"]["read_only"], serde_json::json!(true));
        host
    });
}

#[gpui::test]
fn interactive_read_only_reconnecting_and_stale_labels_cover_a_recovery_cycle(
    cx: &mut gpui::TestAppContext,
) {
    cx.add_window_view(|window, cx| {
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let picked: Key = ("s".into(), "b".into());
        let mut monitor = Monitor {
            device: Some("lab".into()),
            ..Monitor::default()
        };
        assert_eq!(monitor.status(), fl!("sidebar-rex-connecting"));
        monitor
            .session
            .hold_pin(crate::rex::tests::spaces::workspace_pin());
        monitor.publish(reborn_sample());
        assert_eq!(monitor.status(), fl!("sidebar-rex-live"));
        assert!(monitor.select(&picked, host.window_id));
        let (active, view, mailbox) = active_for(&host, &picked, "w1", cx);
        monitor.activate(active);
        assert_eq!(
            monitor.input_status(host.window_id, cx),
            Some(fl!("sidebar-rex-input-start"))
        );
        mailbox.publish_for_test(SurfaceUpdate::Frame(frame()));
        view.update(cx, |view, cx| {
            view.poll(cx);
        });
        assert_eq!(
            monitor.input_status(host.window_id, cx),
            Some(fl!("sidebar-rex-input-live"))
        );
        let mut report = serde_json::json!({"selected": {}});
        monitor.input.describe(&mut report, cx);
        assert_eq!(report["selected"]["state"], serde_json::json!(Health::Live));
        assert_eq!(report["selected"]["read_only"], serde_json::json!(false));
        // A clean read loss leaves the pane read only while it waits to reconnect.
        mailbox.expired_read_for_test();
        assert_eq!(
            monitor.input_status(host.window_id, cx),
            Some(fl!("sidebar-rex-input-failed"))
        );
        let mut report = serde_json::json!({"selected": {}});
        monitor.input.describe(&mut report, cx);
        assert_eq!(
            report["selected"]["state"],
            serde_json::json!(Health::Connecting)
        );
        assert_eq!(report["selected"]["read_only"], serde_json::json!(true));
        // The device's connection loss is stale, and the pane says read only.
        monitor.fail(spaceport_control_protocol::protocol::rex::Failure::Unreachable);
        assert_eq!(monitor.status(), fl!("sidebar-rex-stale"));
        assert_eq!(monitor.stale_device(), Some("lab"));
        assert_eq!(
            monitor.pane_status(host.window_id, cx),
            format!(
                "{} · {}",
                fl!("sidebar-rex-title"),
                fl!("sidebar-rex-stale")
            )
        );
        assert_eq!(monitor.input_status(host.window_id, cx), None);
        // A new verified roster restores the live status; its attachment is
        // reconnecting until the first frame paints.
        monitor.publish(reborn_sample());
        assert_eq!(monitor.status(), fl!("sidebar-rex-live"));
        assert!(monitor.select(&picked, host.window_id));
        let (active, view, mailbox) = active_for(&host, &picked, "w1", cx);
        monitor.activate(active);
        assert_eq!(
            monitor.input_status(host.window_id, cx),
            Some(fl!("sidebar-rex-input-start"))
        );
        mailbox.publish_for_test(SurfaceUpdate::Frame(frame()));
        view.update(cx, |view, cx| {
            view.poll(cx);
        });
        assert_eq!(
            monitor.input_status(host.window_id, cx),
            Some(fl!("sidebar-rex-input-live"))
        );
        assert!(monitor.can_resume_input(cx));
        host
    });
}
