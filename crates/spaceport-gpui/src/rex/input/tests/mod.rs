// ABOUTME: Verify that live Rex panes use their existing stream for display.
// ABOUTME: Keep passive exports available to siblings and after a stream stops.
use super::*;

#[gpui::test]
fn exports_skip_only_the_streaming_pane(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let mut monitor = Monitor::default();
        let mut sample = crate::rex::tests::spaces::workspace_sample();
        sample.spaces[0].tabs[1].panes[1].supported = true;
        monitor.publish(sample);
        let key: Key = ("s".into(), "b".into());
        let sibling: Key = ("s".into(), "c".into());
        assert!(monitor.select(&key));
        let targets = |m: &Monitor| m.screen_target().map(|(_, keys)| keys);
        assert_eq!(targets(&monitor), Some(vec![key.clone(), sibling.clone()]));
        let cached = Arc::new(spaceport_backend::FrameData {
            width: 1,
            height: 1,
            cursor: None,
            cells: Vec::new(),
            hyperlinks: Vec::new(),
            graphics: Vec::new(),
        });
        for k in [&key, &sibling] {
            monitor.screens.frames.insert(k.clone(), cached.clone());
        }
        let link = worker::Link::for_test();
        let mailbox = link.mailbox.clone();
        let Ok(id) = TerminalId::new("b") else {
            panic!("invalid terminal ID")
        };
        monitor.activate(Active {
            key: key.clone(),
            window: "w1".into(),
            mailbox: mailbox.clone(),
            view: terminal_view(&host, id, link, cx),
            _pending: Arc::new(()),
        });
        assert_eq!(targets(&monitor), Some(vec![sibling.clone()]));
        assert!(monitor.select(&sibling));
        assert!(monitor.input_view().is_none());
        assert!(monitor.sibling_view(&key).is_some());
        assert_eq!(targets(&monitor), Some(vec![sibling.clone()]));
        // An explicit passive selection must still have an export for the CLI.
        assert!(monitor.select(&key));
        assert!(monitor.sibling_view(&key).is_none());
        assert_eq!(targets(&monitor), Some(vec![key.clone(), sibling.clone()]));
        assert!(monitor.select(&sibling));
        mailbox.stop();
        assert!(!monitor.screens.frames.contains_key(&key));
        assert!(monitor.screens.frames.contains_key(&sibling));
        assert_eq!(targets(&monitor), Some(vec![key, sibling]));
        host
    });
}
