// ABOUTME: Checks that a tab-level close asks before a driving Core tab's terminals end.
// ABOUTME: Checks that one confirmation closes the whole tab, and that a mirror still closes at once.

use crate::config::ClosePrompt;
use crate::{
    SpaceportWindow,
    browser::{Location, Pick, Scope, Store, TabId},
    core_terminals::{
        self,
        menu::{Action, Target},
    },
    i18n::fl,
    menu::Page,
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{KeyDownEvent, Keystroke, TestAppContext, WindowHandle, point, px};
use spaceport_backend::TerminalId;
use spaceport_panes::{Axis, Panes};

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

/// The key the close dialog's own handler reads, as the window's keys
/// deliver it.
fn key(typed: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(typed).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

/// The panes `tab` holds, as the store has them.
fn panes_of(cx: &mut TestAppContext, tab: TabId) -> Vec<TerminalId> {
    cx.update(
        |cx| match &cx.global::<Store>().get(tab).unwrap().location {
            Some(Location::CoreTerminal { panes, .. }) => {
                panes.terminals().into_iter().cloned().collect()
            }
            other => panic!("a Core tab, not {other:?}"),
        },
    )
}

/// A window holding one herdr-core tab of `panes`, as a restored tab is: the
/// store keeps its tree, and the window the pane in use.
fn window_with(
    cx: &mut TestAppContext,
    panes: Panes,
    observe: bool,
) -> (WindowHandle<SpaceportWindow>, TabId) {
    let active = panes.first().clone();
    let window = cx.add_window(fixture_core_window);
    let tab = cx
        .update(|cx| {
            Store::update(cx, |store| {
                store.open(
                    Scope::endpoint("local"),
                    "w",
                    Some(Location::CoreTerminal {
                        panes,
                        observe,
                        name: None,
                    }),
                    None,
                )
            })
        })
        .unwrap();
    window
        .update(cx, |view, _, _| {
            view.core_terminals
                .tabs
                .insert(tab, core_terminals::TabPanes::new(active));
        })
        .unwrap();
    (window, tab)
}

fn two_panes() -> Panes {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    panes
}

/// Closes the herdr-core tab `tab` from its own menu.
fn close_from_tab_menu(
    window: &WindowHandle<SpaceportWindow>,
    tab: TabId,
    cx: &mut TestAppContext,
) {
    window
        .update(cx, |view, window, cx| {
            view.open_core_menu(Target::Tab(tab), point(px(10.), px(10.)), window, cx);
            assert_eq!(view.menu.page, Some(Page::CoreMenu));
            view.activate_core_menu(Action::Close, window, cx);
        })
        .unwrap();
}

#[gpui::test]
fn a_tabs_own_close_asks_once_for_the_panes_it_ends(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, two_panes(), false);
    close_from_tab_menu(&window, tab, cx);
    window
        .update(cx, |view, _, _| {
            assert_eq!(view.menu.page, Some(Page::ConfirmClose));
            let close = view.menu.close.as_ref().unwrap();
            assert_eq!(close.core_tab(), Some(tab), "the dialog names the tab");
            assert_eq!(
                close.note(),
                fl!("close-modal-core-tab-note", count = 2),
                "its note states how many panes end"
            );
        })
        .unwrap();
    assert_eq!(panes_of(cx, tab), [id("t1"), id("t2")], "nothing yet");
    window
        .update(cx, |view, window, cx| {
            view.close_confirmation_key(&key("escape"), window, cx);
            assert!(view.menu.page.is_none(), "the dialog is gone");
        })
        .unwrap();
    assert_eq!(
        panes_of(cx, tab),
        [id("t1"), id("t2")],
        "cancelling ends nothing"
    );
}

#[gpui::test]
fn confirming_the_tabs_dialog_closes_it_and_ends_every_pane(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, two_panes(), false);
    close_from_tab_menu(&window, tab, cx);
    window
        .update(cx, |view, window, cx| {
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("enter"), window, cx);
            assert!(view.menu.page.is_none(), "the dialog is gone");
        })
        .unwrap();
    assert!(
        cx.update(|cx| cx.global::<Store>().get(tab).is_none()),
        "one confirmation closes the tab whole"
    );
}

#[gpui::test]
fn the_strips_own_close_asks_as_the_menu_does(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, two_panes(), false);
    window
        .update(cx, |view, window, cx| {
            view.close_strip_tab(Pick::Page(tab), window, cx);
            assert_eq!(view.menu.page, Some(Page::ConfirmClose));
            assert_eq!(
                view.menu.close.as_ref().unwrap().core_tab(),
                Some(tab),
                "the strip asks about the tab it closes"
            );
        })
        .unwrap();
    assert_eq!(panes_of(cx, tab), [id("t1"), id("t2")]);
}

#[gpui::test]
fn without_the_pane_preference_a_tabs_close_takes_it_at_once(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, two_panes(), false);
    window
        .update(cx, |view, _, _| {
            view.config.confirm_close_pane = ClosePrompt::Never
        })
        .unwrap();
    close_from_tab_menu(&window, tab, cx);
    window
        .update(cx, |view, _, _| {
            assert!(view.menu.page.is_none(), "no dialog without the preference");
        })
        .unwrap();
    assert!(cx.update(|cx| cx.global::<Store>().get(tab).is_none()));
}

#[gpui::test]
fn a_mirror_tab_closes_at_once_because_nothing_of_it_runs(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, Panes::single(id("m1")), true);
    window
        .update(cx, |view, window, cx| {
            view.close_strip_tab(Pick::Page(tab), window, cx);
            assert!(
                view.menu.page.is_none(),
                "a mirror ends nothing to ask about"
            );
        })
        .unwrap();
    assert!(cx.update(|cx| cx.global::<Store>().get(tab).is_none()));
}

/// Close Others asks each Core tab in turn, as it does each Herdr tab.
#[cfg(unix)]
#[gpui::test]
fn close_others_asks_about_one_core_tab_at_a_time(cx: &mut TestAppContext) {
    use super::tab_close::{open, window_on};
    let (window, group) = window_on(cx);
    let first = open(&group, two_panes(), false, cx);
    let second = open(&group, Panes::single(id("t3")), false, cx);
    window
        .update(cx, |view, window, cx| {
            view.close_tabs(vec![Pick::Page(first), Pick::Page(second)], window, cx);
            assert_eq!(
                view.menu.close.as_ref().and_then(|close| close.core_tab()),
                Some(first),
                "the run asks about the first tab alone"
            );
            assert!(view.browser.closing.is_some(), "and waits on its answer");
            assert!(
                cx.global::<Store>().get(second).is_some(),
                "the second tab waits its turn"
            );
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("enter"), window, cx);
            assert!(
                cx.global::<Store>().get(first).is_none(),
                "the first closed"
            );
            view.advance_close_run(window, cx);
            assert_eq!(
                view.menu.close.as_ref().and_then(|close| close.core_tab()),
                Some(second),
                "then the run asks about the second"
            );
            view.close_confirmation_key(&key("escape"), window, cx);
            assert!(
                cx.global::<Store>().get(second).is_some(),
                "declining keeps it"
            );
        })
        .unwrap();
}
