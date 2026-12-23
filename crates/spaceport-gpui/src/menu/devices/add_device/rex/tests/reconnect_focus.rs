// ABOUTME: Keep the keys with the page that owns them when a reconnect lands.
// ABOUTME: Close the picker that asked for it before the restored pane types.
use super::*;
use crate::{
    controls::Command, menu::Page, search_input::SearchInput, sidebar::layout_tests::fixture_window,
};
use spaceport_rex_client::control::Pin;

#[test]
fn a_closed_ssh_login_requires_review_but_a_timeout_can_recover() {
    use spaceport_rex_client::{Error, ssh};
    use std::io::ErrorKind;
    let refused =
        |kind: ErrorKind| Refusal::connection(Error::Ssh(ssh::Error::Stream(kind.into())));
    assert!(refused(ErrorKind::UnexpectedEof).review);
    assert!(!refused(ErrorKind::TimedOut).review);
}

/// One session, one window and two supported panes, so a restore can ask for
/// a stream on the pane the user had.
fn roster() -> Vec<u8> {
    serde_json::json!({
        "account":"guest","api_revision":31,"endpoint":"unix:///demo",
        "host_id":"host","instance_id":"i","rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[{"session_id":"s","label":"studio","member_count":1,"revision":3,"blocks":[
            {"block_id":"a","label":"shell","creator_name":"com.superlogical.terminal",
                "window_id":"w","layer_id":"l",
                "status":{"records":[{"effective_app":"pi","state":"idle","updated_at":"now"}]}},
            {"block_id":"b","label":"shell","creator_name":"com.superlogical.terminal",
                "window_id":"w","layer_id":"m",
                "status":{"records":[{"effective_app":"pi","state":"idle","updated_at":"now"}]}}
        ]}]
    })
    .to_string()
    .into_bytes()
}

/// A live device with both panes on screen. The target is refused before any
/// transport starts.
fn reconnected(cx: &mut App) {
    let bytes = roster();
    let Ok(roster) = spaceport_rex_client::Roster::decode(&bytes) else {
        panic!("fixture roster")
    };
    let Ok(pin) = Pin::decode(&bytes) else {
        panic!("invalid device fixture")
    };
    let mut monitor = Monitor::default();
    monitor.device = Some("-fixture".into());
    // A live device holds the generation its connection was opened on.
    let (epoch, _publish, _feed) = spaceport_rex_runtime::subscription::open::<(), ()>(
        spaceport_rex_runtime::device::DeviceKey::new("-fixture"),
    );
    monitor.session.connect(epoch);
    monitor.accept_input(pin);
    let Ok(observation) = crate::rex::Observation::prepare(&roster) else {
        panic!("fixture observation")
    };
    monitor.publish(observation);
    monitor.register(cx);
}

/// The pane the user was typing in before the device went stale.
fn pane() -> Key {
    ("s".into(), "b".into())
}

fn palette_search(view: &SpaceportWindow) -> Entity<SearchInput> {
    let Some(palette) = view.menu.palette.as_ref() else {
        panic!("no palette")
    };
    palette.search.clone()
}

fn window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
        cx.set_global(crate::menu::devices::RexDevices::default());
        reconnected(cx);
    });
    cx.add_window_view(fixture_window)
}

#[gpui::test]
fn the_palette_keeps_the_keys_when_a_reconnect_finishes(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(view.preview_rex_pane(&pane(), window, cx));
            view.open_palette(crate::palette::Filter::All, window, cx);
            assert_eq!(view.menu.page, Some(Page::Palette));
        });
    });
    let search = view.read_with(cx, |view, _| palette_search(view));
    let focus = search.read_with(cx, |search, _| search.focus.clone());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            // The request lands while the user is typing in the palette.
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: None,
                    resumed: Resume::None,
                    restore: Some(pane()),
                    shown: Some(pane()),
                    target: "-fixture".into(),
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.menu.page, Some(Page::Palette));
            assert_eq!(window.focused(cx), Some(focus.clone()));
        });
    });
    // The pane comes back on screen without asking for a stream.
    view.read_with(cx, |view, cx| {
        assert_eq!(view.rex_pane_key(cx), Some(pane()));
        assert!(Monitor::current(cx).visible());
        assert!(cx.global::<Devices>().input_workers.is_empty());
    });
    cx.simulate_input("marker");
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    // The marker stayed in the palette: no shell was given it.
    assert_eq!(
        cx.update(|_, cx| search.read(cx).text().to_owned()),
        "marker"
    );
    cx.update(|_, cx| {
        assert!(Monitor::current(cx).input_view().is_none());
        assert!(cx.global::<Devices>().input_workers.is_empty());
    });
}

#[gpui::test]
fn the_devices_picker_closes_before_the_restored_pane_takes_the_keys(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(view.preview_rex_pane(&pane(), window, cx));
            view.command(Command::Sessions, window, cx);
            assert_eq!(view.menu.page, Some(Page::Devices));
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: None,
                    resumed: Resume::None,
                    restore: Some(pane()),
                    shown: Some(pane()),
                    target: "-fixture".into(),
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.menu.page, None, "the picker stayed open");
            // The dismissal hands the keys to the pane, not to the window.
            assert_ne!(window.focused(cx), Some(view.focus.clone()));
            assert_eq!(cx.global::<Devices>().input_workers.len(), 1);
        });
    });
}

#[gpui::test]
fn a_late_reconnect_keeps_the_pane_and_device_the_user_chose_meanwhile(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(view.preview_rex_pane(&("s".into(), "a".into()), window, cx));
            view.open_palette(crate::palette::Filter::All, window, cx);
        });
    });
    let search = view.read_with(cx, |view, _| palette_search(view));
    let focus = search.read_with(cx, |search, _| search.focus.clone());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            // The request started on pane a; the user moved to pane b.
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: None,
                    resumed: Resume::None,
                    restore: Some(("s".into(), "a".into())),
                    shown: Some(pane()),
                    target: "-fixture".into(),
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.rex_pane_key(cx), Some(pane()));
            assert_eq!(view.menu.page, Some(Page::Palette));
            assert_eq!(window.focused(cx), Some(focus.clone()));
            // The user then left the device altogether.
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: None,
                    resumed: Resume::None,
                    restore: Some(pane()),
                    shown: Some(pane()),
                    target: "-fixture".into(),
                },
                false,
                false,
                window,
                cx,
            );
            assert_eq!(view.menu.page, Some(Page::Palette));
            assert_eq!(window.focused(cx), Some(focus.clone()));
            assert!(cx.global::<Devices>().input_workers.is_empty());
        });
    });
}

#[gpui::test]
fn a_reconnect_the_app_made_by_itself_never_takes_the_keys(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(view.preview_rex_pane(&pane(), window, cx));
            view.open_palette(crate::palette::Filter::All, window, cx);
        });
    });
    let search = view.read_with(cx, |view, _| palette_search(view));
    let focus = search.read_with(cx, |search, _| search.focus.clone());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            // The retry lands while the user is typing somewhere else.
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Nobody,
                    moved_to: None,
                    resumed: Resume::None,
                    restore: Some(pane()),
                    shown: Some(pane()),
                    target: "-fixture".into(),
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.menu.page, Some(Page::Palette));
            assert_eq!(window.focused(cx), Some(focus.clone()));
        });
    });
    // The pane is back on screen with the selection it had, read-only.
    view.read_with(cx, |view, cx| {
        assert_eq!(view.rex_pane_key(cx), Some(pane()));
        assert!(Monitor::current(cx).input_view().is_none());
        assert!(cx.global::<Devices>().input_workers.is_empty());
    });
    cx.simulate_input("marker");
    cx.run_until_parked();
    assert_eq!(
        cx.update(|_, cx| search.read(cx).text().to_owned()),
        "marker"
    );
}

#[gpui::test]
fn a_retry_does_not_close_the_picker_that_asked_for_nothing(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(view.preview_rex_pane(&pane(), window, cx));
            view.command(Command::Sessions, window, cx);
            assert_eq!(view.menu.page, Some(Page::Devices));
            let focus = window.focused(cx);
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Nobody,
                    moved_to: None,
                    resumed: Resume::None,
                    restore: Some(pane()),
                    shown: Some(pane()),
                    target: "-fixture".into(),
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.menu.page, Some(Page::Devices));
            assert_eq!(window.focused(cx), focus);
            assert!(cx.global::<Devices>().input_workers.is_empty());
        });
    });
}
