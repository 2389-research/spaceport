// ABOUTME: Check the history offset a saved layout keeps for an attached pane.
// ABOUTME: Keep a pane at its live bottom saving no offset at all.
use super::*;
use crate::rex::restore::{
    capture,
    tests::{host, key, roster, saved},
};

#[gpui::test]
fn an_attached_pane_saves_the_history_offset_it_was_scrolled_to(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let fixture = crate::sidebar::layout_tests::fixture_window(window, cx);
        cx.set_global(crate::menu::devices::RexDevices::with_hosts(vec![host(
            "lab", true,
        )]));
        let mut monitor = Monitor {
            device: Some("lab".into()),
            ..Monitor::default()
        };
        monitor.publish(roster("studio", "docs"));
        let key = key("b");
        assert!(monitor.select(&key, surface()));
        let link = worker::Link::for_test();
        let mailbox = link.mailbox.clone();
        let Ok(id) = TerminalId::new("b") else {
            panic!("invalid terminal ID")
        };
        let view = terminal_view(&fixture, id, link, cx);
        view.update(cx, |view, _| view.scroll_for_test(40));
        monitor.activate(Active {
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            socket: Arc::default(),
            key: key.clone(),
            mailbox,
            surface: surface(),
            view,
            window: "w".into(),
            _pending: Arc::new(()),
            ended: false,
        });
        monitor.register(cx);
        let mut expected = saved("lab");
        expected.scroll = 40;
        assert_eq!(capture(cx).devices, [expected]);
        assert_eq!(Monitor::current(cx).recovery_scroll(cx), Some((key, 40)));
        fixture
    });
}
