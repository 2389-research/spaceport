// ABOUTME: Check the pane details page words one workspace's resume states as Rex answered.
// ABOUTME: Prove opening it joins no session, takes no focus and asks for no new size.
use super::*;
use crate::{
    SpaceportWindow,
    i18n::fl,
    menu::{Page, devices::RexDevices},
    rex::tests::spaces::workspace_sample,
    sidebar::layout_tests::{fixture_window, full_draw},
};
use core::prelude::v1::test;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use spaceport_backend::resume::{Gap, Reason, Report, Resume, Terminal};
use spaceport_rex_runtime::{device::DeviceKey, subscription::open};

type Key = crate::rex::Key;

/// The pane the tab's menu is opened on, in the fixture's second tab.
fn picked() -> Key {
    ("s".into(), "c".into())
}

/// A live, pinned device whose fixture lists the split the window shows.
fn rex_window(window: &mut Window, cx: &mut Context<SpaceportWindow>) -> SpaceportWindow {
    cx.set_global(RexDevices::default());
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some("-fixture".into());
    let observation = workspace_sample();
    let roster = serde_json::to_string(&crate::rex::tests::spaces::workspace_roster())
        .unwrap_or_else(|_| panic!("the fixture roster serializes"));
    let Ok(pin) = spaceport_rex_client::control::Pin::decode(roster.as_bytes()) else {
        panic!("the fixture roster is not a verified pin")
    };
    monitor.accept_input(pin);
    let (epoch, _publish, _feed) = open::<(), ()>(DeviceKey::new("-fixture"));
    monitor.session.connect(epoch);
    monitor.publish(observation);
    monitor.register(cx);
    fixture_window(window, cx)
}

/// The window the device is first shown in, drawing the fixture's split.
fn rex_windows(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, VisualTestContext) {
    let (first, _) = cx.add_window_view(rex_window);
    let mut window = VisualTestContext::from_window(cx.windows()[0], cx);
    window.simulate_resize(size(px(1280.), px(780.)));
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

fn key_down(typed: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(typed).unwrap_or_else(|_| panic!("bad key fixture")),
        is_held: false,
        prefer_character_input: false,
    }
}

/// The three answers the mockup words, over the fixture's workspace: one
/// terminal each of expected, shell and unknown.
fn report() -> Report {
    Report {
        session_id: "s".into(),
        label: "FixtureAlpha".into(),
        terminals: vec![
            Terminal {
                block_id: "a".into(),
                label: Some("claude".into()),
                resume: Resume::Expected {
                    program: "claude".into(),
                },
            },
            Terminal {
                block_id: "c".into(),
                label: Some("vim".into()),
                resume: Resume::Shell {
                    program: "vim".into(),
                    reason: Reason::Untrusted,
                },
            },
            Terminal {
                block_id: "b".into(),
                label: Some("shell".into()),
                resume: Resume::Unknown { gap: Gap::NoRecord },
            },
        ],
    }
}

/// Opens the pane details page for the picked tab from its own menu.
fn open_details(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update_in(cx, |view, window, cx| {
        let key = picked();
        view.open_rex_tab_menu(&key, point(px(40.), px(40.)), window, cx);
        // The tab's move, its workspace's move, then the details page.
        for _ in 0..3 {
            view.rex_tab_menu_key(&key_down("down"), window, cx);
        }
        view.rex_tab_menu_key(&key_down("enter"), window, cx);
        assert_eq!(view.menu.page, Some(Page::PaneDetails));
    });
    draw(cx);
}

#[gpui::test]
fn the_page_lists_the_workspaces_terminals_and_words_the_chosen_one(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    cx.update(|_, cx| {
        Monitor::current_mut(cx).resume = Some(report());
    });
    open_details(&view, &mut cx);
    assert!(cx.debug_bounds("pane-details-0").is_some());
    assert!(cx.debug_bounds("pane-details-1").is_some());
    assert!(cx.debug_bounds("pane-details-2").is_some());
    assert!(cx.debug_bounds("pane-details-privacy").is_some());
    view.update_in(&mut cx, |view, window, cx| {
        let room = view
            .pane_details_room(cx)
            .unwrap_or_else(|| panic!("the page words the report it holds"));
        let names: Vec<&str> = room.1.iter().map(|line| line.name.as_str()).collect();
        assert_eq!(names, ["claude", "vim", "shell"]);
        let states: Vec<&str> = room.1.iter().map(|line| line.state.as_str()).collect();
        assert_eq!(
            states,
            [
                fl!("resume-state-expected"),
                fl!("resume-state-shell"),
                fl!("resume-state-unknown"),
            ]
        );
        // The page opens on the first terminal, and the keys walk them all.
        assert_eq!(
            view.menu.pane_details.as_ref().and_then(|d| d.selected),
            Some(0)
        );
        view.pane_details_key(&key_down("down"), window, cx);
        assert_eq!(
            view.menu.pane_details.as_ref().and_then(|d| d.selected),
            Some(1)
        );
        view.pane_details_key(&key_down("down"), window, cx);
        assert_eq!(
            view.menu.pane_details.as_ref().and_then(|d| d.selected),
            Some(2)
        );
        view.pane_details_key(&key_down("down"), window, cx);
        assert_eq!(
            view.menu.pane_details.as_ref().and_then(|d| d.selected),
            Some(0)
        );
        view.pane_details_key(&key_down("up"), window, cx);
        assert_eq!(
            view.menu.pane_details.as_ref().and_then(|d| d.selected),
            Some(2)
        );
    });
    draw(&mut cx);
    // The chosen terminal's state and its sentences are drawn under the rows:
    // the unknown terminal has a why and the honesty line, and no reason.
    assert!(cx.debug_bounds("pane-details-state").is_some());
    assert!(cx.debug_bounds("pane-details-line-0").is_some());
    assert!(cx.debug_bounds("pane-details-line-1").is_some());
    assert!(cx.debug_bounds("pane-details-line-2").is_none());
    // The shell terminal beside it names its reason as a third line.
    view.update_in(&mut cx, |view, window, cx| {
        view.pane_details_key(&key_down("up"), window, cx);
        assert_eq!(
            view.menu.pane_details.as_ref().and_then(|d| d.selected),
            Some(1)
        );
    });
    draw(&mut cx);
    assert!(cx.debug_bounds("pane-details-line-2").is_some());
    // Escape closes the page.
    view.update_in(&mut cx, |view, window, cx| {
        view.pane_details_key(&key_down("escape"), window, cx);
        assert!(view.menu.page.is_none());
    });
}

/// A report the window holds for another workspace is never shown under the
/// workspace the page was opened on.
#[gpui::test]
fn a_report_for_another_workspace_is_never_shown(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    cx.update(|_, cx| {
        let mut stale = report();
        stale.session_id = "t".into();
        stale.label = "demo-branch".into();
        Monitor::current_mut(cx).resume = Some(stale);
    });
    open_details(&view, &mut cx);
    view.update_in(&mut cx, |view, _, cx| {
        assert!(view.pane_details_report(cx).is_none());
        assert!(view.pane_details_room(cx).is_none());
    });
    draw(&mut cx);
    // The page says it is still reading rather than showing another
    // workspace's answers.
    assert!(cx.debug_bounds("pane-details-subtitle").is_some());
    assert!(cx.debug_bounds("pane-details-0").is_none());
    assert!(cx.debug_bounds("pane-details-detail").is_none());
}

/// Reading the page's state joins no session, takes no focus and asks Rex for
/// no new size: the page only words the report the window already holds.
#[gpui::test]
fn opening_the_page_joins_nothing_and_leaves_the_layout_alone(cx: &mut TestAppContext) {
    let (view, mut cx) = rex_windows(cx);
    let place = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let monitor = Monitor::current(cx);
            (
                monitor.screens_health(),
                monitor.session.health(),
                monitor.shown().map(|drawn| {
                    (
                        drawn.space.id.clone(),
                        drawn.tab.panes.len(),
                        drawn.pane.rect,
                    )
                }),
            )
        })
    };
    let before = place(&mut cx);
    cx.update(|_, cx| {
        Monitor::current_mut(cx).resume = Some(report());
    });
    open_details(&view, &mut cx);
    view.update_in(&mut cx, |view, window, cx| {
        // Walk every terminal, so every state is worded on the open page.
        for _ in 0..3 {
            view.pane_details_key(&key_down("down"), window, cx);
        }
    });
    draw(&mut cx);
    assert_eq!(place(&mut cx), before);
    cx.update(|_, cx| {
        // No input attachment was opened: nothing here can reach a shell.
        assert!(Monitor::current(cx).input_view().is_none());
    });
}
