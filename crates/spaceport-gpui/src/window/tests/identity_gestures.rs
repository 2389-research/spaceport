// ABOUTME: Pins B4's gestures in a window: the click that folds, Peek, the reveal, the tooltip, T06, T10.
// ABOUTME: The gestures themselves, and their clocks, are pinned in identity/tests/gesture.rs.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::controls::Command;
use crate::identity::display::Density;
use crate::identity::gesture::{DWELL, REVEAL};
use crate::sidebar::layout_tests::{fixture_window, full_draw, snapshot};
use crate::window::MockPeer;
use gpui::{
    Entity, KeyUpEvent, Modifiers, MouseButton, PlatformInput, TestAppContext, VisualTestContext,
    point, px, size,
};
use spaceport_client::protocol::{
    ClientMessage, ClientPaneInputEvent, ClientShellSnapshot, FrameData, PaneSurfaceFrame,
    PaneSurfacePane, SurfaceRect,
};
use std::sync::Arc;
use std::time::Duration;

/// A window drawing one focused agent pane filling a `cols` × `rows` frame, with
/// the identity switch as `enabled` says.
fn window(
    enabled: bool,
    cols: u16,
    rows: u16,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        let mut shown = snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some("p0".into());
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(&shown, cols, rows)));
        view.config.session_identity.enabled = enabled;
        view.live.supports_copy_search = true;
        view.active = true;
        view
    });
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    cx.simulate_resize(size(px(1_200.), px(720.)));
    draw(cx);
    (view, cx)
}

/// The frame one focused Herdr 1 agent pane fills.
fn surface(snapshot: &ClientShellSnapshot, cols: u16, rows: u16) -> PaneSurfaceFrame {
    let rect = SurfaceRect {
        x: 0,
        y: 0,
        width: cols,
        height: rows,
    };
    PaneSurfaceFrame {
        boot_id: snapshot.boot_id.clone(),
        projection_revision: snapshot.revision,
        surface_revision: 1,
        frame: FrameData {
            width: cols,
            height: rows,
            cells: Vec::new(),
            cursor: None,
            hyperlinks: Vec::new(),
            graphics: Vec::new(),
        },
        panes: vec![PaneSurfacePane {
            pane_id: "p0".into(),
            content_revision: 1,
            rect,
            inner_rect: rect,
            scrollbar_rect: None,
            scroll: None,
            focused: true,
            mouse_reporting: false,
            sgr_pixel_mouse: false,
            alternate_screen_active: false,
            pixel_width: 0,
            pixel_height: 0,
        }],
        splits: Vec::new(),
        popup: None,
        graphics: Default::default(),
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// Runs one command and draws what it changed.
fn run(view: &Entity<SpaceportWindow>, command: Command, cx: &mut VisualTestContext) {
    cx.update(|window, cx| view.update(cx, |view, cx| view.command(command, window, cx)));
    draw(cx);
}

/// The middle of the badge's plate, where a pointer lands on it.
fn plate(cx: &mut VisualTestContext) -> gpui::Point<gpui::Pixels> {
    cx.debug_bounds("identity-badge")
        .expect("the badge is drawn")
        .center()
}

/// A click on the badge's plate: down and up in the same visible shape, drawn
/// twice so that what the click set is on the frame, as the next tick puts it.
fn click_badge(cx: &mut VisualTestContext) {
    let at = plate(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    draw(cx);
}

/// Peek ends where a held key ends: on the release the window sees.
fn release_key(cx: &mut VisualTestContext) {
    release(cx, "x");
}

/// Releases `chord`, as the platform sends a key up.
fn release(cx: &mut VisualTestContext, chord: &str) {
    let keystroke = spaceport_keymap::parse_keystroke(chord).expect("a keystroke");
    cx.update(|window, cx| {
        let _ = window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
    });
    draw(cx);
}

/// The motion clock moved on by `step`, as a later frame of the window reads it.
fn advance(view: &Entity<SpaceportWindow>, step: Duration, cx: &mut VisualTestContext) {
    let now = view.read_with(cx, |view, _| view.identity_now()) + step;
    advance_to(view, now, cx);
}

/// Moves the motion clock to `at`, as a later frame of the window reads it.
fn advance_to(view: &Entity<SpaceportWindow>, at: std::time::Instant, cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        view.update(cx, |view, _| view.identity_advance_to(at));
    });
    draw(cx);
}

#[gpui::test]
fn a_click_on_the_badge_folds_it_and_a_second_click_unfolds_it(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    assert!(cx.debug_bounds("identity-full").is_some());
    click_badge(cx);
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "the click folds the plate to the tab"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.identity_size()),
        Some(Density::Tab)
    );
    click_badge(cx);
    assert!(
        cx.debug_bounds("identity-full").is_some(),
        "a second click asks for the plate again"
    );
}

#[gpui::test]
fn a_press_that_leaves_the_badge_or_another_button_activates_nothing(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    let at = plate(cx);
    // Press on the plate and release far inside the cells: a drag, not a click.
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    let away = view.read_with(cx, |view, _| view.bounds.center());
    cx.simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(away, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(
        cx.debug_bounds("identity-full").is_some(),
        "a drag past the slop cancels the activation"
    );
    // A secondary press is ignored as well: the badge takes no press of its own
    // from it, and folds nothing.
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    assert!(
        !view.read_with(cx, |view, _| view.identity_covered()),
        "a secondary press is not the badge's"
    );
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
}

#[gpui::test]
fn peek_takes_the_badges_pixels_and_hit_testing_until_the_key_comes_up(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    let at = plate(cx);
    run(&view, Command::PeekSessionIdentity, cx);
    assert!(
        cx.debug_bounds("identity-badge").is_none(),
        "a peek hides the plate, and the tooltip with it"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_hit(at).is_none()),
        "a peek hides the hit testing too"
    );
    release_key(cx);
    assert!(
        cx.debug_bounds("identity-full").is_some(),
        "the release brings the plate back"
    );
}

#[gpui::test]
fn a_bound_peek_hold_ends_only_on_its_own_keys_release(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    cx.update(|_, cx| {
        cx.bind_keys([gpui::KeyBinding::new(
            "ctrl-alt-p",
            crate::RunCommand {
                command: Command::PeekSessionIdentity,
            },
            None,
        )]);
    });
    cx.simulate_keystrokes("ctrl-alt-p");
    draw(cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_peeking()),
        "the bound chord did not hold Peek"
    );
    assert!(cx.debug_bounds("identity-badge").is_none());
    // Another key's release leaves the hold standing.
    release_key(cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_peeking()),
        "an unrelated key-up ended the hold"
    );
    assert!(cx.debug_bounds("identity-badge").is_none());
    // The chord's own key ending ends it.
    release(cx, "ctrl-alt-p");
    assert!(!view.read_with(cx, |view, _| view.identity_peeking()));
    assert!(cx.debug_bounds("identity-full").is_some());
}

#[gpui::test]
fn a_peek_ends_when_the_corner_loses_its_destination(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    run(&view, Command::PeekSessionIdentity, cx);
    assert!(view.read_with(cx, |view, _| view.identity_peeking()));
    // The focused pane goes away (no agent holds the corner): the hold stands
    // down instead of surviving the trip and resuming when the pane returns.
    view.update(cx, |view, _| {
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        snapshot.focused_pane_id = None;
    });
    draw(cx);
    assert!(
        !view.read_with(cx, |view, _| view.identity_peeking()),
        "peek outlived its destination"
    );
    // Returning to the agent's pane does not bring the old hold back.
    view.update(cx, |view, _| {
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        snapshot.focused_pane_id = Some("p0".into());
    });
    draw(cx);
    assert!(!view.read_with(cx, |view, _| view.identity_peeking()));
    assert!(cx.debug_bounds("identity-full").is_some());
}

#[gpui::test]
fn hide_show_and_the_timed_reveal_cover_and_uncover_this_window(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    assert!(cx.debug_bounds("identity-badge").is_some());
    // Hide is the palette's, and it keeps the size the reader asked for.
    run(&view, Command::HideSessionIdentity, cx);
    assert!(cx.debug_bounds("identity-badge").is_none());
    run(&view, Command::ShowSessionIdentity, cx);
    assert!(cx.debug_bounds("identity-badge").is_some());
    // Reveal Covered Text takes it away for five seconds and puts it back on
    // the motion clock, with no click and no key. The clock is pinned ahead of
    // the real one so only injected time measures the boundary.
    let started = view.read_with(cx, |view, _| view.identity_now()) + Duration::from_secs(60);
    advance_to(&view, started, cx);
    run(&view, Command::RevealCoveredText, cx);
    assert!(
        cx.debug_bounds("identity-badge").is_none(),
        "a reveal uncovers the text the badge covers"
    );
    advance_to(&view, started + REVEAL - Duration::from_millis(1), cx);
    assert!(
        cx.debug_bounds("identity-badge").is_none(),
        "still covering"
    );
    advance_to(&view, started + REVEAL, cx);
    assert!(
        cx.debug_bounds("identity-badge").is_some(),
        "the reveal ends on its own fifth second"
    );
}

#[gpui::test]
fn the_tooltip_names_the_identity_after_its_dwell_and_escape_dismisses_it(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    let at = plate(cx);
    cx.simulate_mouse_move(at, None::<MouseButton>, Modifiers::default());
    draw(cx);
    assert!(
        cx.debug_bounds("identity-tooltip").is_none(),
        "nothing is said before the pointer has rested"
    );
    advance(&view, DWELL, cx);
    let tip = cx
        .debug_bounds("identity-tooltip")
        .expect("the one tooltip is drawn after its dwell");
    // It stands beside the plate it describes, inside the cells.
    let badge = cx.debug_bounds("identity-badge").expect("the plate");
    assert!(tip.top() >= badge.bottom() || tip.bottom() <= badge.top());
    for line in ["identity-tip-line-0", "identity-tip-line-1"] {
        assert!(cx.debug_bounds(line).is_some(), "{line}");
    }
    // Escape dismisses it, and it does not come back while the pointer stays.
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(cx.debug_bounds("identity-tooltip").is_none());
    advance(&view, DWELL, cx);
    assert!(
        cx.debug_bounds("identity-tooltip").is_none(),
        "a dismissed tooltip waits for the pointer to leave and return"
    );
}

#[gpui::test]
fn a_resize_while_the_badge_is_pressed_cancels_its_click(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    let at = plate(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    // The pane shrinks under the press: the plate folds to the tab and the
    // shape the press was made on is gone.
    view.update(cx, |view, _| {
        let surface = Arc::make_mut(view.live.surface.as_mut().unwrap());
        surface.frame.width = 30;
        surface.frame.height = 8;
        let rect = SurfaceRect {
            x: 0,
            y: 0,
            width: 30,
            height: 8,
        };
        surface.panes[0].rect = rect;
        surface.panes[0].inner_rect = rect;
    });
    draw(cx);
    // The release lands where the plate was, not on the shape that replaced it.
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_eq!(
        view.read_with(cx, |view, _| view.identity_size()),
        None,
        "a release on a shape that replaced the press asks for nothing"
    );
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "the shrink folded the badge to the tab"
    );
}

#[gpui::test]
fn escape_closes_find_before_it_dismisses_a_due_tooltip(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    let at = plate(cx);
    cx.simulate_mouse_move(at, None::<MouseButton>, Modifiers::default());
    advance(&view, DWELL, cx);
    assert!(cx.debug_bounds("identity-tooltip").is_some());
    // The find bar opens over the corner: the tooltip is not the top surface.
    run(&view, Command::Find, cx);
    assert!(view.read_with(cx, |view, _| view.find.is_some()));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(
        view.read_with(cx, |view, _| view.find.is_none()),
        "the badge's Escape ate the find bar's dismissal"
    );
    // With the corner free again, Escape dismisses the tooltip it was due.
    draw(cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    draw(cx);
    assert!(cx.debug_bounds("identity-tooltip").is_none());
}

#[gpui::test]
fn the_tooltip_stays_inside_a_narrow_cells_box(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 30, 8, cx);
    // A terminal cells box narrower than the tooltip's preferred width: the box
    // shrinks to fit instead of spilling past its right edge.
    cx.simulate_resize(size(px(420.), px(360.)));
    draw(cx);
    let at = plate(cx);
    cx.simulate_mouse_move(at, None::<MouseButton>, Modifiers::default());
    advance(&view, DWELL, cx);
    let tip = cx
        .debug_bounds("identity-tooltip")
        .expect("the one tooltip is drawn after its dwell");
    let bounds = view.read_with(cx, |view, _| view.bounds);
    assert!(
        tip.left() >= bounds.origin.x && tip.right() <= bounds.origin.x + bounds.size.width,
        "the tooltip left its cells box: tip {tip:?}, cells {bounds:?}"
    );
}

#[gpui::test]
fn a_selection_drag_through_the_badge_hides_it_and_a_press_under_it_peeks_first(
    cx: &mut TestAppContext,
) {
    let (view, cx) = window(true, 100, 30, cx);
    let at = plate(cx);
    // A drag that starts outside the plate keeps selecting through it: the
    // badge is not on the frame while the drag is in flight.
    let origin = view.read_with(cx, |view, _| view.bounds.origin);
    cx.simulate_mouse_down(
        origin + point(px(40.), px(40.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(
        cx.debug_bounds("identity-badge").is_none(),
        "a selection drag through the badge hides it for the duration"
    );
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(
        view.read_with(cx, |view, _| view.selection_retained()),
        "the drag still selected the text under the badge"
    );
    // A press that starts under the badge invokes Peek first: the plate goes as
    // it is pressed, and the release inside it folds it.
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(cx.debug_bounds("identity-badge").is_none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "the release inside the same shape folds it"
    );
}

#[gpui::test]
fn an_expansion_a_small_pane_cannot_hold_keeps_the_tab_and_explains_it(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 30, 8, cx);
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "the pane folds it"
    );
    click_badge(cx);
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "the pane keeps the compact tab it has room for"
    );
    assert!(
        view.read_with(cx, |view, _| view.flash.is_some()),
        "the window says the pane must grow (IN-02)"
    );
    // The request is kept, so a second activation cancels it rather than
    // asking for the plate a third time.
    click_badge(cx);
    assert_eq!(
        view.read_with(cx, |view, _| view.identity_size()),
        None,
        "the second activation cancels the request it made"
    );
}

#[gpui::test]
fn the_menu_find_and_the_recovery_ui_work_while_the_badge_is_in_hand(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    // The pointer is on the badge and its tooltip is up.
    let at = plate(cx);
    cx.simulate_mouse_move(at, None::<MouseButton>, Modifiers::default());
    advance(&view, DWELL, cx);
    assert!(cx.debug_bounds("identity-tooltip").is_some());
    // The command palette opens over it, and a dialog stands the badge's
    // gestures down as it does.
    run(&view, Command::PeekSessionIdentity, cx);
    run(&view, Command::Palette, cx);
    assert_eq!(
        view.read_with(cx, |view, _| view.menu.page),
        Some(crate::menu::Page::Palette)
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_peeking()),
        "a dialog stands a hold down"
    );
    cx.update(|window, cx| view.update(cx, |view, cx| view.dismiss_menu(window, cx)));
    draw(cx);
    // Find opens too, and the badge comes back when its bar closes.
    run(&view, Command::Find, cx);
    assert!(view.read_with(cx, |view, _| view.find.is_some()));
    run(&view, Command::Find, cx);
    assert!(
        cx.debug_bounds("identity-badge").is_some(),
        "the badge comes back when the bar closes"
    );
    // And the recovery UI still draws over everything the badge would claim.
    view.update(cx, |view, _| {
        view.endpoints[0].never_connect();
        view.endpoints[0].lose_connection_for_test("connection lost");
    });
    cx.run_until_parked();
    draw(cx);
    assert!(
        cx.debug_bounds("reconnecting").is_some(),
        "the recovery card is drawn while the badge has a plate"
    );
}

#[gpui::test]
fn nothing_the_reader_does_to_the_badge_writes_a_preference(cx: &mut TestAppContext) {
    spaceport_client::isolate_config_home_for_tests();
    let dir = tempfile::tempdir().expect("a scratch directory");
    let path = dir.path().join("config.local.toml");
    let (view, cx) = window(true, 100, 30, cx);
    view.update(cx, |view, _| view.preference_overrides = Some(path.clone()));
    let before = view.read_with(cx, |view, _| view.config.session_identity);
    click_badge(cx);
    run(&view, Command::PeekSessionIdentity, cx);
    release_key(cx);
    run(&view, Command::HideSessionIdentity, cx);
    run(&view, Command::ShowSessionIdentity, cx);
    run(&view, Command::RevealCoveredText, cx);
    run(&view, Command::ToggleZenMode, cx);
    run(&view, Command::ToggleZenMode, cx);
    advance(&view, REVEAL, cx);
    assert_eq!(
        view.read_with(cx, |view, _| view.config.session_identity),
        before,
        "a fold, Peek, Hide, the reveal and Zen write nothing (PF-02)"
    );
    assert!(
        !path.exists(),
        "and dispatch no save to the preference file"
    );
}

/// What one pass of typing handed the pane, and the geometry it typed into.
struct Typed {
    /// Whether the badge was drawn while the keys were typed.
    badged: bool,
    /// Every input the pane received, in order.
    events: Vec<ClientPaneInputEvent>,
    /// The cell the window measured, the row it lays out, and the frame size.
    geometry: (f32, f32, u16, u16),
}

/// Types into a real pane over a mock daemon, with the identity switch as
/// `enabled` says, and reports what the pane was handed.
fn typed(enabled: bool, cx: &mut TestAppContext) -> Typed {
    let mut peer = MockPeer::new();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        peer.prepare(&mut view, cx);
        view.config.session_identity.enabled = enabled;
        view.live.supports_copy_search = true;
        view.active = true;
        view
    });
    // The terminal takes the keyboard, and its frame is the size the window
    // asked for, so typing reaches a pane at all.
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    draw(cx);
    view.update(cx, |view, _| {
        let size = view.options.surface_size;
        let surface = Arc::make_mut(view.live.surface.as_mut().unwrap());
        surface.frame.width = size.cols;
        surface.frame.height = size.rows;
        let rect = SurfaceRect {
            x: 0,
            y: 0,
            width: size.cols,
            height: size.rows,
        };
        surface.panes[0].rect = rect;
        surface.panes[0].inner_rect = rect;
    });
    draw(cx);
    view.read_with(cx, |view, _| assert!(view.input_ready()));
    let badged = cx.debug_bounds("identity-badge").is_some();
    // H, M and the digits are text; the arrows are keys; and a composition
    // arrives as the text its input method commits.
    let mut events = Vec::new();
    for letter in ["h", "m", "1", "9", "こ"] {
        cx.simulate_input(letter);
        events.extend(next_input(&mut peer));
    }
    for arrow in ["left", "right", "up", "down"] {
        cx.simulate_keystrokes(arrow);
        events.extend(next_input(&mut peer));
    }
    let geometry = view.read_with(cx, |view, _| {
        let frame = view.options.surface_size;
        (
            view.cell_width,
            view.config.terminal.line_height(),
            frame.cols,
            frame.rows,
        )
    });
    Typed {
        badged,
        events,
        geometry,
    }
}

/// The next input the pane receives, skipping the traffic a drawn window sends
/// on its own.
fn next_input(peer: &mut MockPeer) -> Vec<ClientPaneInputEvent> {
    loop {
        if let ClientMessage::ClientShellPaneInput { events, .. } = peer.receive() {
            return events;
        }
    }
}

#[gpui::test]
fn typing_reaches_the_pane_unchanged_while_the_badge_is_drawn(cx: &mut TestAppContext) {
    let plain = typed(false, cx);
    let with = typed(true, cx);
    assert!(with.badged, "the second pass drew the badge it is about");
    assert!(
        !with.events.is_empty() && !plain.events.is_empty(),
        "the pane was typing in both passes"
    );
    assert_eq!(
        with.events, plain.events,
        "every character, digit and arrow reaches the pane as it does without a badge (T06)"
    );
    assert_eq!(
        with.geometry, plain.geometry,
        "the badge changes no cell, no row height and no frame (T06)"
    );
}

#[gpui::test]
fn peek_a_selection_and_a_badge_click_leak_no_press_byte_or_clipboard(cx: &mut TestAppContext) {
    let mut peer = MockPeer::new();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        peer.prepare(&mut view, cx);
        view.config.session_identity.enabled = true;
        view.active = true;
        view
    });
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    draw(cx);
    view.update(cx, |view, _| {
        let size = view.options.surface_size;
        let surface = Arc::make_mut(view.live.surface.as_mut().unwrap());
        surface.frame.width = size.cols;
        surface.frame.height = size.rows;
        let rect = SurfaceRect {
            x: 0,
            y: 0,
            width: size.cols,
            height: size.rows,
        };
        surface.panes[0].rect = rect;
        surface.panes[0].inner_rect = rect;
    });
    draw(cx);
    let at = cx
        .debug_bounds("identity-badge")
        .expect("the badge hangs over the focused pane")
        .center();
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into())));
    // A click on the plate, a Peek held and released, and a selection drag that
    // starts outside and passes through it.
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    run(&view, Command::PeekSessionIdentity, cx);
    release_key(cx);
    // The pane reports the mouse above, so a press under the badge would reach
    // the app: the badge click and Peek left it hearing nothing. Turning
    // reporting off here makes the next drag a text selection, which still
    // sends the pane no press while it passes through the badge.
    view.update(cx, |view, _| {
        let surface = Arc::make_mut(view.live.surface.as_mut().unwrap());
        surface.panes[0].mouse_reporting = false;
    });
    let origin = view.read_with(cx, |view, _| view.bounds.origin);
    cx.simulate_mouse_down(
        origin + point(px(30.), px(30.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    // The next thing the pane hears is the letter typed after all of it: no
    // press, no release and no byte went out for the badge (T06).
    cx.simulate_input("h");
    assert_eq!(
        next_input(&mut peer),
        [ClientPaneInputEvent::TextCommit("h".into())]
    );
    assert_eq!(
        cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text())),
        Some("before".into()),
        "the badge wrote nothing to the clipboard"
    );
}

#[gpui::test]
fn the_badge_never_takes_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = window(true, 100, 30, cx);
    let focused =
        |cx: &mut VisualTestContext| cx.update(|window, cx| view.read(cx).focus.is_focused(window));
    let before = focused(cx);
    click_badge(cx);
    run(&view, Command::PeekSessionIdentity, cx);
    release_key(cx);
    run(&view, Command::RevealCoveredText, cx);
    advance(&view, REVEAL, cx);
    assert_eq!(focused(cx), before, "the badge is never a focus target");
}
