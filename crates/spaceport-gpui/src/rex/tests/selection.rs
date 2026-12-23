// ABOUTME: Prove two windows draw two workspaces of one device, each from its own place.
// ABOUTME: Keep a frame and a saved pane with the window that picked it.
use super::*;
use crate::menu::devices::RexDevices;
use crate::rex::restore::{
    Resume, capture,
    tests::{host, roster},
};
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use crate::window::SpaceportWindow;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use spaceport_backend::FrameData;

/// The panes the two windows pick: one in each of the fixture's workspaces.
fn split() -> (Key, Key) {
    (("s".into(), "c".into()), ("t".into(), "d".into()))
}

/// A live device with both fixture workspaces, drawn by whichever window
/// claims it first. The two workspaces' sessions carry their own layout
/// revisions, so one batch cannot sample both at one revision.
fn rex_window(window: &mut gpui::Window, cx: &mut Context<SpaceportWindow>) -> SpaceportWindow {
    cx.set_global(RexDevices::default());
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some("-fixture".into());
    let mut observation = spaces::workspace_sample();
    observation.spaces[1].revision += 1;
    let Ok(pin) =
        spaceport_rex_client::control::Pin::decode(observation.roster.to_string().as_bytes())
    else {
        panic!("the fixture roster is not a verified pin")
    };
    monitor.accept_input(pin);
    let (epoch, _publish, _feed) = open::<(), ()>(DeviceKey::new("-fixture"));
    monitor.session.connect(epoch);
    monitor.publish(observation);
    monitor.register(cx);
    fixture_window(window, cx)
}

/// A frame with one row of `symbol`, so a pane drawn from it is not blank.
fn frame(symbol: &str) -> FrameData {
    let cell = spaceport_client::protocol::CellData {
        symbol: symbol.into(),
        fg: 0,
        bg: 0,
        modifier: 0,
        skip: false,
        hyperlink: None,
    };
    FrameData {
        cells: vec![cell],
        width: 1,
        height: 1,
        cursor: None,
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    }
}

/// A test context on the window at `index`, so each window is drawn and read
/// on its own: the two windows hold two different places in one roster.
fn window_cx(cx: &mut TestAppContext, index: usize) -> VisualTestContext {
    let windows = cx.windows();
    let window = VisualTestContext::from_window(windows[index], cx);
    window.run_until_parked();
    window
}

/// Two windows on one device, the first one the window that claims it.
fn rex_windows(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, Entity<SpaceportWindow>) {
    let (first, first_cx) = cx.add_window_view(rex_window);
    first_cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    let (second, second_cx) = cx.add_window_view(fixture_window);
    second_cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    (first, second)
}

/// Picks `key` in `view` without attaching a stream, as a passive selection
/// does, and says whether the roster held it.
fn pick(view: &Entity<SpaceportWindow>, key: &Key, cx: &mut VisualTestContext) -> bool {
    view.update_in(cx, |view, window, cx| {
        view.preview_rex_pane(key, window, cx)
    })
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

#[gpui::test]
fn two_windows_draw_two_workspaces_of_one_device(cx: &mut TestAppContext) {
    let (first, second) = rex_windows(cx);
    let mut first_cx = window_cx(cx, 0);
    let mut second_cx = window_cx(cx, 1);
    let (pane, other) = split();
    assert!(
        pick(&first, &pane, &mut first_cx),
        "the first window picked nothing"
    );
    assert!(
        pick(&second, &other, &mut second_cx),
        "the second window picked nothing"
    );
    first.read_with(&first_cx, |view, cx| {
        assert_eq!(view.rex_space_id(cx), Some("s"));
        assert_eq!(view.rex_pane_key(cx), Some(pane.clone()));
    });
    second.read_with(&second_cx, |view, cx| {
        assert_eq!(view.rex_space_id(cx), Some("t"));
        assert_eq!(view.rex_pane_key(cx), Some(other.clone()));
    });
    // Each window draws the split it picked: the first window's tab holds two
    // panes, and the second window's workspace one.
    draw(&mut first_cx);
    assert!(first_cx.debug_bounds("rex-pane-1").is_some());
    draw(&mut second_cx);
    assert!(second_cx.debug_bounds("rex-pane-0").is_some());
    assert!(
        second_cx.debug_bounds("rex-pane-1").is_none(),
        "the second window drew the first window's split"
    );
}

/// The samples one device exports for its windows: one entry per layout
/// revision still on screen, holding the panes drawn at it.
#[gpui::test]
fn one_device_samples_both_the_tabs_its_windows_draw(cx: &mut TestAppContext) {
    let (first, second) = rex_windows(cx);
    let mut first_cx = window_cx(cx, 0);
    let mut second_cx = window_cx(cx, 1);
    let (pane, other) = split();
    assert!(pick(&first, &pane, &mut first_cx));
    assert!(pick(&second, &other, &mut second_cx));
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        let target = monitor
            .screen_target()
            .unwrap_or_else(|| panic!("the device exports nothing for its two windows"));
        let sampled: Vec<(u64, Vec<Key>)> = target.groups().cloned().collect();
        assert_eq!(
            sampled,
            vec![
                // The first window's tab, at its own session's revision.
                (
                    monitor.space(monitor.surfaces[0].window).unwrap().revision,
                    vec![("s".into(), "b".into())]
                ),
                // The second window's workspace, at the revision its session
                // reports, which differs from the first's.
                (
                    monitor.space(monitor.surfaces[1].window).unwrap().revision,
                    vec![other.clone()]
                ),
            ]
        );
        assert_ne!(sampled[0].0, sampled[1].0, "the fixture has one revision");
    });
}

#[gpui::test]
fn a_frame_for_one_windows_pane_never_lands_in_another(cx: &mut TestAppContext) {
    let (first, second) = rex_windows(cx);
    let mut first_cx = window_cx(cx, 0);
    let mut second_cx = window_cx(cx, 1);
    let (pane, other) = split();
    // The second window picks first, so a reader that knew only one place
    // would report the first window's.
    assert!(pick(&second, &other, &mut second_cx));
    assert!(pick(&first, &pane, &mut first_cx));
    // From here both workspaces stand at one layout revision, so only the pane
    // each window draws can keep a frame out of the other.
    cx.update(|cx| Monitor::current_mut(cx).publish(spaces::workspace_sample()));
    // The export the first window's pane produced lands in the one frame store.
    cx.update(|cx| {
        let monitor = Monitor::current_mut(cx);
        let revision = monitor
            .space(monitor.surfaces[0].window)
            .map_or(0, |space| space.revision);
        monitor
            .screens
            .frames
            .insert(pane, (revision, Arc::new(frame("x"))));
    });
    draw(&mut second_cx);
    // The second window's own pane has no frame, so it says it is connecting;
    // it never paints cells another window's pane produced.
    assert!(
        second_cx.debug_bounds("rex-pane-reason").is_some(),
        "the second window painted a frame another window's pane produced"
    );
    assert!(second_cx.debug_bounds("rex-pane-1").is_none());
    second.read_with(&second_cx, |view, cx| {
        assert_eq!(view.rex_pane_key(cx), Some(other));
    });
    // The window whose pane produced it draws those cells instead.
    draw(&mut first_cx);
    assert!(first_cx.debug_bounds("rex-pane-1").is_some());
}

#[gpui::test]
fn a_quit_saves_one_windows_pane_and_reopens_it(cx: &mut TestAppContext) {
    let saved_target = host("lab", true);
    let (first, first_cx) = cx.add_window_view(|window, cx| {
        cx.set_global(RexDevices::with_hosts(vec![saved_target.clone()]));
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(roster("studio", "docs"));
        monitor.register(cx);
        fixture_window(window, cx)
    });
    first_cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    let (second, second_cx) = cx.add_window_view(fixture_window);
    second_cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    let mut first_cx = window_cx(cx, 0);
    let mut second_cx = window_cx(cx, 1);
    let keys = (("s".into(), "b".into()), ("t".into(), "c".into()));
    assert!(pick(&first, &keys.0, &mut first_cx));
    assert!(pick(&second, &keys.1, &mut second_cx));
    let record = cx.update(|cx| capture(cx));
    // One device, one saved pane: the one the window that picked last shows,
    // never a window's place folded into another's.
    assert_eq!(record.devices.len(), 1);
    assert_eq!(record.devices[0].pane, "c");
    assert_eq!(record.devices[0].workspace, "t");
    let fresh = roster("studio", "docs");
    let resumed = record.resume("lab", &fresh);
    assert_eq!(
        resumed,
        Resume::Open {
            key: keys.1.clone(),
            scroll: 0
        }
    );
    // The next launch opens that pane in the window that draws the device.
    cx.update(|cx| Monitor::current_mut(cx).publish(fresh));
    let Resume::Open { key, scroll } = resumed else {
        panic!("the recorded pane did not resolve")
    };
    first.update_in(&mut first_cx, |view, window, cx| {
        view.resume_rex_input("lab", Some(&key), window, cx);
        assert_eq!(view.rex_pane_key(cx), Some(key.clone()));
        assert_eq!(scroll, 0);
    });
}

#[gpui::test]
fn the_input_attachment_follows_the_window_that_picked_last(cx: &mut TestAppContext) {
    let (first, second) = rex_windows(cx);
    let mut first_cx = window_cx(cx, 0);
    let mut second_cx = window_cx(cx, 1);
    let first_window = first.read_with(&first_cx, |view, _| view.window_id);
    let second_window = second.read_with(&second_cx, |view, _| view.window_id);
    // Both panes take keystrokes, which is what opens an input stream.
    let (pane, other): (Key, Key) = (("s".into(), "a".into()), ("t".into(), "d".into()));
    assert!(first.update_in(&mut first_cx, |view, window, cx| {
        view.select_rex_device_pane(Some("-fixture"), &pane, window, cx)
    }));
    cx.update(|cx| assert_eq!(Monitor::current(cx).surface_holder(), Some(first_window)));
    assert!(second.update_in(&mut second_cx, |view, window, cx| {
        view.select_rex_device_pane(Some("-fixture"), &other, window, cx)
    }));
    // One device holds one attachment: it follows the window that picked last,
    // so the first window's pane no longer has a stream to type into.
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(monitor.surface_holder(), Some(second_window));
        assert_eq!(
            monitor.drawn(first_window).map(|drawn| drawn.key),
            Some(&pane)
        );
        assert_eq!(
            monitor.drawn(second_window).map(|drawn| drawn.key),
            Some(&other)
        );
    });
}

/// A second window clicking the pane it already shows takes the attachment
/// cleanly: it never focuses the one view another window's keys belong to.
#[gpui::test]
fn a_second_window_showing_the_same_pane_takes_a_live_attachment(cx: &mut TestAppContext) {
    let (first, second) = rex_windows(cx);
    let mut first_cx = window_cx(cx, 0);
    let mut second_cx = window_cx(cx, 1);
    let first_window = first.read_with(&first_cx, |view, _| view.window_id);
    let pane: Key = ("s".into(), "a".into());
    // Both windows show the same pane: the second picks it passively, the
    // first takes the attachment for it.
    assert!(pick(&second, &pane, &mut second_cx));
    assert!(first.update_in(&mut first_cx, |view, window, cx| {
        view.select_rex_device_pane(Some("-fixture"), &pane, window, cx)
    }));
    cx.update(|cx| assert_eq!(Monitor::current(cx).surface_holder(), Some(first_window)));
    // The second window clicks the pane it shows: it becomes the holder with a
    // live view rather than pointing focus at the first window's stream.
    // A live stream on the first window's pane, as a connected device holds.
    first.update_in(&mut first_cx, |view, _window, cx| {
        Monitor::attach_live_for(cx, view, &pane);
    });
    cx.update(|cx| assert!(Monitor::current(cx).input_view().is_some()));
    // The second window clicks the pane it shows: the first window's live
    // stream is parked, never released, and the click never focuses it.
    assert!(second.update_in(&mut second_cx, |view, window, cx| {
        view.select_rex_device_pane(Some("-fixture"), &pane, window, cx)
    }));
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(
            monitor.parked.len(),
            1,
            "the click released the first window's live stream"
        );
        assert_eq!(
            monitor.drawn(first_window).map(|drawn| drawn.key),
            Some(&pane)
        );
    });
}

/// Closing one of two windows leaves the other drawing the device, and gives
/// the stream back when the closing window was the one holding it.
#[gpui::test]
fn closing_one_of_two_windows_leaves_the_other_drawing(cx: &mut TestAppContext) {
    let (first, second) = rex_windows(cx);
    let mut first_cx = window_cx(cx, 0);
    let mut second_cx = window_cx(cx, 1);
    let first_window = first.read_with(&first_cx, |view, _| view.window_id);
    let second_window = second.read_with(&second_cx, |view, _| view.window_id);
    let pane: Key = ("s".into(), "a".into());
    let other: Key = ("t".into(), "d".into());
    // A passive pick parks an attachment, so the second window picks first
    // and the first window takes the one stream afterwards.
    assert!(pick(&second, &other, &mut second_cx));
    assert!(first.update_in(&mut first_cx, |view, window, cx| {
        view.select_rex_device_pane(Some("-fixture"), &pane, window, cx)
    }));
    cx.update(|cx| assert_eq!(Monitor::current(cx).surface_holder(), Some(first_window)));
    cx.update(|cx| Monitor::current_mut(cx).release_window(first_window));
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert!(
            !monitor.shows(first_window),
            "the closed window still draws the device"
        );
        assert!(
            monitor.shows(second_window),
            "the open window stopped drawing the device"
        );
        assert_eq!(
            monitor.drawn(second_window).map(|drawn| drawn.key),
            Some(&other)
        );
        assert_eq!(
            monitor.surface_holder(),
            None,
            "the closed window kept the attachment"
        );
    });
    draw(&mut second_cx);
    assert!(second_cx.debug_bounds("rex-pane-0").is_some());
}
