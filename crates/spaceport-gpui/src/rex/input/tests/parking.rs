// ABOUTME: Check that one device keeps only its newest parked streams.
// ABOUTME: Leave the pool's room to the other devices instead of one busy host.
use super::*;

#[gpui::test]
fn a_device_parks_only_its_newest_streams(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let mut monitor = Monitor::alongside_herdr();
        monitor.publish(crate::rex::tests::spaces::workspace_sample());
        let mut mailboxes = Vec::new();
        for block in ["a", "b", "c"] {
            let Ok(id) = TerminalId::new(block) else {
                panic!("invalid terminal ID")
            };
            let link = worker::Link::for_test();
            let mailbox = link.mailbox.clone();
            let view = terminal_view(&host, id, link, cx);
            monitor.activate(Active {
                #[cfg(all(target_os = "macos", feature = "integration-test"))]
                socket: Arc::default(),
                key: ("s".into(), block.into()),
                mailbox: mailbox.clone(),
                surface: surface(),
                view,
                window: "w1".into(),
                _pending: Arc::new(()),
                ended: false,
            });
            mailboxes.push(mailbox);
            monitor.park_input();
        }
        let keys = monitor
            .parked
            .iter()
            .map(|pane| pane.key.1.as_ref())
            .collect::<Vec<_>>();
        assert_eq!(keys, ["b", "c"]);
        assert_eq!(open(&mailboxes), [false, true, true]);
        host
    });
}

/// Which of these attachments are still alive, oldest first.
fn open(mailboxes: &[Arc<worker::Mailbox>]) -> Vec<bool> {
    mailboxes.iter().map(|mailbox| !mailbox.stopped()).collect()
}
