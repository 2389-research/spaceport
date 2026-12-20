// ABOUTME: Verify that live Rex panes use their existing stream for display.
// ABOUTME: Keep passive exports available to siblings and after a stream stops.
use super::*;
use crate::rex::tests::surface;
mod bounds;
mod generation;
mod held;
mod parking;
mod refresh;
mod restore;
mod state;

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
        assert!(monitor.select(&key, surface()));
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
        let Some(space) = monitor.space() else {
            panic!("missing selected workspace")
        };
        let revision = space.revision;
        monitor.screens.revision = revision;
        for k in [&key, &sibling] {
            monitor.screens.frames.insert(k.clone(), cached.clone());
        }
        let link = worker::Link::for_test();
        let mailbox = link.mailbox.clone();
        let Ok(id) = TerminalId::new("b") else {
            panic!("invalid terminal ID")
        };
        monitor.activate(Active {
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            socket: Arc::default(),
            key: key.clone(),
            window: "w1".into(),
            mailbox: mailbox.clone(),
            view: terminal_view(&host, id, link, cx),
            ended: false,
            _pending: Arc::new(()),
        });
        assert!(
            monitor.screens.frames.contains_key(&key),
            "opening discarded the preview"
        );
        assert!(monitor.preview_target(cx).is_none());
        monitor.screens.revision = revision + 1;
        assert_eq!(
            monitor.preview_target(cx),
            Some((revision, vec![key.clone()]))
        );
        assert!(monitor.screen(&key, revision).is_none());
        assert_eq!(targets(&monitor), Some(vec![sibling.clone()]));
        assert!(monitor.select(&sibling, surface()));
        assert!(monitor.input_view().is_none());
        assert!(monitor.sibling_view(&key).is_some());
        assert_eq!(targets(&monitor), Some(vec![sibling.clone()]));
        // An explicit passive selection must still have an export for the CLI.
        assert!(monitor.select(&key, surface()));
        assert!(monitor.sibling_view(&key).is_none());
        assert_eq!(targets(&monitor), Some(vec![key.clone(), sibling.clone()]));
        assert!(monitor.select(&sibling, surface()));
        mailbox.stop();
        assert!(!monitor.screens.frames.contains_key(&key));
        assert!(monitor.screens.frames.contains_key(&sibling));
        assert_eq!(targets(&monitor), Some(vec![key, sibling]));
        host
    });
}

#[gpui::test]
fn changing_devices_parks_the_original_stream_and_revokes_workspace_creation(
    cx: &mut gpui::TestAppContext,
) {
    cx.add_window_view(|window, cx| {
        let mut host = crate::sidebar::layout_tests::fixture_window(window, cx);
        cx.set_global(crate::menu::devices::RexDevices::default());
        for target in ["lab", "office"] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            monitor.publish(crate::rex::tests::spaces::workspace_sample());
            monitor.register(cx);
        }
        let key: Key = ("s".into(), "b".into());
        let link = worker::Link::for_test();
        let mailbox = link.mailbox.clone();
        let Ok(id) = TerminalId::new("b") else {
            panic!("invalid terminal ID")
        };
        let view = terminal_view(&host, id, link, cx);
        let lab = Monitor::current_mut(cx);
        assert!(lab.select(&key, surface()));
        lab.activate(Active {
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            socket: Arc::default(),
            key: key.clone(),
            window: "w1".into(),
            mailbox: mailbox.clone(),
            view,
            ended: false,
            _pending: Arc::new(()),
        });
        let Some(ticket) = lab
            .session
            .begin(spaceport_rex_runtime::operation::Intent::record(
                "lab".into(),
                crate::rex::tests::spaces::workspace_pin(),
                std::iter::empty(),
            ))
        else {
            panic!("a live device holds one request")
        };
        assert!(host.select_rex_device_pane(Some("office"), &key, window, cx));
        let office = Monitor::current(cx);
        assert_eq!(office.device.as_deref(), Some("office"));
        assert!(office.input_view().is_none());
        assert!(office.parked.is_empty());
        assert!(ticket.cancelled());
        let Some(lab) = Monitor::find(Some("lab"), cx) else {
            panic!("original device disconnected")
        };
        assert!(!lab.visible());
        assert!(lab.input_view().is_none());
        assert!(
            lab.parked
                .front()
                .is_some_and(|pane| Arc::ptr_eq(&pane.mailbox, &mailbox))
        );
        assert!(!mailbox.stopped());
        host
    });
}
