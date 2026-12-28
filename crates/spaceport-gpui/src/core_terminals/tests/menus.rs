// ABOUTME: Checks the herdr-core tab and pane menus: their rows and their arms.
// ABOUTME: Drives the window's own menu state against the app's store.

use crate::config::ClosePrompt;
use crate::{
    SpaceportWindow,
    browser::{Location, Scope, Store, TabId, drawn_label},
    core_terminals::{
        self,
        menu::{Action, Target, clean_name},
    },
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

#[gpui::test]
fn a_tab_menu_offers_a_new_tab_renaming_and_closing(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, Panes::single(id("t1")), false);
    let actions = cx.update(|cx| {
        window
            .read(cx)
            .unwrap()
            .core_menu_actions(&Target::Tab(tab), cx)
    });
    assert_eq!(actions, [Action::NewTab, Action::Rename, Action::Close]);
}

#[gpui::test]
fn a_split_panes_menu_offers_the_pane_actions(cx: &mut TestAppContext) {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let (window, tab) = window_with(cx, panes, false);
    let target = Target::Pane {
        tab,
        terminal: id("t1"),
    };
    let actions = cx.update(|cx| window.read(cx).unwrap().core_menu_actions(&target, cx));
    assert_eq!(
        actions,
        [
            Action::Rename,
            Action::SplitRight,
            Action::SplitDown,
            Action::Zoom,
            Action::Mirror,
            Action::Close,
        ]
    );
    // A zoomed pane's row offers the way back out of the zoom.
    window
        .update(cx, |view, _, _| {
            view.core_terminals
                .tabs
                .get_mut(&tab)
                .unwrap()
                .set_zoom(Some(id("t1")));
        })
        .unwrap();
    let actions = cx.update(|cx| window.read(cx).unwrap().core_menu_actions(&target, cx));
    assert!(actions.contains(&Action::Unzoom), "{actions:?}");
    assert!(!actions.contains(&Action::Zoom), "{actions:?}");
}

#[gpui::test]
fn a_lone_pane_offers_no_zoom(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, Panes::single(id("t1")), false);
    let target = Target::Pane {
        tab,
        terminal: id("t1"),
    };
    let actions = cx.update(|cx| window.read(cx).unwrap().core_menu_actions(&target, cx));
    assert!(!actions.contains(&Action::Zoom), "{actions:?}");
    assert!(actions.contains(&Action::SplitRight), "{actions:?}");
}

#[gpui::test]
fn a_mirror_pane_offers_only_closing(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, Panes::single(id("t1")), true);
    let target = Target::Pane {
        tab,
        terminal: id("t1"),
    };
    let actions = cx.update(|cx| window.read(cx).unwrap().core_menu_actions(&target, cx));
    assert_eq!(actions, [Action::Close]);
}

#[test]
fn a_name_is_one_bounded_line() {
    assert_eq!(clean_name(" a\u{202e}b\n"), Some("ab".into()));
    assert_eq!(clean_name("   "), None);
    assert_eq!(clean_name("").map(|name| name.len()), None);
    let long = "x".repeat(core_terminals::menu::MAX_NAME_CHARS + 40);
    assert_eq!(
        clean_name(&long).map(|name| name.chars().count()),
        Some(core_terminals::menu::MAX_NAME_CHARS)
    );
}

#[gpui::test]
fn renaming_a_tab_from_its_menu_names_it_in_its_strip(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, Panes::single(id("t1")), false);
    window
        .update(cx, |view, window, cx| {
            view.open_core_menu(Target::Tab(tab), point(px(10.), px(10.)), window, cx);
            assert_eq!(view.menu.page, Some(crate::menu::Page::CoreMenu));
            view.activate_core_menu(Action::Rename, window, cx);
            assert_eq!(view.menu.page, Some(crate::menu::Page::RenameCore));
            let input = view
                .menu
                .core
                .as_ref()
                .and_then(|menu| menu.input.clone())
                .unwrap();
            input.update(cx, |input, cx| input.set_text_selected(" Build ", cx));
            view.submit_core_rename(window, cx);
            assert_eq!(view.menu.page, None);
        })
        .unwrap();
    let (name, label) = cx.update(|cx| {
        let store = cx.global::<Store>();
        let tab = store.get(tab).unwrap();
        (
            tab.location
                .as_ref()
                .and_then(Location::name)
                .map(str::to_owned),
            drawn_label(tab),
        )
    });
    assert_eq!(name.as_deref(), Some("Build"));
    assert_eq!(label, "Build");
}

#[gpui::test]
fn a_split_panes_menu_close_asks_before_it_takes_the_pane_out(cx: &mut TestAppContext) {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let (window, tab) = window_with(cx, panes, false);
    let terminal = id("t2");
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: terminal.clone(),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            assert_eq!(view.menu.page, Some(crate::menu::Page::CoreMenu));
            view.activate_core_menu(Action::Close, window, cx);
            // The menu's Close asks as the shortcut's does, over the same pane.
            assert_eq!(view.menu.page, Some(crate::menu::Page::ConfirmClose));
            assert_eq!(
                view.menu.close.as_ref().unwrap().core_pane(),
                Some((tab, &terminal))
            );
        })
        .unwrap();
    assert_eq!(panes_of(cx, tab), [id("t1"), id("t2")], "nothing yet");
    window
        .update(cx, |view, window, cx| {
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("enter"), window, cx);
            assert!(view.menu.page.is_none(), "the dialog is gone");
        })
        .unwrap();
    assert_eq!(panes_of(cx, tab), [id("t1")]);
}

#[gpui::test]
fn a_cancelled_menu_close_leaves_the_driving_pane_running(cx: &mut TestAppContext) {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let (window, tab) = window_with(cx, panes, false);
    let terminal = id("t2");
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: terminal.clone(),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            view.activate_core_menu(Action::Close, window, cx);
            assert_eq!(view.menu.page, Some(crate::menu::Page::ConfirmClose));
            view.close_confirmation_key(&key("escape"), window, cx);
            assert!(view.menu.page.is_none(), "the dialog is gone");
        })
        .unwrap();
    assert_eq!(panes_of(cx, tab), [id("t1"), id("t2")]);
}

#[gpui::test]
fn without_the_preference_a_menu_close_takes_the_pane_out_at_once(cx: &mut TestAppContext) {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let (window, tab) = window_with(cx, panes, false);
    window
        .update(cx, |view, window, cx| {
            view.config.confirm_close_pane = ClosePrompt::Never;
            let target = Target::Pane {
                tab,
                terminal: id("t2"),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            view.activate_core_menu(Action::Close, window, cx);
            assert!(view.menu.page.is_none(), "no dialog without the preference");
        })
        .unwrap();
    assert_eq!(panes_of(cx, tab), [id("t1")]);
}

#[gpui::test]
fn a_lone_driving_panes_menu_close_asks_before_its_tab_goes(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, Panes::single(id("t1")), false);
    let terminal = id("t1");
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: terminal.clone(),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            view.activate_core_menu(Action::Close, window, cx);
            // The last pane closes with its tab, so the ask covers the tab too.
            assert_eq!(view.menu.page, Some(crate::menu::Page::ConfirmClose));
            view.close_confirmation_key(&key("escape"), window, cx);
            assert!(
                cx.global::<Store>().get(tab).is_some(),
                "cancelling keeps the tab"
            );
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: terminal.clone(),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            view.activate_core_menu(Action::Close, window, cx);
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("enter"), window, cx);
        })
        .unwrap();
    assert!(
        cx.update(|cx| cx.global::<Store>().get(tab).is_none()),
        "the last pane takes its tab with it"
    );
}

#[gpui::test]
fn a_mirror_panes_menu_close_stops_watching_without_asking(cx: &mut TestAppContext) {
    let mut panes = Panes::single(id("m1"));
    panes.split(&id("m1"), Axis::Row, id("m2")).unwrap();
    let (window, tab) = window_with(cx, panes, true);
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: id("m2"),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            view.activate_core_menu(Action::Close, window, cx);
            assert!(
                view.menu.page.is_none(),
                "a mirror ends nothing to ask about"
            );
        })
        .unwrap();
    assert_eq!(panes_of(cx, tab), [id("m1")]);
}

#[gpui::test]
fn a_lone_mirror_panes_menu_close_takes_its_tab(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, Panes::single(id("m1")), true);
    let terminal = id("m1");
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: terminal.clone(),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            view.activate_core_menu(Action::Close, window, cx);
            // The last pane closes with its tab, as the shortcut's close does.
            assert!(
                view.menu.page.is_none(),
                "a mirror ends nothing to ask about"
            );
        })
        .unwrap();
    assert!(
        cx.update(|cx| cx.global::<Store>().get(tab).is_none()),
        "the mirror's last pane takes its tab"
    );
}

#[gpui::test]
fn a_menu_of_a_pane_another_window_closed_does_not_open(cx: &mut TestAppContext) {
    let (window, tab) = window_with(cx, Panes::single(id("t1")), false);
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: id("gone"),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            assert_eq!(view.menu.page, None);
        })
        .unwrap();
}
