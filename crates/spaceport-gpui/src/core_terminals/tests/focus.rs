// ABOUTME: Checks which pane a herdr-core reveal may take the keyboard from.
// ABOUTME: Covers the pane another window closed, and a tab shown behind a dialog.

use crate::{
    browser::{CoreGroupKey, Location, Store, TabId},
    core_terminals::{
        self, CoreTerminalView, Error, Start, keyboard_free, reveal_allowed, worker::Link,
    },
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{AppContext as _, TestAppContext};
use spaceport_backend::TerminalId;
use spaceport_core_client::wire::Doc;
use spaceport_panes::Panes;
use uuid::Uuid;

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn no_core(_: Start) -> Result<spaceport_core_client::CoreBackend, Error> {
    Err(Error::NotInstalled)
}

#[gpui::test]
fn a_waiting_pane_takes_the_keyboard_only_while_nothing_newer_holds_it(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let window = cx.focus_handle();
        let picker = cx.focus_handle();
        assert!(keyboard_free(None, &window));
        assert!(keyboard_free(Some(&window), &window));
        assert!(!keyboard_free(Some(&picker), &window));
    });
}

/// The view of the pane another window closed still holds the keyboard until
/// the window lets it go; anything else it meets is newer than the reveal.
#[gpui::test]
fn a_reveal_takes_the_keyboard_from_the_view_that_went_and_no_other(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let window = cx.focus_handle();
        let gone = cx.focus_handle();
        let dialog = cx.focus_handle();
        assert!(reveal_allowed(None, &window, &gone));
        assert!(reveal_allowed(Some(&window), &window, &gone));
        assert!(reveal_allowed(Some(&gone), &window, &gone));
        assert!(!reveal_allowed(Some(&dialog), &window, &gone));
    });
}

/// A dialog open over a Core tab keeps the keyboard it was given, however
/// the tab is shown behind it and whatever the next tick finds.
#[gpui::test]
fn a_dialog_keeps_the_keyboard_when_a_core_tab_is_shown_behind_it(cx: &mut TestAppContext) {
    let group = Uuid::from_u128(71);
    let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
    let tab: TabId = cx.update(|cx| {
        core_terminals::set_document_for_test_as(
            cx,
            "hub-a",
            Doc {
                value: serde_json::json!({"schema_version":1,"workspaces":[
                    {"id":group,"label":"Core group"}
                ]}),
                version: 3,
            },
        );
        Store::update(cx, |store| {
            store.open_core(
                &key,
                Some(Location::CoreTerminal {
                    panes: Panes::single(id("t1")),
                    observe: false,
                    name: None,
                }),
            )
        })
        .unwrap()
    });
    let window = cx.add_window(fixture_core_window);
    window
        .update(cx, |view, window, cx| {
            view.core_terminals.hub.set_join_for_test(no_core);
            assert!(view.show_core_group(&key, cx));
            view.poll_core_terminals(window, cx);
            let pane = cx.new(|cx| {
                CoreTerminalView::new(
                    id("t1"),
                    Link::for_test(),
                    view.core_look(),
                    view.painter.clone(),
                    false,
                    cx,
                )
            });
            view.core_terminals
                .views
                .insert((tab, id("t1")), pane.clone());
            // The user opens the Core workspace dialog: its field holds the
            // keyboard the pane would otherwise take.
            view.open_core_workspace_dialog(window, cx);
            assert!(view.menu.focus.is_focused(window));
            view.show_browser_tab(tab, window, cx);
            assert!(
                view.menu.focus.is_focused(window),
                "showing the tab leaves the dialog the keyboard"
            );
            assert!(!pane.read(cx).focus_handle().is_focused(window));
            assert_eq!(
                view.core_terminals.focus_wanted, None,
                "no deferred steal once the dialog closes"
            );
            // The tick does not take it either.
            view.poll_core_terminals(window, cx);
            assert!(
                view.menu.focus.is_focused(window),
                "the tick leaves the dialog the keyboard"
            );
        })
        .unwrap();
}
