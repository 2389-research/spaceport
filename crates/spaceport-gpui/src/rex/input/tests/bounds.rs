// ABOUTME: Bound parked streams, input workers and flooded screens across panes and devices.
// ABOUTME: Switch more than four panes under output pressure without growing any shared pool.
use super::*;
use spaceport_backend::SurfaceUpdate;
use spaceport_rex_client::{Block, Placement};
use std::sync::Arc;

/// A roster with `count` supported panes, two per tab, so a test can walk
/// past the parked pool without touching layout geometry.
fn many_panes(count: usize) -> crate::rex::Observation {
    let mut roster = crate::rex::tests::spaces::workspace_roster();
    let session = &mut roster.sessions[0];
    let Ok(template) = serde_json::to_value(&session.blocks[0]) else {
        panic!("the fixture block did not serialize");
    };
    let mut blocks = Vec::new();
    for index in 0..count {
        let mut value = template.clone();
        value["block_id"] = serde_json::json!(format!("b{index}"));
        value["label"] = serde_json::json!(format!("pane {index}"));
        value["window_id"] = serde_json::json!(format!("w{}", index / 2));
        value["layer_id"] = serde_json::json!(format!("l{}", index % 2));
        let Ok(mut block) = serde_json::from_value::<Block>(value) else {
            panic!("the fixture block did not decode");
        };
        block.placement = Some(Placement {
            active_window: index / 2 == 0,
            focused: index % 2 == 0,
            layer_index: index % 2,
            rect: if index % 2 == 0 {
                [0., 0., 0.5, 1.]
            } else {
                [0.5, 0., 0.5, 1.]
            },
            window_index: index / 2,
            window_label: format!("Tab {}", index / 2),
        });
        blocks.push(block);
    }
    session.blocks = blocks;
    roster.sessions.truncate(1);
    let Ok(sample) = crate::rex::Observation::prepare(&roster) else {
        panic!("the fixture roster did not prepare");
    };
    sample
}

/// One attached view over a link with no worker, so a test can publish a
/// screen flood and park the stream without starting a thread.
fn active_for(
    host: &SpaceportWindow,
    key: &Key,
    window: &str,
    cx: &mut Context<SpaceportWindow>,
) -> (Active, Arc<worker::Mailbox>) {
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
            view,
            window: window.into(),
            ended: false,
            _pending: Arc::new(()),
        },
        mailbox,
    )
}

fn flood(mailbox: &worker::Mailbox, pane: usize) {
    for tick in 0..32u32 {
        mailbox.publish_for_test(SurfaceUpdate::Title(format!("{pane}-{tick}")));
    }
}

#[gpui::test]
fn switching_six_panes_under_a_flood_keeps_every_pool_bounded(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        // A second device parks two streams, so the shared pool is full when
        // the first device opens its third pane.
        let mut office = Monitor::alongside_herdr();
        office.device = Some("office".into());
        office.register(cx);
        let mut tracked = Vec::new();
        for block in ["o0", "o1"] {
            let key: Key = ("off".into(), block.into());
            let (active, mailbox) = active_for(&host, &key, "w1", cx);
            let monitor = Monitor::find_mut(Some("office"), cx)
                .unwrap_or_else(|| panic!("the office device is missing"));
            monitor.activate(active);
            monitor.park_input();
            tracked.push(mailbox);
        }
        assert_eq!(
            tracked.iter().filter(|mailbox| !mailbox.stopped()).count(),
            2
        );

        let mut lab = Monitor::alongside_herdr();
        lab.device = Some("lab".into());
        lab.publish(many_panes(6));
        lab.register(cx);
        let keys: Vec<Key> = (0..6)
            .map(|index| ("s".into(), format!("b{index}").into()))
            .collect();
        let mut lab_mailboxes = Vec::new();
        for (index, key) in keys.iter().enumerate() {
            {
                let monitor = Monitor::find_mut(Some("lab"), cx)
                    .unwrap_or_else(|| panic!("the lab device is missing"));
                assert!(monitor.select(key, surface()));
                assert!(
                    monitor.parked.len() <= budget::PARKED_PER_DEVICE,
                    "one device parked past its budget"
                );
            }
            let parked: usize = Monitor::all(cx).iter().map(|m| m.parked.len()).sum();
            assert!(
                parked <= budget::PARKED_STREAMS,
                "parked streams grew past the shared pool"
            );
            evict_for(&spaceport_rex_runtime::device::DeviceKey::new("lab"), cx);
            let alive = tracked.iter().filter(|mailbox| !mailbox.stopped()).count();
            assert!(
                alive <= budget::INPUT_WORKERS,
                "an output flood switched past the worker pool"
            );
            let (active, mailbox) = active_for(&host, key, &format!("w{}", index / 2), cx);
            let monitor = Monitor::find_mut(Some("lab"), cx)
                .unwrap_or_else(|| panic!("the lab device is missing"));
            monitor.activate(active);
            flood(&mailbox, index);
            lab_mailboxes.push(mailbox.clone());
            tracked.push(mailbox);
        }

        let lab =
            Monitor::find(Some("lab"), cx).unwrap_or_else(|| panic!("the lab device is missing"));
        let parked: Vec<&str> = lab.parked.iter().map(|pane| pane.key.1.as_ref()).collect();
        assert_eq!(parked, ["b3", "b4"]);
        assert_eq!(
            lab_mailboxes
                .iter()
                .filter(|mailbox| !mailbox.stopped())
                .count(),
            budget::PARKED_PER_DEVICE + 1
        );
        assert!(
            tracked.iter().any(|mailbox| mailbox.stopped()),
            "the shared pool never charged a parked stream"
        );
        for (index, mailbox) in lab_mailboxes.iter().enumerate() {
            let screen = mailbox.take();
            assert!(
                mailbox.take().is_none(),
                "a flooded stream kept more than one screen"
            );
            if !mailbox.stopped() {
                let expected = format!("{index}-31");
                assert_eq!(
                    screen.as_ref().and_then(|screen| screen.title.as_deref()),
                    Some(expected.as_str())
                );
            }
        }
        host
    });
}

#[gpui::test]
fn the_input_worker_pool_refuses_a_stream_past_its_bound(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        let host = crate::sidebar::layout_tests::fixture_window(window, cx);
        let key: Key = ("s".into(), "b".into());
        let mut sample = crate::rex::tests::spaces::workspace_sample();
        for pane in &mut sample.spaces[0].tabs[1].panes {
            pane.supported = true;
        }
        let Ok(pin) =
            spaceport_rex_client::control::Pin::decode(sample.roster.to_string().as_bytes())
        else {
            panic!("invalid fixture");
        };
        let mut monitor = Monitor {
            device: Some("-fixture".into()),
            ..Monitor::default()
        };
        monitor.accept_input(pin);
        let (epoch, _publish, _feed) = spaceport_rex_runtime::subscription::open::<(), ()>(
            spaceport_rex_runtime::device::DeviceKey::new("-fixture"),
        );
        monitor.session.connect(epoch);
        monitor.publish(sample);
        assert!(monitor.select(&key, window.window_handle().window_id()));
        monitor.register(cx);
        let full: Vec<futures_channel::oneshot::Sender<()>> = std::iter::from_fn(|| {
            cx.global_mut::<crate::menu::devices::RexDevices>()
                .track_input()
        })
        .collect();
        assert_eq!(full.len(), budget::INPUT_WORKERS);
        host.request_rex_input(&key, window, cx);
        let monitor = Monitor::current(cx);
        assert!(matches!(monitor.input, Input::Failed));
        assert!(monitor.input_view().is_none());
        assert!(
            cx.global_mut::<crate::menu::devices::RexDevices>()
                .track_input()
                .is_none(),
            "the input worker pool grew past its bound"
        );
        drop(full);
        host
    });
}
