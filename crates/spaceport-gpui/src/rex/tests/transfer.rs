// ABOUTME: Check a Rex tab moving to another workspace on its device, and back again.
// ABOUTME: Prove the tab keeps its blocks, the workspace it leaves stays, and its stream is reopened.
use super::*;
use crate::{
    SpaceportWindow,
    i18n::fl,
    menu::{Page, devices::RexDevices},
    rex::{
        tab_menu::{Action, Target},
        tests::spaces::{workspace_roster, workspace_sample},
        transfer::Asked,
    },
    sidebar::layout_tests::{fixture_window, full_draw},
};
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use spaceport_backend::{FrameData, SurfaceUpdate};
use spaceport_control_protocol::protocol::rex::{Effect, Outcome};
use spaceport_rex_runtime::operation::{self, Applied, Receipt, Ticket};

/// The pane the tab's menu was opened on: the right half of the fixture's
/// split, in the workspace's second tab.
fn picked() -> Key {
    ("s".into(), "c".into())
}

/// The workspace the fixture lists next to the one the window shows, which is
/// where a tab moves to.
fn elsewhere() -> Arc<str> {
    "t".into()
}

/// A live, pinned device whose two workspaces the fixture lists, with the
/// window it is first shown in.
fn rex_window(window: &mut gpui::Window, cx: &mut Context<SpaceportWindow>) -> SpaceportWindow {
    cx.set_global(RexDevices::default());
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some("-fixture".into());
    let mut observation = workspace_sample();
    // Both halves of the split take keystrokes, so the pane moved in a test is
    // a pane whose stream the window really holds.
    for pane in &mut observation.spaces[0].tabs[1].panes {
        pane.supported = true;
    }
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

/// The window the device is first shown in, drawn at a size its menu fits in,
/// with the fixture's split picked so the window draws the device.
fn rex_windows(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, VisualTestContext) {
    let (first, _) = cx.add_window_view(rex_window);
    let mut window = VisualTestContext::from_window(cx.windows()[0], cx);
    window.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    window.run_until_parked();
    let picked = first.update_in(&mut window, |view, window, cx| {
        view.preview_rex_pane(&picked(), window, cx)
    });
    assert!(picked, "the window did not pick the fixture's pane");
    (first, window)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// The key the window's own handler reads, as the platform delivers it.
fn key_down(typed: &'static str) -> gpui::KeyDownEvent {
    gpui::KeyDownEvent {
        keystroke: gpui::Keystroke::parse(typed).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

/// The tab `picked` belongs to, as a move asks for it.
fn tab_target(cx: &mut VisualTestContext) -> Target {
    let key = picked();
    cx.update(|_, cx| {
        Monitor::current(cx)
            .tab_target(&key)
            .unwrap_or_else(|| panic!("the fixture lists no tab holding that pane"))
    })
}

/// Opens the moves picker for `picked`: the menu, then Return on its first
/// row.
fn open_picker(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update_in(cx, |view, window, cx| {
        let key = picked();
        view.open_rex_tab_menu(&key, gpui::point(gpui::px(40.), gpui::px(40.)), window, cx);
        view.rex_tab_menu_key(&key_down("enter"), window, cx);
    });
    draw(cx);
}

/// The answer a test settles, as the window captured the move before dispatch.
fn asked(target: &Target, emptied: bool, to_label: &str) -> Asked {
    Asked {
        target: target.clone(),
        emptied,
        to_label: to_label.into(),
    }
}

/// Records the move behind a test and says how the answer lands.
fn reserve(cx: &mut VisualTestContext, target: &Target) -> (Ticket, bool) {
    let space = target.space.clone();
    cx.update(|_, cx| {
        let emptied = Monitor::current(cx).holds_one_tab(&space);
        let ticket = Monitor::current_mut(cx)
            .reserve_move(target, &elsewhere())
            .unwrap_or_else(|error| panic!("the fixture refused the move: {error}"));
        (ticket, emptied)
    })
}

/// The fixture roster with the tab `window` taken out of `from` and added to
/// `to`, which is what Rex reports after a move: the blocks keep their IDs.
fn moved_roster(
    mut roster: spaceport_rex_client::Roster,
    window: &str,
    from: &str,
    to: &str,
) -> Observation {
    let source = roster
        .sessions
        .iter()
        .position(|session| session.session_id == from)
        .unwrap_or_else(|| panic!("the fixture lists no workspace {from}"));
    // Taken by ID in Rex's own order, so the destination gets the whole tab.
    let moved: Vec<String> = roster.sessions[source]
        .blocks
        .iter()
        .filter(|block| block.window_id.as_deref() == Some(window))
        .map(|block| block.block_id.clone())
        .collect();
    let mut ordered = Vec::new();
    let mut kept = Vec::new();
    for block in std::mem::take(&mut roster.sessions[source].blocks) {
        if moved.iter().any(|id| id == &block.block_id) {
            ordered.push(block);
        } else {
            kept.push(block);
        }
    }
    roster.sessions[source].blocks = kept;
    let destination = roster
        .sessions
        .iter()
        .position(|session| session.session_id == to)
        .unwrap_or_else(|| panic!("the fixture lists no workspace {to}"));
    roster.sessions[destination].blocks.extend(ordered);
    roster.sessions[destination].revision += 1;
    supported(
        Observation::prepare(&roster).unwrap_or_else(|_| panic!("the moved roster is a roster")),
    )
}

/// The roster `roster` prepared with every pane typing, so a selected one
/// opens a stream.
fn supported(mut observation: Observation) -> Observation {
    for space in &mut observation.spaces {
        for tab in &mut space.tabs {
            for pane in &mut tab.panes {
                pane.supported = true;
            }
        }
    }
    observation
}

/// The fixture roster with its first workspace holding one tab, so moving
/// that tab leaves the workspace with none.
fn only_tab_roster() -> spaceport_rex_client::Roster {
    let mut roster = workspace_roster();
    roster.sessions[0]
        .blocks
        .retain(|block| block.window_id.as_deref() == Some("w1"));
    roster
}

/// The fixture roster with its second tab already gone from the first
/// workspace, as another client moving it leaves the roster.
fn tab_taken_roster() -> Observation {
    let mut roster = workspace_roster();
    roster.sessions[0]
        .blocks
        .retain(|block| block.window_id.as_deref() != Some("w1"));
    Observation::prepare(&roster).unwrap_or_else(|_| panic!("the fixture roster is a roster"))
}

/// A frame a reopened stream paints, which is what lets its pane type.
fn frame() -> FrameData {
    FrameData {
        cells: Vec::new(),
        width: 80,
        height: 24,
        cursor: None,
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    }
}

fn flashed(view: &SpaceportWindow) -> Option<String> {
    view.flash_shown().map(|(flash, _)| flash.text.to_string())
}

#[gpui::test]
fn the_tab_menu_offers_the_tabs_move_first_and_the_workspace_row_after_it(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    draw(&mut cx);
    view.update_in(&mut cx, |view, window, cx| {
        let key = picked();
        view.open_rex_tab_menu(&key, gpui::point(gpui::px(40.), gpui::px(40.)), window, cx);
        assert_eq!(view.menu.page, Some(Page::RexTab));
        assert_eq!(
            view.rex_tab_actions(cx),
            [
                Action::TabToWorkspace,
                Action::WorkspaceToNewWindow,
                Action::PaneDetails,
            ]
        );
        assert_eq!(
            view.menu
                .rex_tab
                .as_ref()
                .map(|tab| tab.target.label.as_str()),
            Some("Tab 1")
        );
    });
    draw(&mut cx);
    assert!(cx.debug_bounds("rex-tab-menu-0").is_some());
    assert!(cx.debug_bounds("rex-tab-menu-1").is_some());
    // Return on the first row opens the picker of workspaces.
    view.update_in(&mut cx, |view, window, cx| {
        view.rex_tab_menu_key(&key_down("enter"), window, cx);
        assert_eq!(view.menu.page, Some(Page::RexMoveTab));
    });
    draw(&mut cx);
    assert!(cx.debug_bounds("rex-tab-move-heading").is_some());
    assert!(cx.debug_bounds("rex-tab-move-0").is_some());
    assert!(cx.debug_bounds("rex-tab-move-1").is_some());
    // A workspace holding another tab is not emptied by this move, so the
    // picker says nothing about leaving one behind.
    assert!(cx.debug_bounds("rex-tab-move-warning").is_none());
    // Escape closes the picker and leaves the tab where it is.
    view.update_in(&mut cx, |view, window, cx| {
        view.rex_tab_menu_key(&key_down("escape"), window, cx);
        assert!(view.menu.page.is_none());
    });
    cx.update(|_, cx| {
        assert!(Monitor::current(cx).operation().ticket().is_none());
    });
}

#[gpui::test]
fn the_picker_lists_the_current_workspace_disabled_and_walks_the_others(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    open_picker(&view, &mut cx);
    // The workspace the tab is in is listed first and named as the current
    // one; the keys start on the workspace that can take the tab.
    assert!(cx.debug_bounds("rex-tab-move-current-0").is_some());
    assert_eq!(
        view.read_with(&cx, |view, _| view
            .menu
            .rex_tab
            .as_ref()
            .and_then(|tab| tab.selected)),
        Some(1)
    );
    // Walking never lands on the workspace the tab is already in, whichever
    // way the keys go.
    for typed in ["down", "down", "up", "up"] {
        view.update_in(&mut cx, |view, window, cx| {
            view.rex_tab_menu_key(&key_down(typed), window, cx);
            assert_eq!(
                view.menu.rex_tab.as_ref().and_then(|tab| tab.selected),
                Some(1),
                "{typed} left the workspace the tab is in"
            );
        });
    }
    // Return on the current workspace moves nothing.
    view.update_in(&mut cx, |view, window, cx| {
        if let Some(tab) = &mut view.menu.rex_tab {
            tab.selected = Some(0);
        }
        view.rex_tab_menu_key(&key_down("enter"), window, cx);
        assert_eq!(view.menu.page, Some(Page::RexMoveTab));
        assert!(Monitor::current(cx).operation().ticket().is_none());
    });
}

#[gpui::test]
fn the_only_tab_warning_says_the_workspace_is_left_but_keeps_existing(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    // The fixture's second workspace holds one pane in one tab, so moving it
    // leaves that workspace behind.
    view.update_in(&mut cx, |view, window, cx| {
        let key: Key = ("t".into(), "d".into());
        assert!(view.select_rex_pane(&key, window, cx));
        view.open_rex_tab_menu(&key, gpui::point(gpui::px(40.), gpui::px(40.)), window, cx);
        view.rex_tab_menu_key(&key_down("enter"), window, cx);
        assert_eq!(view.menu.page, Some(Page::RexMoveTab));
    });
    draw(&mut cx);
    assert!(cx.debug_bounds("rex-tab-move-warning").is_some());
    let expected = fl!(
        "rex-tab-menu-only-tab",
        workspace = "demo-branch",
        other = "FixtureAlpha"
    );
    assert!(
        expected.contains("only tab") && expected.contains("not ended"),
        "{expected}"
    );
}

#[gpui::test]
fn a_confirmed_move_leaves_the_tab_in_the_destination_with_its_block_ids(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    let (ticket, emptied) = reserve(&mut cx, &target);
    let moved = moved_roster(workspace_roster(), "w1", "s", "t");
    // The workspace keeps a tab here, so nothing is left empty.
    assert!(!emptied);
    view.update_in(&mut cx, |view, window, cx| {
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            1,
            &asked,
            &ticket,
            &Ok(Applied::Moved(elsewhere())),
            window,
            cx,
        );
        // The receipt names the workspace the tab left and the effect asked
        // for, so `rex receipt` reports a move and never a creation.
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::Applied);
        assert_eq!(record.subject.as_deref(), Some("s"));
        assert_eq!(
            record.operation.as_ref().map(|op| op.effect),
            Some(Effect::TransferWindow)
        );
        Monitor::current_mut(cx).publish(moved);
    });
    cx.update(|_, cx| {
        let monitor = Monitor::current(cx);
        let observation = monitor
            .observation
            .as_ref()
            .unwrap_or_else(|| panic!("a published roster"));
        let destination = observation
            .spaces
            .iter()
            .find(|space| space.id.as_ref() == "t")
            .unwrap_or_else(|| panic!("the destination workspace"));
        let tab = destination
            .tabs
            .iter()
            .find(|tab| tab.id.as_deref() == Some("w1"))
            .unwrap_or_else(|| panic!("the destination does not hold the tab"));
        let mut blocks: Vec<&str> = tab.panes.iter().map(|pane| pane.key.1.as_ref()).collect();
        blocks.sort_unstable();
        assert_eq!(blocks, ["b", "c"], "the tab's block IDs changed");
        // The workspace it left still exists, with its other tab.
        let source = observation
            .spaces
            .iter()
            .find(|space| space.id.as_ref() == "s")
            .unwrap_or_else(|| panic!("the workspace the tab left"));
        assert_eq!(source.tabs.len(), 1, "the source lost more than the tab");
    });
    draw(&mut cx);
    assert!(
        cx.debug_bounds("rex-emptied").is_none(),
        "a workspace that kept a tab read as emptied"
    );
}

#[gpui::test]
fn moving_the_only_tab_leaves_the_workspace_empty_but_listed(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    // The first workspace holds one tab here, so moving that tab leaves the
    // workspace itself behind.
    view.update_in(&mut cx, |_, _, cx| {
        Monitor::current_mut(cx).publish(supported(
            Observation::prepare(&only_tab_roster())
                .unwrap_or_else(|_| panic!("the roster is a roster")),
        ));
    });
    let target = tab_target(&mut cx);
    let (ticket, emptied) = reserve(&mut cx, &target);
    assert!(emptied);
    view.update_in(&mut cx, |view, window, cx| {
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            2,
            &asked,
            &ticket,
            &Ok(Applied::Moved(elsewhere())),
            window,
            cx,
        );
    });
    // Rex keeps the workspace and lists it with no tabs at all.
    view.update_in(&mut cx, |_, _, cx| {
        Monitor::current_mut(cx).publish(moved_roster(only_tab_roster(), "w1", "s", "t"));
    });
    let window_id = view.read_with(&cx, |view, _| view.window_id);
    cx.update(|_, cx| {
        let note = Monitor::current(cx)
            .emptied_space(window_id)
            .unwrap_or_else(|| panic!("the empty workspace named nothing"));
        assert_eq!(
            note,
            fl!("sidebar-rex-space-emptied", other = "demo-branch")
        );
        assert!(
            note.contains("not ended") && note.contains("nothing was closed"),
            "{note}"
        );
    });
    draw(&mut cx);
    assert!(
        cx.debug_bounds("rex-emptied").is_some(),
        "the emptied workspace did not say so"
    );
}

#[gpui::test]
fn the_moved_panes_stream_is_released_and_never_read_as_an_exit(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    view.update_in(&mut cx, |view, _window, cx| {
        Monitor::attach_live_for(cx, view, &picked());
    });
    assert!(cx.update(|_, cx| Monitor::current(cx).input_view().is_some()));
    let (ticket, emptied) = reserve(&mut cx, &target);
    view.update_in(&mut cx, |view, window, cx| {
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            3,
            &asked,
            &ticket,
            &Ok(Applied::Moved(elsewhere())),
            window,
            cx,
        );
    });
    // The old stream ran through the workspace the tab left, so it is given
    // up rather than kept as a program that ended.
    cx.update(|_, cx| {
        let monitor = Monitor::current(cx);
        assert!(
            monitor.input_view().is_none(),
            "the moved pane kept its stream"
        );
        assert!(monitor.moving(&picked()), "the pane is not marked as moved");
        assert!(monitor.reopening(&picked()));
    });
}

#[gpui::test]
fn the_reopened_pane_takes_keys_only_after_its_new_stream_paints(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    let (ticket, emptied) = reserve(&mut cx, &target);
    view.update_in(&mut cx, |view, window, cx| {
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            4,
            &asked,
            &ticket,
            &Ok(Applied::Moved(elsewhere())),
            window,
            cx,
        );
        Monitor::current_mut(cx).publish(moved_roster(workspace_roster(), "w1", "s", "t"));
    });
    // The tab is drawn in the destination now, and the window opens its
    // stream there: until that stream paints, no key reaches the shell.
    let moved: Key = ("t".into(), "c".into());
    view.update_in(&mut cx, |view, window, cx| {
        assert!(view.select_rex_pane(&moved, window, cx));
        assert_eq!(view.rex_space_id(cx), Some("t"));
    });
    let (window, mailbox) = view.update_in(&mut cx, |view, _window, cx| {
        let mailbox = Monitor::attach_live_for(cx, view, &moved);
        (view.window_id, mailbox)
    });
    cx.update(|_, cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(
            monitor.input_status(window, cx),
            Some(fl!("sidebar-rex-input-reopening"))
        );
        assert!(
            !monitor.can_resume_input(cx),
            "keys reached a stream that has not painted"
        );
    });
    mailbox.publish_for_test(SurfaceUpdate::Frame(frame()));
    // The window takes the painted frame as it does every frame, which is
    // what retires the reopened state.
    view.update_in(&mut cx, |_, _, cx| input::poll_frame(cx));
    cx.update(|_, cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(
            monitor.input_status(window, cx),
            Some(fl!("sidebar-rex-input-live"))
        );
        assert!(monitor.can_resume_input(cx));
        assert!(!monitor.reopening(&moved));
    });
}

#[gpui::test]
fn a_refused_move_names_the_destination_as_full_and_moves_nothing(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    let (ticket, emptied) = reserve(&mut cx, &target);
    view.update_in(&mut cx, |view, window, cx| {
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            5,
            &asked,
            &ticket,
            &Err(Receipt::Rejected),
            window,
            cx,
        );
        assert_eq!(
            flashed(view),
            Some(fl!(
                "rex-tab-menu-move-full",
                destination = "demo-branch",
                tab = "Tab 1",
                source = "FixtureAlpha"
            ))
        );
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::Rejected);
        assert_eq!(record.subject.as_deref(), Some("s"));
        // A refusal is an answer, so nothing is left for a roster read.
        assert!(Monitor::current(cx).operation().ticket().is_none());
        assert!(!Monitor::current(cx).moving(&picked()));
    });
}

#[gpui::test]
fn a_destination_that_left_mid_request_is_reported_as_removed(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    let (ticket, emptied) = reserve(&mut cx, &target);
    view.update_in(&mut cx, |view, window, cx| {
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            6,
            &asked,
            &ticket,
            &Err(Receipt::DestinationGone),
            window,
            cx,
        );
        assert_eq!(
            flashed(view),
            Some(fl!(
                "rex-tab-menu-move-destination-gone",
                destination = "demo-branch"
            ))
        );
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::NeedsReview);
        assert!(Monitor::current(cx).operation().ticket().is_none());
        assert!(!Monitor::current(cx).moving(&picked()));
    });
}

#[gpui::test]
fn a_lost_reply_is_reviewed_and_never_resent(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    let (ticket, emptied) = reserve(&mut cx, &target);
    view.update_in(&mut cx, |view, window, cx| {
        let operation = Monitor::current(cx).workspace_receipt().operation;
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            7,
            &asked,
            &ticket,
            &Err(Receipt::NeedsReview),
            window,
            cx,
        );
        assert_eq!(flashed(view), Some(fl!("rex-tab-menu-move-unconfirmed")));
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::NeedsReview);
        // The request reviewed is the one that was sent: nothing was resent.
        assert_eq!(record.operation, operation);
        assert!(Monitor::current(cx).operation().ticket().is_none());
        assert!(!Monitor::current(cx).moving(&picked()));
    });
}

#[gpui::test]
fn a_tab_another_client_moved_sends_nothing(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    // Another client moved the tab before this window asked: the roster no
    // longer files it in the workspace the menu named.
    view.update_in(&mut cx, |_, _, cx| {
        Monitor::current_mut(cx).publish(tab_taken_roster());
    });
    view.update_in(&mut cx, |view, window, cx| {
        let refused = view.send_rex_move(Some("-fixture"), &target, &elsewhere(), window, cx);
        assert_eq!(refused, Err(operation::Error::TabGone));
        assert_eq!(
            flashed(view),
            Some(fl!(
                "rex-tab-menu-move-elsewhere",
                tab = "Tab 1",
                source = "FixtureAlpha"
            ))
        );
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::Refused);
        assert!(
            record.operation.is_none(),
            "a refusal recorded an operation"
        );
        assert!(Monitor::current(cx).operation().ticket().is_none());
    });
}

/// Build a pinned live device for `name` with the workspace fixture's tabs.
fn named_rex_device(name: &str) -> Monitor {
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some(name.into());
    let mut observation = workspace_sample();
    for pane in &mut observation.spaces[0].tabs[1].panes {
        pane.supported = true;
    }
    let Ok(pin) =
        spaceport_rex_client::control::Pin::decode(observation.roster.to_string().as_bytes())
    else {
        panic!("the fixture roster is not a verified pin")
    };
    monitor.accept_input(pin);
    let (epoch, _publish, _feed) = open::<(), ()>(DeviceKey::new(name));
    monitor.session.connect(epoch);
    monitor.publish(observation);
    monitor
}

#[gpui::test]
fn moving_a_tab_on_a_background_device_targets_that_device_and_tracks_worker_pool(
    cx: &mut TestAppContext,
) {
    let (view, mut cx) = rex_windows(cx);
    // Add a second device behind `-fixture` so `-fixture` stays in front while
    // `lab` is in the background.
    cx.update(|_, cx| {
        named_rex_device("lab").register(cx);
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("-fixture"));
    });
    // Fill the worker pool: `move_rex_tab` must refuse with Busy and release
    // the background device's ledger without touching the foreground device.
    let full: Vec<_> = cx.update(|_, cx| {
        std::iter::from_fn(|| cx.global_mut::<RexDevices>().track_input()).collect()
    });
    view.update_in(&mut cx, |view, window, cx| {
        let refused = view.move_rex_tab(Some("lab"), "s", "w1", "t", window, cx);
        assert_eq!(refused, Err(operation::Error::Busy));
        assert!(
            Monitor::find(Some("lab"), cx)
                .unwrap()
                .operation()
                .ticket()
                .is_none()
        );
        assert!(Monitor::current(cx).operation().ticket().is_none());
    });
    drop(full);

    // With pool capacity available, moving on the background device reserves
    // the ticket on `lab` (not `-fixture`).
    view.update_in(&mut cx, |view, window, cx| {
        let started = view.move_rex_tab(Some("lab"), "s", "w1", "t", window, cx);
        assert_eq!(started, Ok(()));
        assert!(
            Monitor::find(Some("lab"), cx)
                .unwrap()
                .operation()
                .ticket()
                .is_some(),
            "background move did not reserve on its own device"
        );
        assert!(
            Monitor::current(cx).operation().ticket().is_none(),
            "background move touched the foreground device's ledger"
        );
    });
}

#[gpui::test]
fn disconnecting_rex_mid_move_clears_moving_state_without_panicking(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    let (ticket, emptied) = reserve(&mut cx, &target);
    open_picker(&view, &mut cx);
    view.update_in(&mut cx, |view, _, _| {
        if let Some(tab) = &mut view.menu.rex_tab {
            tab.moving = Some(42);
        }
    });
    // Disconnecting the device while the move is in flight must not panic on
    // completion, and must dismiss the stuck pending menu.
    cx.update(|_, cx| {
        Monitor::forget(Some("-fixture"), cx);
    });
    view.update_in(&mut cx, |view, window, cx| {
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            42,
            &asked,
            &ticket,
            &Err(Receipt::Undispatched),
            window,
            cx,
        );
        assert!(view.menu.page.is_none());
        assert!(view.menu.rex_tab.is_none());
    });
}

#[gpui::test]
fn stale_move_reply_clears_moving_flag_in_open_picker(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    let (ticket, emptied) = reserve(&mut cx, &target);
    open_picker(&view, &mut cx);
    view.update_in(&mut cx, |view, _, cx| {
        if let Some(tab) = &mut view.menu.rex_tab {
            tab.moving = Some(99);
        }
        // Release the ledger ticket so `settle` returns false.
        Monitor::current_mut(cx).session.release();
    });
    view.update_in(&mut cx, |view, window, cx| {
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            99,
            &asked,
            &ticket,
            &Err(Receipt::NeedsReview),
            window,
            cx,
        );
        assert_eq!(
            view.menu.rex_tab.as_ref().and_then(|tab| tab.moving),
            None,
            "early return left the picker stuck in Moving"
        );
    });
}

#[gpui::test]
fn disconnecting_rex_while_tab_menu_or_move_picker_is_open_never_panics(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    // Open Page::RexTab, then disconnect Rex and press Enter (TabToWorkspace).
    view.update_in(&mut cx, |view, window, cx| {
        let key = picked();
        view.open_rex_tab_menu(&key, gpui::point(gpui::px(40.), gpui::px(40.)), window, cx);
        assert_eq!(view.menu.page, Some(Page::RexTab));
        Monitor::forget(Some("-fixture"), cx);
        view.rex_tab_menu_key(&key_down("enter"), window, cx);
        assert!(view.menu.page.is_none());
    });
    draw(&mut cx);

    // Open Page::RexTab, then disconnect Rex and press Enter on PaneDetails.
    cx.update(|_, cx| named_rex_device("-fixture").register(cx));
    view.update_in(&mut cx, |view, window, cx| {
        assert!(view.preview_rex_pane(&picked(), window, cx));
        let key = picked();
        view.open_rex_tab_menu(&key, gpui::point(gpui::px(40.), gpui::px(40.)), window, cx);
        assert_eq!(view.menu.page, Some(Page::RexTab));
        if let Some(tab) = &mut view.menu.rex_tab {
            tab.selected = Some(2);
        }
        Monitor::forget(Some("-fixture"), cx);
        view.rex_tab_menu_key(&key_down("enter"), window, cx);
        assert!(view.menu.page.is_none());
    });
    draw(&mut cx);

    // Re-register, open Page::RexMoveTab, then disconnect Rex and both draw
    // and send keys to the move picker.
    cx.update(|_, cx| named_rex_device("-fixture").register(cx));
    view.update_in(&mut cx, |view, window, cx| {
        assert!(view.preview_rex_pane(&picked(), window, cx));
    });
    open_picker(&view, &mut cx);
    cx.update(|_, cx| {
        Monitor::forget(Some("-fixture"), cx);
    });
    draw(&mut cx);
    view.update_in(&mut cx, |view, window, cx| {
        view.rex_tab_menu_key(&key_down("down"), window, cx);
        assert!(view.menu.page.is_none());
    });
}

#[gpui::test]
fn parking_input_keeps_an_in_flight_operation_ticket_alive(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let target = tab_target(&mut cx);
    let (ticket, emptied) = reserve(&mut cx, &target);
    cx.update(|_, cx| {
        named_rex_device("office").register(cx);
        // Switching foreground devices parks `-fixture`'s input.
        assert!(Monitor::foreground(Some("office"), cx));
        assert!(
            !ticket.cancelled(),
            "foreground switch parked input and dropped the in-flight ticket"
        );
    });
    view.update_in(&mut cx, |_, _, cx| {
        // Switching to Herdr also parks input and must not drop the ticket.
        Monitor::show_herdr(cx);
        assert!(!ticket.cancelled());
    });
    view.update_in(&mut cx, |view, window, cx| {
        let asked = asked(&target, emptied, "demo-branch");
        view.finish_rex_move(
            Some("-fixture"),
            10,
            &asked,
            &ticket,
            &Ok(Applied::Moved(elsewhere())),
            window,
            cx,
        );
        let record = Monitor::find(Some("-fixture"), cx)
            .unwrap()
            .workspace_receipt();
        assert_eq!(record.outcome, Outcome::Applied);
    });
}

#[gpui::test]
fn closing_origin_window_mid_move_still_settles_and_releases_ticket(cx: &mut TestAppContext) {
    let (_keeper, _) = cx.add_window_view(rex_window);
    let (origin, origin_cx) = cx.add_window_view(fixture_window);
    origin_cx.update(|window, cx| {
        origin.update(cx, |view, cx| {
            assert_eq!(
                view.move_rex_tab(Some("-fixture"), "s", "w1", "t", window, cx),
                Ok(())
            );
        });
        assert!(
            Monitor::find(Some("-fixture"), cx).is_some_and(|m| m.operation().ticket().is_some())
        );
        window.remove_window();
    });
    cx.run_until_parked();
    cx.update(|cx| {
        let Some(monitor) = Monitor::find(Some("-fixture"), cx) else {
            panic!("the device should stay registered while a second window is open")
        };
        assert!(monitor.operation().ticket().is_none());
        assert_eq!(monitor.workspace_receipt().outcome, Outcome::Undispatched);
    });
}
