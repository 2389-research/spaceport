//! Prove a launch opens Herdr first and a restored Rex layout leaves the
//! user's focus and keyboard where their own startup put them.
use super::*;
use crate::{
    SpaceportWindow,
    menu::{
        Page,
        devices::{RexDevices, RexKeys, RexLanding},
    },
    sidebar::layout_tests::fixture_window,
};
use gpui::Entity;
use spaceport_client::ConnectTarget;

/// A launch: one window on the user's Herdr terminal, the layout the last quit
/// saved, and one device the launch opted into.
fn launch(
    cx: &mut gpui::TestAppContext,
) -> (Entity<SpaceportWindow>, &mut gpui::VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        let mut devices =
            RexDevices::with_saved(vec![host("lab", true)], saved_record(vec![saved("lab")]));
        devices.queue_startup();
        cx.set_global(devices);
    });
    cx.add_window_view(fixture_window)
}

/// A verified device behind the window's Herdr surface, with a roster whose
/// saved pane `key("b")` can be resumed.
fn behind_herdr(cx: &mut App, target: &str) {
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some(target.into());
    monitor.publish(roster("studio", "docs"));
    monitor.register(cx);
}

/// A device the window already showed, with both panes on screen.
fn on_screen(cx: &mut App, target: &str) {
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    monitor.publish(roster("studio", "docs"));
    assert!(monitor.select(&key("b"), surface()));
    monitor.register(cx);
}

#[gpui::test]
async fn a_launch_starts_the_saved_device_after_herdr_and_keeps_its_focus(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = launch(cx);
    cx.update(|window, cx| {
        // The window opens on the user's own terminal first. Only once a
        // window exists does the launch ask for the device it saved:
        // `Devices::start_next` calls this entry point for the launch's one
        // window, and the test drives that entry point directly as the other
        // launch tests do.
        view.update(cx, |view, _| {
            view.endpoints[0].connection.target = ConnectTarget::Local;
        });
        let herdr = view.read_with(cx, |view, _| view.endpoints[0].connection.target.clone());
        // The user's own startup leaves the keyboard on the window's terminal.
        let terminal = view.read_with(cx, |view, _| view.focus.clone());
        window.focus(&terminal, cx);
        assert_eq!(window.focused(cx), Some(terminal.clone()));
        assert!(!RexDevices::reserves_window(cx));
        let started = view.update(cx, |view, cx| view.open_next_rex(window, cx));
        assert!(started, "the launch began no request for its saved device");
        assert!(RexDevices::reserves_window(cx));
        assert_eq!(cx.windows().len(), 1, "the launch opened another window");
        view.read_with(cx, |view, cx| {
            assert_eq!(
                view.endpoints[0].connection.target, herdr,
                "the launch moved the window off the endpoint it opened on"
            );
            assert_eq!(view.selected_endpoint, 0);
            assert!(
                Monitor::try_current(cx).is_none(),
                "the launch put a Rex surface over Herdr"
            );
            assert!(view.rex_pane_key(cx).is_none());
        });
        assert_eq!(
            window.focused(cx),
            Some(terminal),
            "the launch took the keyboard from the user's startup"
        );
    });
}

#[gpui::test]
async fn a_restored_pane_preselects_without_taking_the_focus(cx: &mut gpui::TestAppContext) {
    let (view, cx) = launch(cx);
    cx.update(|window, cx| {
        behind_herdr(cx, "lab");
        view.update(cx, |view, cx| {
            // The user's own startup leaves the keyboard on the window's
            // terminal; the Startup landing must not take it.
            window.focus(&view.focus, cx);
            let terminal = view.focus.clone();
            assert_eq!(window.focused(cx), Some(terminal.clone()));
            // The Startup landing: the launch verified the device and resumes
            // the pane the last quit saved without opening the device.
            view.resume_rex_startup(
                "lab",
                Resume::Open {
                    key: key("b"),
                    scroll: 0,
                },
                cx,
            );
            let monitor = Monitor::current(cx);
            assert_eq!(monitor.selected_pane(), Some(&key("b")));
            // The device points at its pane, but the surface is still Herdr
            // and the keys never moved.
            assert!(!monitor.visible());
            assert_eq!(window.focused(cx), Some(terminal));
            assert!(view.rex_pane_key(cx).is_none());
            assert!(monitor.input_view().is_none());
            assert!(view.flash.is_none());
        });
    });
}

#[gpui::test]
async fn an_app_initiated_reconnect_never_claims_the_keyboard(cx: &mut gpui::TestAppContext) {
    let (view, cx) = launch(cx);
    cx.update(|window, cx| {
        on_screen(cx, "lab");
        view.update(cx, |view, cx| {
            view.open_palette(crate::palette::Filter::All, window, cx);
        });
    });
    let search = view.read_with(cx, |view, _| {
        let Some(palette) = view.menu.palette.as_ref() else {
            panic!("the palette did not open")
        };
        palette.search.clone()
    });
    let focused = search.read_with(cx, |search, _| search.focus.clone());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            // The retry the app armed by itself lands while the user is typing
            // in the palette: the pane returns read-only and the keys stay put.
            view.finish_rex_reconnect(
                RexLanding {
                    keys: RexKeys::Nobody,
                    moved_to: None,
                    resumed: Resume::None,
                    restore: Some(key("b")),
                    shown: Some(key("b")),
                    target: "lab".into(),
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(window.focused(cx), Some(focused.clone()));
            assert_eq!(view.menu.page, Some(Page::Palette));
        });
    });
    view.read_with(cx, |view, cx| {
        assert_eq!(view.rex_pane_key(cx), Some(key("b")));
        assert!(Monitor::current(cx).visible());
        assert!(Monitor::current(cx).input_view().is_none());
    });
    cx.simulate_input("marker");
    cx.run_until_parked();
    assert_eq!(
        cx.update(|_, cx| search.read(cx).text().to_owned()),
        "marker"
    );
}
