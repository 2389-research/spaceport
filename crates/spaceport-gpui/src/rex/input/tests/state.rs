// ABOUTME: Report a Rex pane as taking keys only while they reach its shell.
// ABOUTME: Keep the last screen when a stream's program ended, and drop a stream that failed.
use super::*;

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
        window: "w1".into(),
        view: terminal_view(host, id, link, cx),
        mailbox: mailbox.clone(),
        ended: false,
        _pending: Arc::new(()),
    });
    cx.set_global(monitor);
    (picked, mailbox)
}

#[gpui::test]
fn a_failed_replacement_preserves_only_its_own_pending_scroll(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let (picked, mailbox) = attached_split(&host, cx);
        mailbox.stop();
        let other = ("s".into(), "different".into());
        cx.global_mut::<Monitor>().hold_restore_scroll(&other, 12);
        assert_eq!(cx.global::<Monitor>().recovery_scroll(cx), None);
        cx.global_mut::<Monitor>().hold_restore_scroll(&picked, 40);
        assert_eq!(
            cx.global::<Monitor>().recovery_scroll(cx),
            Some((picked, 40))
        );
        host
    });
}

#[gpui::test]
fn a_program_that_ended_keeps_its_last_screen_on_view(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let (picked, mailbox) = attached_split(&host, cx);
        let Some(view) = cx.global::<Monitor>().input_view().cloned() else {
            panic!("missing input view")
        };
        view.update(cx, |view, cx| view.end_for_test(cx));
        // Its worker stops as it reports that exit.
        mailbox.stop();
        poll(&host, window, cx);
        let monitor = cx.global::<Monitor>();
        assert!(monitor.input.view(&picked).is_some());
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
        cx.global_mut::<Monitor>().interrupt_resume();
        poll(&host, window, cx);
        assert!(cx.global::<Monitor>().input_view().is_some());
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
        assert!(!cx.global::<Monitor>().can_resume_input(cx));
        cx.global_mut::<Monitor>().mark_replacement(Some(&key));
        host.menu.page = Some(crate::menu::Page::Devices);
        assert!(cx.global::<Monitor>().can_resume_input(cx));
        poll(&host, window, cx);
        assert!(cx.global::<Monitor>().can_resume_input(cx));
        cx.global_mut::<Monitor>().interrupt_resume();
        assert!(!cx.global::<Monitor>().can_resume_input(cx));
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
                        matches!(cx.global::<Monitor>().input, Input::Attached(_)),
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
        let monitor = cx.global::<Monitor>();
        assert!(monitor.input.view(&picked).is_none());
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
