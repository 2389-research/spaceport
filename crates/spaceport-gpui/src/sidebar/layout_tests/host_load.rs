//! A host's header carries its load without growing, and the switch takes it
//! away.
use super::*;
use crate::host_load::{Load, Memory};

#[gpui::test]
fn a_host_header_shows_its_load_and_the_switch_takes_it_away(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        // Headers are drawn for a window with several hosts.
        let mut view = fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(snapshot(1)));
        let mut remote = layout_host("ssh:test", "Remote", ssh("me@100.84.59.116"));
        remote.live_mut().snapshot = view.live.snapshot.clone();
        view.endpoints.push(remote);
        view
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let (header, load, status) = ("host-local", "host-load-local", "host-status-local");
    let before = cx.debug_bounds(header).unwrap();
    let dot = cx.debug_bounds(status).unwrap();
    // Nothing has been sampled, so the header says nothing about its load.
    assert!(cx.debug_bounds(load).is_none());
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.host_load.seed(
                spaceport_remote::Host::Local,
                Load {
                    cpu: Some(12.),
                    memory: Memory::Percent(34.),
                },
            );
            cx.notify();
        })
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let reading = cx.debug_bounds(load).unwrap();
    // The reading sits inside its header, before the status dot, and the
    // header keeps its height.
    assert_eq!(cx.debug_bounds(header).unwrap(), before);
    assert!(before.contains(&reading.center()));
    assert!(reading.left() > before.left());
    assert!(reading.right() <= dot.left());
    // Turning the feature off takes the reading away again.
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.config.show_host_load = false;
            cx.notify();
        })
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds(load).is_none());
    assert_eq!(cx.debug_bounds(header).unwrap(), before);
}

/// A long label with a reading still keeps its dot in place: the load takes
/// its room from the label, which truncates, never from the dot.
#[gpui::test]
fn a_long_label_truncates_rather_than_pushing_the_dot(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(snapshot(1)));
        let long_name = "a-very-long-host-label-that-would-crowd-the-row";
        let mut remote = layout_host("ssh:test", long_name, ssh("me@100.84.59.116"));
        remote.live_mut().snapshot = view.live.snapshot.clone();
        view.endpoints.push(remote);
        view
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let (load, status) = ("host-load-local", "host-status-local");
    let header = "host-local";
    let before = cx.debug_bounds(header).unwrap();
    assert!(cx.debug_bounds(load).is_none());
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.host_load.seed(
                spaceport_remote::Host::Local,
                Load {
                    cpu: Some(95.),
                    memory: Memory::Pressure(
                        spaceport_control_protocol::protocol::hosts::MemoryPressure::Critical,
                    ),
                },
            );
            cx.notify();
        })
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let reading = cx.debug_bounds(load).unwrap();
    // The reading paints left of the dot and inside the header, which keeps
    // its geometry; the label gives the room, so the dot is never pushed
    // off the row or covered by the reading.
    assert_eq!(cx.debug_bounds(header).unwrap(), before);
    assert!(reading.right() <= cx.debug_bounds(status).unwrap().left());
    assert!(before.contains(&reading.center()));
}
