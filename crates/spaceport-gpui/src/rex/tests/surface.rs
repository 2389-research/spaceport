// ABOUTME: Keep one device's Rex surface in the one window that draws it.
// ABOUTME: Move that window, and give the device back when its window closes.
use super::*;
use crate::i18n::fl;
use crate::rex::tests::spaces::{rex_device, workspace_sample};
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use crate::window::SpaceportWindow;
use gpui::{Context, Entity, TestAppContext};

/// A window on a live Rex device with two workspaces, drawn by whichever
/// window claims it first.
fn rex_window(window: &mut gpui::Window, cx: &mut Context<SpaceportWindow>) -> SpaceportWindow {
    let mut monitor = rex_device();
    monitor.publish(workspace_sample());
    monitor.register(cx);
    cx.set_global(crate::menu::devices::RexDevices::default());
    fixture_window(window, cx)
}

fn shows_rex(view: &Entity<SpaceportWindow>, cx: &mut gpui::VisualTestContext) -> bool {
    view.read_with(cx, |view, cx| view.rex_visible(cx))
}

fn resize(cx: &mut gpui::VisualTestContext) {
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
}

#[gpui::test]
fn a_second_window_draws_no_part_of_the_surface_the_first_one_holds(cx: &mut TestAppContext) {
    let (owner, cx) = cx.add_window_view(rex_window);
    resize(cx);
    assert!(shows_rex(&owner, cx));
    // The second window lists the same device and its workspaces, and draws
    // none of them: the surface, its panes and its keys stay in the first.
    let (other, cx) = cx.add_window_view(fixture_window);
    resize(cx);
    assert!(!shows_rex(&other, cx));
    other.read_with(cx, |view, cx| {
        assert_eq!(view.rex_space_id(cx), None);
        assert_eq!(view.rex_pane_key(cx), None);
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("-fixture"));
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("rex-pane-0").is_none());
    assert!(cx.debug_bounds("rex-row-0").is_some());
}

#[gpui::test]
fn picking_the_device_in_another_window_leaves_the_first_its_own_workspace(
    cx: &mut TestAppContext,
) {
    let (owner, cx) = cx.add_window_view(rex_window);
    resize(cx);
    assert!(
        owner.update_in(cx, |view, window, cx| view.select_rex_device_space(
            Some("-fixture"),
            "s",
            window,
            cx
        )),
        "the first window could not open the device"
    );
    let (other, cx) = cx.add_window_view(fixture_window);
    resize(cx);
    assert!(shows_rex(&owner, cx) && !shows_rex(&other, cx));
    let picked = other.update_in(cx, |view, window, cx| {
        view.select_rex_device_space(Some("-fixture"), "t", window, cx)
    });
    assert!(picked, "the second window could not open the device");
    // One device, two windows, two places: the first keeps the workspace it
    // showed instead of handing it to the window that picked next.
    assert!(shows_rex(&owner, cx) && shows_rex(&other, cx));
    owner.read_with(cx, |view, cx| assert_eq!(view.rex_space_id(cx), Some("s")));
    other.read_with(cx, |view, cx| assert_eq!(view.rex_space_id(cx), Some("t")));
}

#[gpui::test]
fn a_closed_window_gives_the_device_back_and_keeps_its_sessions(cx: &mut TestAppContext) {
    let (owner, cx) = cx.add_window_view(rex_window);
    // A second window keeps the app alive while this one closes.
    let (other, cx) = cx.add_window_view(fixture_window);
    resize(cx);
    assert!(shows_rex(&owner, cx) && !shows_rex(&other, cx));
    owner.update_in(cx, |_, window, _| window.remove_window());
    cx.run_until_parked();
    assert!(!shows_rex(&other, cx));
    cx.update(|_, cx| {
        let monitor = Monitor::current(cx);
        assert!(
            monitor.surfaces.is_empty(),
            "the closed window still holds the surface"
        );
        assert!(monitor.observation.is_some(), "the roster went with it");
        assert_eq!(monitor.session.health(), Health::Live);
        assert!(
            Monitor::find(Some("-fixture"), cx).is_some(),
            "the device left with the window"
        );
    });
    // The window that opens with nobody holding the device draws it again.
    let (reopened, cx) = cx.add_window_view(fixture_window);
    assert!(shows_rex(&reopened, cx));
}

/// A device no window draws types nothing and samples nothing for it, and a
/// window taking it back asks for both again.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_device_no_window_draws_types_and_samples_nothing(cx: &mut TestAppContext) {
    let (owner, cx) = cx.add_window_view(rex_window);
    let (other, cx) = cx.add_window_view(fixture_window);
    resize(cx);
    let key: Key = ("s".into(), "a".into());
    assert!(
        owner.update_in(cx, |view, window, cx| view.select_rex_device_pane(
            Some("-fixture"),
            &key,
            window,
            cx
        ))
    );
    cx.update(|_, cx| assert!(Monitor::current(cx).screen_target().is_some()));
    owner.update_in(cx, |_, window, _| window.remove_window());
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(Monitor::current(cx).screen_target().is_none());
        assert!(Monitor::current(cx).input_view().is_none());
        assert!(Monitor::current(cx).parked.is_empty());
    });
    assert!(!shows_rex(&other, cx));
    assert!(
        other.update_in(cx, |view, window, cx| view.select_rex_device_pane(
            Some("-fixture"),
            &key,
            window,
            cx
        )),
        "the device did not come back to a window that picked it up"
    );
    cx.update(|_, cx| assert!(Monitor::current(cx).screen_target().is_some()));
}

/// Two windows on one pane: the first types into it and the second paints the
/// same cells, so a pane two windows show is never silent and never twice owned.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_second_window_on_the_same_pane_paints_it_and_names_the_owner(cx: &mut TestAppContext) {
    let first = cx.add_window(fixture_window);
    let second = cx.add_window(fixture_window);
    cx.simulate_window_resize(first.into(), gpui::size(gpui::px(1280.), gpui::px(780.)));
    cx.simulate_window_resize(second.into(), gpui::size(gpui::px(720.), gpui::px(520.)));
    let key: Key = ("s".into(), "b".into());
    cx.update(|cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        let mut monitor = rex_device();
        let mut sample = workspace_sample();
        for pane in &mut sample.spaces[0].tabs[1].panes {
            pane.supported = true;
        }
        monitor.publish(sample);
        monitor.register(cx);
    });
    // The second window draws the pane first, and without a stream of its own.
    assert!(
        second
            .update(cx, |view, window, cx| view
                .preview_rex_pane(&key, window, cx))
            .is_ok_and(|shown| shown),
        "the second window could not show the pane"
    );
    assert!(
        first
            .update(cx, |view, window, cx| {
                assert!(view.preview_rex_pane(&key, window, cx));
                Monitor::attach_live_for(cx, view, &key);
            })
            .is_ok()
    );
    let (first_id, second_id) = (first.window_id(), second.window_id());
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(monitor.surface_holder(), Some(first_id));
        assert_eq!(
            monitor.pane_status(first_id, cx),
            fl!("sidebar-rex-input-start")
        );
        assert_eq!(
            monitor.pane_status(second_id, cx),
            fl!("sidebar-rex-input-elsewhere")
        );
    });
    // Both windows paint the pane: the one beside the owner reads its cells.
    for (handle, window) in [(first, first_id), (second, second_id)] {
        let mut window_cx = gpui::VisualTestContext::from_window(handle.into(), cx);
        window_cx.update(|window, cx| full_draw(window, cx).clear(cx));
        assert!(
            window_cx.debug_bounds("rex-pane-0").is_some(),
            "the window on {window:?} drew no pane"
        );
    }
}

/// A split tab draws each of its own panes: the second slot never paints the
/// window's selected pane because the same tab happens to hold it.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_split_tab_draws_each_of_its_panes_not_the_selected_one(cx: &mut TestAppContext) {
    let window = cx.add_window(fixture_window);
    cx.simulate_window_resize(window.into(), gpui::size(gpui::px(1280.), gpui::px(780.)));
    let key: Key = ("s".into(), "b".into());
    cx.update(|cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        let mut monitor = rex_device();
        let mut sample = workspace_sample();
        for pane in &mut sample.spaces[0].tabs[1].panes {
            pane.supported = true;
        }
        monitor.publish(sample);
        monitor.register(cx);
    });
    assert!(
        window
            .update(cx, |view, window, cx| view
                .preview_rex_pane(&key, window, cx))
            .is_ok_and(|shown| shown),
        "the window could not show the split"
    );
    // A frame for the selected pane alone, so its neighbour has none of its own.
    cx.update(|cx| {
        let monitor = Monitor::current_mut(cx);
        let revision = monitor
            .space(window.window_id())
            .map_or(0, |space| space.revision);
        let cell = spaceport_client::protocol::CellData {
            symbol: "x".into(),
            fg: 0,
            bg: 0,
            modifier: 0,
            skip: false,
            hyperlink: None,
        };
        let frame = spaceport_backend::FrameData {
            cells: vec![cell],
            width: 1,
            height: 1,
            cursor: None,
            hyperlinks: Vec::new(),
            graphics: Vec::new(),
        };
        monitor
            .screens
            .frames
            .insert(key.clone(), (revision, Arc::new(frame)));
    });
    let mut window_cx = gpui::VisualTestContext::from_window(window.into(), cx);
    window_cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(
        window_cx.debug_bounds("rex-pane-0").is_some(),
        "the window drew no split"
    );
    assert!(
        window_cx.debug_bounds("rex-pane-reason").is_some(),
        "the split's second pane painted the selected pane's cells"
    );
}
