// ABOUTME: Check what a launch does with the layout the last quit saved.
// ABOUTME: Open the saved pane read-only, and say so when it is gone or replaced.
use super::*;
use crate::{
    rex::restore::{
        Resume,
        tests::{key, roster, saved, saved_record},
    },
    sidebar::layout_tests::fixture_window,
};

/// A launch that read the layout one device saved.
fn window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::with_restore(saved_record(vec![saved("lab")])));
        let mut monitor = Monitor::default();
        monitor.device = Some("lab".into());
        monitor.publish(roster("studio", "docs"));
        cx.set_global(monitor);
    });
    cx.add_window_view(fixture_window)
}

#[gpui::test]
fn the_saved_pane_returns_on_screen_without_an_input_stream(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let resumed = cx.global::<Devices>().resume("lab", cx);
            assert_eq!(
                resumed,
                Resume::Open {
                    key: key("b"),
                    scroll: 0
                }
            );
            // A launch has no pane of its own, so the answer decides what shows.
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    resumed,
                    restore: None,
                    shown: None,
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.rex_pane_key(cx), Some(key("b")));
            // Restoring a layout never opens a write-enabled stream.
            assert!(cx.global::<Devices>().input_workers.is_empty());
            assert!(cx.global::<Monitor>().input_view().is_none());
            assert!(view.flash.is_none());
        });
    });
}

#[gpui::test]
fn a_window_showing_herdr_keeps_the_keyboard_when_the_layout_lands(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        let focus = window.focused(cx);
        view.update(cx, |view, cx| {
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    resumed: Resume::Open {
                        key: key("b"),
                        scroll: 0,
                    },
                    restore: None,
                    shown: None,
                },
                false,
                // The window is on Herdr, so the device has no surface to
                // restore a pane onto and nothing may take the keys from it.
                false,
                window,
                cx,
            );
            assert_eq!(window.focused(cx), focus);
            assert!(view.flash.is_none());
            assert!(cx.global::<Devices>().input_workers.is_empty());
        });
    });
}

#[gpui::test]
fn a_pane_the_device_no_longer_has_is_named_and_nothing_opens(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    resumed: Resume::Missing,
                    restore: None,
                    shown: None,
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.rex_pane_key(cx), None);
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(fl!("sidebar-rex-restore-missing"))
            );
        });
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    resumed: Resume::Replaced,
                    restore: None,
                    shown: None,
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.rex_pane_key(cx), None);
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(fl!("sidebar-rex-restore-replaced"))
            );
        });
    });
}
