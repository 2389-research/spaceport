// ABOUTME: Keep a disconnected Rex device from handing the keyboard to Herdr.
// ABOUTME: Check keys, text, paste and the input method reach no shell unasked.
use super::*;
use crate::sidebar::layout_tests::fixture_window;
use std::prelude::v1::test;

/// The identity every saved device in these tests holds. Nothing here dials
/// it: an SSH device's pin names its listener, and `Host::new` checks only
/// that form.
fn identity() -> Vec<u8> {
    serde_json::json!({
        "account":"alex","api_revision":31,"endpoint":"unix:///run/user/1000/rex/server.sock",
        "host_id":"machine","instance_id":"fixture","rex_version":"1.0.1",
        "principal":{"uid":1000,"gid":10,"kind":"peer","transport":"unix"}
    })
    .to_string()
    .into_bytes()
}

/// A shared window showing `shown`'s pane beside every other target, with
/// each target saved and connected.
fn shared_window<'a>(
    targets: &[&str],
    shown: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<SpaceportWindow>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        cx.set_global(Devices::default());
        cx.set_global(crate::menu::devices::RexDevices::default());
        // The window shows the device it selects, so that one is connected first.
        let order = std::iter::once(&shown).chain(targets.iter().filter(|t| **t != shown));
        for target in order {
            let Ok(host) = Host::new(target, "Lab", &identity()) else {
                panic!("invalid fixture identity")
            };
            cx.global_mut::<Devices>().remember(host);
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some((*target).into());
            monitor.publish(crate::rex::tests::sample());
            monitor.register(cx);
        }
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update_in(cx, |view, window, cx| {
        assert!(view.select_rex_space("s", window, cx));
        assert!(view.rex_visible(cx));
    });
    (view, cx)
}

/// Disconnects `target` in the Devices picker and leaves the picker with
/// Escape, as the user does: the keys pressed next are the ones that must
/// reach nothing.
fn disconnect_from_the_picker(
    view: &Entity<SpaceportWindow>,
    target: &str,
    cx: &mut VisualTestContext,
) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(crate::Command::Sessions, window, cx);
            assert_eq!(view.menu.page, Some(crate::menu::Page::Devices));
            view.rex_device_action(target, Action::Disconnect, window, cx);
        });
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, None, "the picker stayed open");
    });
}

fn pressed(key: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap_or_else(|_| panic!("unreadable key {key}")),
        is_held: false,
        prefer_character_input: false,
    }
}

/// What the user's next keystroke does: nothing reaches a shell, and nothing
/// is held for one either.
fn typing_reaches_no_shell(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(
                view.rex_visible(cx),
                "the Herdr shell under the Rex surface took the keys"
            );
            // Every input path returns at that check, before it can hold,
            // queue or send an event for the Herdr pane.
            view.replace_text_in_range(None, "marker", window, cx);
            view.replace_and_mark_text_in_range(None, "composed", None, window, cx);
            view.paste(cx);
            view.key_down(&pressed("enter"), window, cx);
            assert!(view.marked.is_empty(), "text became a composition");
            assert_eq!(view.pending_input.len(), 0, "input waited to be sent");
            assert!(view.flash.is_none(), "the window offered a connection");
        });
    });
}

#[gpui::test]
fn the_last_device_leaves_no_destination_for_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = shared_window(&["lab"], "lab", cx);
    disconnect_from_the_picker(&view, "lab", cx);
    view.read_with(cx, |view, cx| {
        assert!(
            cx.try_global::<Monitor>()
                .is_some_and(Monitor::choosing_a_destination),
            "the window fell back to the Herdr shell"
        );
        assert_eq!(
            cx.try_global::<Monitor>().and_then(|m| m.device.clone()),
            None
        );
        assert_eq!(view.rex_space_id(cx), None);
        // The device stays saved, and no window claims to be on it.
        assert_eq!(cx.global::<Devices>().hosts.len(), 1);
        let report = crate::rex::report(cx);
        assert!(
            report
                .as_ref()
                .is_some_and(|r| r["state"] == "disconnected"),
            "the CLI would report a device to type in: {report:?}"
        );
        assert_eq!(
            crate::rex::report(cx).unwrap_or_default()["devices"][0]["target"],
            "lab"
        );
    });
    typing_reaches_no_shell(&view, cx);
}

#[gpui::test]
fn a_remaining_device_waits_for_the_user_to_choose_it(cx: &mut TestAppContext) {
    let (view, cx) = shared_window(&["lab", "office"], "lab", cx);
    disconnect_from_the_picker(&view, "lab", cx);
    view.read_with(cx, |view, cx| {
        assert!(
            cx.try_global::<Monitor>()
                .is_some_and(Monitor::choosing_a_destination),
            "the window fell back to the Herdr shell"
        );
        assert_eq!(view.rex_space_id(cx), None);
        assert!(Monitor::find(Some("office"), cx).is_some());
    });
    typing_reaches_no_shell(&view, cx);
    view.update_in(cx, |view, window, cx| {
        // Choosing the other device is what gives it the keys.
        assert!(view.select_rex_device_space(Some("office"), "s", window, cx));
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("office"));
        assert!(
            Monitor::find(None, cx).is_none(),
            "a placeholder became a device"
        );
        assert_eq!(view.rex_space_id(cx), Some("s"));
        assert!(view.rex_visible(cx));
    });
}

#[gpui::test]
fn herdr_in_another_window_leaves_the_disconnected_owner_alone(cx: &mut TestAppContext) {
    let (owner, first) = shared_window(&["lab"], "lab", cx);
    disconnect_from_the_picker(&owner, "lab", first);
    let (other, second) = cx.add_window_view(fixture_window);
    other.update_in(second, |view, _, cx| {
        let herdr = view.endpoints[0].id.clone();
        assert!(view.select_endpoint(&herdr, cx).is_ok());
    });
    owner.read_with(second, |view, cx| {
        assert!(view.rex_visible(cx));
        assert!(cx.global::<Monitor>().choosing_a_destination());
    });
}

#[gpui::test]
fn choosing_herdr_grants_the_shell_the_keys(cx: &mut TestAppContext) {
    let (view, cx) = shared_window(&["lab"], "lab", cx);
    disconnect_from_the_picker(&view, "lab", cx);
    cx.update(|_, cx| {
        assert!(
            cx.try_global::<Monitor>()
                .is_some_and(Monitor::choosing_a_destination),
            "the window fell back to the Herdr shell"
        );
        view.update(cx, |view, cx| {
            // The Herdr host row is the destination the user picked.
            let herdr = view.endpoints[0].id.clone();
            assert!(view.select_endpoint(&herdr, cx).is_ok());
        });
    });
    view.read_with(cx, |host, cx| {
        assert!(!host.rex_visible(cx));
        assert!(
            Monitor::find(None, cx).is_none(),
            "the placeholder blocks Add Device"
        );
        let monitor = cx.try_global::<Monitor>().and_then(|m| m.device.clone());
        assert_eq!(monitor, None);
        assert!(
            !cx.try_global::<Monitor>()
                .is_some_and(Monitor::choosing_a_destination)
        );
    });
}

#[gpui::test]
fn disconnecting_from_a_shown_herdr_shell_leaves_it_in_use(cx: &mut TestAppContext) {
    let (view, cx) = shared_window(&["lab"], "lab", cx);
    // The user chose the Herdr shell before opening the picker, so its keys
    // are not a silent fallback when the device goes.
    cx.update(|_, cx| view.update(cx, |_, cx| Monitor::show_herdr(cx)));
    disconnect_from_the_picker(&view, "lab", cx);
    view.read_with(cx, |host, cx| {
        assert!(!host.rex_visible(cx));
        assert!(
            !cx.try_global::<Monitor>()
                .is_some_and(Monitor::choosing_a_destination)
        );
    });
}

#[gpui::test]
fn disconnecting_a_background_device_keeps_the_pane_working(cx: &mut TestAppContext) {
    let (view, cx) = shared_window(&["lab", "office"], "lab", cx);
    disconnect_from_the_picker(&view, "office", cx);
    view.read_with(cx, |view, cx| {
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("lab"));
        assert_eq!(view.rex_space_id(cx), Some("s"));
        assert!(Monitor::find(Some("office"), cx).is_none());
        assert!(!cx.global::<Monitor>().choosing_a_destination());
    });
}
