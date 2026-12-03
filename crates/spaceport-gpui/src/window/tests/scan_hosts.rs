// ABOUTME: Checks a window that shows only Herdr 2 still scans this computer.
// ABOUTME: A herdr-core terminal runs here, so its ports come from this machine.

use crate::sidebar::layout_tests::fixture_core_window;
use spaceport_remote::Host;

#[gpui::test]
fn a_window_showing_only_herdr_2_scans_this_computer_for_its_ports(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    // A window opened on a Core group holds no legacy endpoint, so no
    // endpoint's host is watched for it.
    cx.update(|_, cx| view.update(cx, |view, _| view.endpoints.clear()));
    let hosts = cx.update(|_, cx| view.read(cx).watched_hosts());
    assert_eq!(
        hosts,
        [Host::Local],
        "the core's terminals run on this computer"
    );
}

#[gpui::test]
fn a_window_with_its_own_local_endpoint_names_no_second_local(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    // The fixture carries its own local endpoint (a local socket target);
    // connected_hosts names this computer, and the core's clause must not
    // add a second Local to watch.
    let hosts = cx.update(|_, cx| view.read(cx).watched_hosts());
    let locals = hosts.iter().filter(|h| **h == Host::Local).count();
    assert_eq!(locals, 1, "{hosts:?} names this computer once");
}
