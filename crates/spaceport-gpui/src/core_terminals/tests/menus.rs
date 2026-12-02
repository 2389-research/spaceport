// ABOUTME: Checks the herdr-core tab and pane menus: their rows and their arms.
// ABOUTME: Drives the window's own menu state against the app's store.

use crate::{
    SpaceportWindow,
    browser::{Location, Scope, Store, TabId, drawn_label},
    core_terminals::{
        self,
        menu::{Action, Target, clean_name},
    },
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{TestAppContext, WindowHandle, point, px};
use spaceport_backend::TerminalId;
use spaceport_panes::{Axis, Panes};

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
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
fn closing_a_split_pane_from_its_menu_takes_it_out_of_the_tab(cx: &mut TestAppContext) {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let (window, tab) = window_with(cx, panes, false);
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: id("t2"),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            assert_eq!(view.menu.page, Some(crate::menu::Page::CoreMenu));
            view.activate_core_menu(Action::Close, window, cx);
        })
        .unwrap();
    let panes = cx.update(
        |cx| match &cx.global::<Store>().get(tab).unwrap().location {
            Some(Location::CoreTerminal { panes, .. }) => panes.clone(),
            other => panic!("a Core tab, not {other:?}"),
        },
    );
    assert_eq!(panes.len(), 1);
    assert!(panes.contains(&id("t1")));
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
