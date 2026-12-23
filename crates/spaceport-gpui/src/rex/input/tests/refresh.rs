// ABOUTME: Keep the keyboard on the split the user picked when the roster refreshes.
// ABOUTME: Revoke it when that block leaves instead of binding its replacement.
use super::*;
use crate::rex::tests::surface;

#[gpui::test]
fn a_refresh_keeps_input_on_the_picked_split(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        // Tab w1 splits b and c, and the server focuses b.
        let sample = || {
            let mut sample = crate::rex::tests::spaces::workspace_sample();
            for pane in &mut sample.spaces[0].tabs[1].panes {
                pane.supported = true;
            }
            sample
        };
        let picked: Key = ("s".into(), "c".into());
        let focused: Key = ("s".into(), "b".into());
        let shown = |monitor: &Monitor| monitor.drawn(surface()).map(|drawn| drawn.key.clone());
        let mut monitor = Monitor::default();
        monitor.publish(sample());
        assert!(monitor.select(&picked, surface()));
        let link = worker::Link::for_test();
        let mailbox = link.mailbox.clone();
        let Ok(id) = TerminalId::new("c") else {
            panic!("invalid terminal ID")
        };
        let view = terminal_view(&host, id, link, cx);
        monitor.activate(Active {
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            socket: Arc::default(),
            key: picked.clone(),
            mailbox,
            surface: surface(),
            view,
            window: "w1".into(),
            ended: false,
            _pending: Arc::new(()),
        });
        assert!(monitor.input.view(&picked, surface()).is_some());
        assert!(monitor.input.view(&focused, surface()).is_none());
        // A refresh that still reports both splits leaves input where it was.
        monitor.publish(sample());
        assert_eq!(shown(&monitor), Some(picked.clone()));
        assert!(monitor.input.view(&picked, surface()).is_some());
        assert!(monitor.input.view(&focused, surface()).is_none());
        // The picked block leaves. Nothing may inherit its keyboard.
        let mut roster = crate::rex::tests::spaces::workspace_roster();
        roster.sessions[0]
            .blocks
            .retain(|block| block.block_id != "c");
        let Ok(removed) = crate::rex::Observation::prepare(&roster) else {
            panic!("invalid roster")
        };
        monitor.publish(removed);
        assert_eq!(shown(&monitor), Some(focused));
        assert!(monitor.input_view().is_none());
        host
    });
}
