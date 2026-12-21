// ABOUTME: Drives the Briefing surface's row and detail terminal shortcut.
// ABOUTME: Pins the exact pane, duplicate names, refusals and one navigation.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::roster_list::{Harness, press, row_key, two_agents};
use super::surface::{
    DRAWN_AFTER_MS, draw as draw_surface, open_surface, open_two_mira_surface, selected,
    surface_snapshot, unread, window_with,
};
use super::*;
use crate::{NavigationTarget, briefing::keys::OPEN_TERMINAL};
use gpui::{KeyDownEvent, Keystroke, PlatformInput, TestAppContext, VisualTestContext, px, size};
use spaceport_client::protocol::AgentStatus as Status;
use spaceport_settings::AgentEntry;
use std::sync::Arc;

#[gpui::test]
fn a_held_or_modified_key_never_uses_the_focused_row(cx: &mut TestAppContext) {
    let roster = two_agents();
    let first_key = key_of(&roster, "w1:p1");
    let (view, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(360.)));
    cx.update(|window, _| window.activate_window());
    draw(cx);
    draw(cx);
    cx.update(|window, cx| {
        window.blur(cx);
        window.focus_next(cx);
    });
    draw(cx);

    // A held key is the platform repeating a press the person is still on. It
    // belongs to the row, so nothing above the rows sees it, but it selects
    // nothing while the press it repeats has already been answered.
    for event in [row_key("enter", true), row_key("space", true)] {
        let result = press(cx, event);
        assert!(
            !result.propagate,
            "a repeated press is still the focused row's key"
        );
        assert!(
            view.read_with(cx, |harness, _| harness.chosen.is_empty()),
            "a repeated press selects nothing"
        );
    }
    // A chord is another command's key, so the row neither uses the session nor
    // takes that command's key or the platform's default away from it.
    for event in [row_key("shift-enter", false), row_key("alt-space", false)] {
        let result = press(cx, event);
        assert!(
            view.read_with(cx, |harness, _| harness.chosen.is_empty()),
            "a modified key never uses the row"
        );
        assert!(
            result.propagate,
            "a chord still reaches the command it belongs to"
        );
        assert!(
            !result.default_prevented,
            "a chord keeps the platform default it was pressed for"
        );
    }
    // The same row, on a fresh plain press of either of its keys, is used, and
    // the platform's default for that key is prevented.
    let result = press(cx, row_key("enter", false));
    assert!(
        result.default_prevented,
        "a row that uses Enter prevents the platform default"
    );
    assert!(!result.propagate, "a used row consumes the key");
    let result = press(cx, row_key("space", false));
    assert!(
        result.default_prevented,
        "a row that uses Space prevents the platform default"
    );
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [first_key.clone(), first_key],
        "both fresh presses select the same row until focus moves"
    );
}

#[gpui::test]
fn the_open_terminal_chord_hands_the_focused_row_to_its_terminal_action(cx: &mut TestAppContext) {
    let roster = two_agents();
    let first_key = key_of(&roster, "w1:p1");
    let (view, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(360.)));
    cx.update(|window, _| window.activate_window());
    draw(cx);
    draw(cx);
    cx.update(|window, cx| {
        window.blur(cx);
        window.focus_next(cx);
    });
    draw(cx);

    // The chord opens the focused row's terminal, so the row hands its own
    // session to that action and nothing to the choice action.
    let result = press(cx, row_key(OPEN_TERMINAL, false));
    assert!(!result.propagate, "the row keeps its open-terminal chord");
    assert!(
        result.default_prevented,
        "the row prevents the chord's platform default"
    );
    let opened = view.read_with(cx, |harness, _| harness.terminal.clone());
    assert_eq!(
        opened,
        vec![first_key.clone()],
        "the focused row hands its own stable key to the terminal action"
    );
    assert!(
        view.read_with(cx, |harness, _| harness.chosen.is_empty()),
        "the open-terminal chord does not also choose the row"
    );
    // A held chord is the platform repeating a press already answered: it stays
    // the row's key and opens nothing.
    let held = press(cx, row_key(OPEN_TERMINAL, true));
    assert!(!held.propagate);
    assert!(
        view.read_with(cx, |harness, _| harness.terminal.len() == 1),
        "a repeated chord opens nothing"
    );
    // Enter alone still chooses the row, and other chords are still another
    // command's key.
    let other_primary = if crate::controls::CTRL_SHORTCUTS {
        "cmd-enter"
    } else {
        "ctrl-enter"
    };
    for source in ["shift-enter", "alt-enter", other_primary] {
        let result = press(cx, row_key(source, false));
        assert!(
            result.propagate,
            "a chord that is not the open-terminal one reaches its command: {source}"
        );
    }
    let result = press(cx, row_key("enter", false));
    assert!(!result.propagate, "Enter still uses the focused row");
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [first_key],
        "Enter chooses the row and opens nothing"
    );
    assert_eq!(
        view.read_with(cx, |harness, _| harness.terminal.len()),
        1,
        "only the open-terminal chord reaches the terminal action"
    );
}

#[gpui::test]
fn the_row_shortcut_opens_the_focused_duplicate_names_own_pane(cx: &mut TestAppContext) {
    let (view, cx) = open_two_mira_surface(cx);
    let (generation, snapshot, endpoints) = view.read_with(cx, |view, _| {
        (
            view.endpoints[0].briefing_attachment().generation(),
            view.live.snapshot.clone(),
            view.endpoints.len(),
        )
    });
    // The surface holds the keyboard on its own body. Tab walks its controls,
    // then its rows: Terminal, Mark reviewed, Back to terminal, the first Mira
    // and the second Mira. Five tabs put the keyboard on the second Mira
    // without choosing it.
    for _ in 0..5 {
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
    }
    draw_surface(cx);
    let tree = drawn_tree(cx);
    let working = spoken("Mira", &fl!("briefing-attention-working"), DRAWN_AFTER_MS);
    let waiting = spoken("Mira", &fl!("briefing-attention-waiting"), DRAWN_AFTER_MS);
    assert!(selected(&tree, &working), "the first Mira is still chosen");
    assert!(
        !selected(&tree, &waiting),
        "the second Mira has the keyboard but is not chosen"
    );

    cx.simulate_keystrokes(OPEN_TERMINAL);
    cx.run_until_parked();
    draw_surface(cx);

    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into())),
            "the focused row's shortcut opens its own pane, not the chosen neighbour's"
        );
        assert!(
            view.briefing_surface.is_none(),
            "opening the terminal returns the body to the terminal"
        );
        assert_eq!(
            view.endpoints.len(),
            endpoints,
            "no second endpoint or connection is made"
        );
        assert_eq!(
            view.endpoints[0].briefing_attachment().generation(),
            generation,
            "opening an existing pane keeps the connection it was read on"
        );
        assert!(Arc::ptr_eq(
            &view.live.snapshot.clone().expect("the reading"),
            &snapshot.clone().expect("the reading")
        ));
    });
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (1, 1),
        "the shortcut moves no review marker"
    );
}

#[gpui::test]
fn the_detail_shortcut_opens_the_chosen_rows_exact_pane(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[
        ("p0", "Mira", Status::Working, 4),
        ("p1", "Mira", Status::Blocked, 11),
    ]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p1", cx);
    draw_surface(cx);
    draw_surface(cx);
    let tree = drawn_tree(cx);
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-waiting")
        ),
    );
    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "the chosen row's detail is on display"
    );
    let (generation, snapshot, endpoints) = view.read_with(cx, |view, _| {
        (
            view.endpoints[0].briefing_attachment().generation(),
            view.live.snapshot.clone(),
            view.endpoints.len(),
        )
    });

    // Nothing has moved while the detail was read; one chord opens its pane.
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
    });
    cx.simulate_keystrokes(OPEN_TERMINAL);
    cx.run_until_parked();
    draw_surface(cx);

    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into())),
            "the detail's shortcut opens the chosen row's exact pane"
        );
        assert!(
            view.briefing_surface.is_none(),
            "the terminal is the existing pane, not a preview or overlay"
        );
        assert_eq!(
            view.endpoints.len(),
            endpoints,
            "no second connection is made"
        );
        assert_eq!(
            view.endpoints[0].briefing_attachment().generation(),
            generation
        );
        assert!(Arc::ptr_eq(
            &view.live.snapshot.clone().expect("the reading"),
            &snapshot.clone().expect("the reading")
        ));
    });
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (1, 1),
        "the detail shortcut marks nothing reviewed"
    );
}

#[gpui::test]
fn the_chord_opens_the_chosen_terminal_from_a_header_control(cx: &mut TestAppContext) {
    let (view, cx) = open_two_mira_surface(cx);
    // One Tab puts the keyboard on the Terminal control. The chord still opens
    // the chosen row's exact pane once, through the surface's own key handler.
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    draw_surface(cx);
    cx.simulate_keystrokes(OPEN_TERMINAL);
    cx.run_until_parked();
    draw_surface(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p0".into())),
            "the chord reaches the chosen row's exact pane from a control"
        );
        assert!(view.briefing_surface.is_none());
    });
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (1, 1),
        "the control's chord marks nothing reviewed"
    );
}

#[gpui::test]
fn the_shortcut_stays_in_briefing_and_explains_a_missing_or_unverified_pane(
    cx: &mut TestAppContext,
) {
    // A reading with no snapshot to verify the pane against: the shortcut
    // refuses and the surface stays open with its words.
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    view.update(cx, |view, _| {
        view.endpoints[0].live_mut().snapshot = None;
    });
    draw_surface(cx);
    draw_surface(cx);
    cx.simulate_keystrokes(OPEN_TERMINAL);
    cx.run_until_parked();
    draw_surface(cx);
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-open-unverified"));
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "an unverified pane opens no terminal"
        );
        assert!(
            view.briefing_surface.is_some(),
            "the refusal leaves the surface in hand"
        );
    });

    // A daemon restart leaves the chosen key naming no row of this reading: the
    // shortcut opens nothing, says so, and stays in Briefing.
    let before = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, before, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);
    let mut after = surface_snapshot(&[("p0", "Mira", Status::Idle, 1)]);
    after.boot_id = "boot-v2".into();
    after.revision = 1;
    view.update(cx, |view, cx| {
        let observed = view.endpoints[0]
            .read_snapshot_for_test(after.clone())
            .expect("the restarted daemon's reading");
        view.set_briefing_clock_for_test(observed + DRAWN_AFTER_MS);
        view.live.snapshot = Some(Arc::new(after));
        cx.notify();
    });
    draw_surface(cx);
    draw_surface(cx);
    cx.simulate_keystrokes(OPEN_TERMINAL);
    cx.run_until_parked();
    draw_surface(cx);
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-open-unlisted"));
    named(&tree, &fl!("briefing-chosen-missing"));
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "a stale selection opens no substitute pane"
        );
        assert!(
            view.briefing_surface.is_some(),
            "the stale selection stays in Briefing"
        );
    });
}

/// The key-down result the open-terminal chord leaves on the surface.
fn press_chord(cx: &mut VisualTestContext) -> gpui::DispatchEventResult {
    let keystroke = Keystroke::parse(OPEN_TERMINAL)
        .unwrap_or_else(|error| panic!("{OPEN_TERMINAL} is a keystroke: {error}"));
    let event = KeyDownEvent {
        keystroke,
        is_held: false,
        prefer_character_input: false,
    };
    cx.update(|window, cx| window.dispatch_event(PlatformInput::KeyDown(event), cx))
}

#[gpui::test]
fn the_chord_falls_through_when_the_surface_has_no_chosen_row(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    // The visit names a pane this reading does not list, so the surface opens
    // with no chosen row and offers no Terminal target.
    open_surface(&view, "p9", cx);
    draw_surface(cx);
    draw_surface(cx);
    assert!(
        view.read_with(cx, |view, _| view.briefing_surface.is_some()),
        "the surface opens even when its seed names no row"
    );
    assert!(
        cx.debug_bounds("briefing-terminal").is_none(),
        "no chosen row draws no Terminal target"
    );

    let result = press_chord(cx);
    cx.run_until_parked();
    draw_surface(cx);
    assert!(
        result.propagate,
        "a chord with no chosen row is not the surface's own key"
    );
    assert!(
        !result.default_prevented,
        "a chord with no chosen row keeps the platform default it was pressed for"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "no chosen row opens no terminal"
        );
        assert!(
            view.briefing_surface.is_some(),
            "the surface stays open with no chosen row"
        );
    });
    assert!(
        cx.debug_bounds("briefing-surface-notice").is_none(),
        "the chord states no refusal for a row that was never chosen"
    );
}

#[gpui::test]
fn a_dialog_blocks_the_row_chord_before_it_chooses(cx: &mut TestAppContext) {
    let (view, cx) = open_two_mira_surface(cx);
    // Five Tabs put the keyboard on the second Mira row without choosing it.
    for _ in 0..5 {
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
    }
    draw_surface(cx);
    // A dialog claims the window's attention before the chord is pressed.
    view.update(cx, |view, cx| {
        view.menu.page = Some(crate::menu::Page::Keybinds);
        cx.notify();
    });
    let result = press_chord(cx);
    cx.run_until_parked();
    assert!(!result.propagate, "the focused row keeps its chord");
    view.update(cx, |view, cx| {
        view.menu.page = None;
        cx.notify();
    });
    draw_surface(cx);
    draw_surface(cx);
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-open-blocked"));
    let working = spoken("Mira", &fl!("briefing-attention-working"), DRAWN_AFTER_MS);
    let waiting = spoken("Mira", &fl!("briefing-attention-waiting"), DRAWN_AFTER_MS);
    assert!(
        selected(&tree, &working),
        "the blocked chord leaves the chosen row as it was"
    );
    assert!(
        !selected(&tree, &waiting),
        "the row the chord was pressed on is not chosen under a dialog"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "a blocked row chord queues nothing"
        );
        assert!(
            view.briefing_surface.is_some(),
            "the refusal leaves the surface in hand"
        );
    });
}
