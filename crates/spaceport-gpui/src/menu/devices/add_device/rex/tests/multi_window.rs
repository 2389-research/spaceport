// ABOUTME: Check Add Device and Reopen while a second Spaceport window is open.
// ABOUTME: Each asking window claims its own place in the device it asks for.
use super::*;
use crate::{
    rex::restore::{
        Resume,
        tests::{host, key, roster},
    },
    sidebar::layout_tests::fixture_window,
};

/// A saved, stale device shown in one window: the second window asks to
/// reopen it, the connection lands, and each window keeps or claims its own
/// pane.
#[gpui::test]
fn reopen_connects_in_the_asking_window_with_a_second_window_open(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::with_hosts(vec![host("lab", true)]));
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(roster("studio", "docs"));
        monitor.register(cx);
    });
    let (owner, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(1280.), px(780.)));
    owner.update_in(cx, |view, window, cx| {
        assert!(view.select_rex_pane(&key("b"), window, cx));
        assert_eq!(view.rex_pane_key(cx), Some(key("b")));
    });
    // The connection goes stale while the first window keeps showing it.
    cx.update(|_, cx| {
        Monitor::current_mut(cx)
            .session
            .set_health(crate::rex::Health::Stale)
    });
    // The second window asks to reopen the saved device.
    let (asker, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(1280.), px(780.)));
    asker.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        assert!(
            !view.rex_visible(cx),
            "the asking window already drew the device"
        );
        view.reconnect_rex(window, cx);
        assert!(
            cx.global::<Devices>().pending.is_some(),
            "Reopen was refused while a second window was open"
        );
        assert!(cx.global::<Devices>().error.is_none());
    });
    // The verified connection lands: the asking window opens the pane it
    // asked for and the first window keeps the pane it had.
    asker.update_in(cx, |view, window, cx| {
        cx.global_mut::<Devices>().pending = None;
        Monitor::current_mut(cx)
            .session
            .set_health(crate::rex::Health::Live);
        view.finish_rex_reconnect(
            Landing {
                keys: Keys::Person,
                moved_to: None,
                resumed: Resume::Open {
                    key: key("a"),
                    scroll: 0,
                },
                restore: None,
                shown: None,
            },
            false,
            true,
            window,
            cx,
        );
        assert_eq!(view.rex_pane_key(cx), Some(key("a")));
        assert!(view.rex_visible(cx));
    });
    owner.read_with(cx, |view, cx| {
        assert_eq!(
            view.rex_pane_key(cx),
            Some(key("b")),
            "the asking window took the first window's pane"
        );
        assert!(view.rex_visible(cx));
    });
}

/// A second window is already open while this one adds a new device: the
/// request starts here, and the installed device is this window's to draw.
#[gpui::test]
fn add_device_connects_and_installs_in_the_asking_window_with_a_second_window_open(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
    });
    let (other, cx) = cx.add_window_view(fixture_window);
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.open_device_setup(window, cx);
        assert!(
            view.join_rex(
                "office".into(),
                "Office".into(),
                None,
                Keys::Person,
                window,
                cx
            ),
            "Add Device was refused while a second window was open"
        );
        assert!(cx.global::<Devices>().pending.is_some());
        assert!(
            view.menu
                .device_setup
                .as_ref()
                .is_some_and(|form| form.error.is_none())
        );
        // The verified device the connect installs is this window's to show.
        cx.global_mut::<Devices>().pending = None;
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("office".into());
        monitor.publish(roster("studio", "docs"));
        monitor.register(cx);
        assert!(view.select_rex_device_space(Some("office"), "s", window, cx));
        assert_eq!(view.rex_space_id(cx), Some("s"));
        assert!(view.rex_visible(cx));
    });
    other.read_with(cx, |view, cx| {
        assert!(
            !view.rex_visible(cx),
            "the window beside it drew the added device"
        );
        assert_eq!(view.rex_space_id(cx), None);
    });
}
