//! The window's shortcuts and menu commands while a herdr-core pane, or a
//! chat drawn over its pane, holds the keyboard.

use crate::{
    actions::RunCommand,
    browser::{CoreGroupKey, Location, Store, TabId},
    chat::tests::core_panes,
    controls::Command,
    core_terminals::{self, CoreTerminalView, Error, Start, worker::Link},
    sidebar::layout_tests::{fixture_core_window, full_draw},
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

/// A window command that sends Herdr 1 nothing used to end by focusing the
/// window's own handle, which nothing draws over a Herdr 2 tab: the keyboard
/// then sat on no drawn element, and every shortcut and menu command read as
/// unavailable until a Herdr 1 tab was clicked.
#[gpui::test]
fn window_commands_keep_a_focused_core_pane_and_stay_available(cx: &mut TestAppContext) {
    let group = Uuid::from_u128(72);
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
    let (view, cx) = cx.add_window_view(fixture_core_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_join_for_test(no_core);
            assert!(view.show_core_group(&key, cx));
            view.poll_core_terminals(window, cx);
            // Past the handshake, so a command runs to its end.
            let selected = view.selected_endpoint;
            view.endpoints[selected].request_surface_for_test();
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
            view.core_terminals.views.insert((tab, id("t1")), pane);
            view.show_browser_tab(tab, window, cx);
        });
        full_draw(window, cx).clear(cx);
    });
    let commands = [
        Command::ToggleSidebar,
        Command::ToggleSidebar,
        Command::ToggleStatusBar,
        Command::ToggleStatusBar,
    ];
    for command in commands {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.command(command, window, cx));
            full_draw(window, cx).clear(cx);
            assert!(
                view.read(cx).core_terminals.focused(window, cx),
                "{command:?} took the keyboard from the Herdr 2 pane"
            );
            for available in [Command::ToggleSidebar, Command::Tab] {
                assert!(
                    window.is_action_available(&RunCommand { command: available }, cx),
                    "{available:?} unavailable after {command:?}"
                );
            }
        });
    }
}

/// A chat is drawn beside its pane's terminal view, not inside it, so a
/// composer focused over a Herdr 2 pane leaves the pane's own focus handles
/// untouched. A window command that sends Herdr 1 nothing must leave the
/// keyboard with that composer, or it lands on the window's undrawn handle as
/// it did over a bare Herdr 2 pane.
#[gpui::test]
fn window_commands_keep_a_focused_core_chat(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = core_panes::attached(cx);
    let t1 = core_panes::id("t1");
    let driven = cx.update(|_, cx| core_panes::tab(core_panes::DRIVEN, cx));
    let composer = cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            // The chat drawn over the pane in use, whose terminal view is the
            // chat's sibling in the tab rather than its parent.
            assert!(view.core_terminals.set_active(driven, t1.clone(), cx));
            view.draw_core_view_for_test(driven, t1.clone(), cx);
        });
        let focus = view
            .read(cx)
            .core_chat_focus(driven, &t1, window, cx)
            .expect("the chat's composer takes the keyboard");
        window.focus(&focus, cx);
        focus
    });
    for command in [Command::ToggleSidebar, Command::ToggleStatusBar] {
        cx.update(|window, cx| {
            view.read_with(cx, |view, cx| {
                assert!(view.focused_core_chat(window, cx).is_some());
                assert!(
                    !view.core_terminals.focused(window, cx),
                    "the pane's own view holds no keyboard under the chat"
                );
            });
            view.update(cx, |view, cx| view.command(command, window, cx));
            full_draw(window, cx).clear(cx);
            assert!(
                composer.is_focused(window),
                "{command:?} took the keyboard from the chat over the Herdr 2 pane"
            );
        });
    }
}
