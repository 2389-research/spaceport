// ABOUTME: Checks that Cmd-W on a driving herdr-core pane asks before it ends.
// ABOUTME: Checks that a held key's repeats cannot close the pane behind the dialog.

use super::scripted_core;
use crate::{
    RunCommand, SpaceportWindow,
    browser::{CoreGroupKey, Location, Store, TabId},
    controls::Command,
    core_terminals::{self, Start, tabs::ending::PANE_DISPATCHES},
    menu::Page,
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{
    Entity, KeyDownEvent, KeyUpEvent, Keystroke, PlatformInput, TestAppContext, VisualTestContext,
};
use spaceport_backend::TerminalId;
use spaceport_core_client::wire::Doc;
use spaceport_panes::{Axis, Panes};
use uuid::Uuid;

const HUB: &str = "hub-cmd-w";

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn no_core(_: Start) -> Result<spaceport_core_client::CoreBackend, core_terminals::Error> {
    Err(core_terminals::Error::NotInstalled)
}

/// Holds the pane-dispatch capture open across the keys a test presses, so
/// nothing can send an ending between one assertion and the next.
struct Captured;

impl Captured {
    fn open() -> Self {
        assert!(PANE_DISPATCHES.replace(Some(Vec::new())).is_none());
        Self
    }

    /// What was dispatched so far, leaving the capture open.
    fn since(&mut self) -> Vec<(String, TerminalId)> {
        PANE_DISPATCHES
            .replace(Some(Vec::new()))
            .unwrap_or_default()
    }
}

impl Drop for Captured {
    fn drop(&mut self) {
        PANE_DISPATCHES.set(None);
    }
}

/// The key the window's own handlers read.
fn key(typed: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(typed).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

/// The panes `tab` holds, as the store has them.
fn panes_of(cx: &mut VisualTestContext, tab: TabId) -> Vec<TerminalId> {
    cx.update(
        |_, cx| match &cx.global::<Store>().get(tab).unwrap().location {
            Some(Location::CoreTerminal { panes, .. }) => {
                panes.terminals().into_iter().cloned().collect()
            }
            other => panic!("a Core tab, not {other:?}"),
        },
    )
}

/// A window on one Core group whose tab holds two panes, both with a view and
/// the first holding the keyboard, with no Core answering: a driving tab, and
/// the keys the window's own bindings deliver.
fn two_pane_window(
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext, TabId) {
    cx.update(crate::bind_keys);
    let group = Uuid::from_u128(961);
    let key = CoreGroupKey::new(HUB, None, "spaceport", group).unwrap();
    cx.update(|cx| {
        core_terminals::set_document_for_test_as(
            cx,
            HUB,
            Doc {
                value: serde_json::json!({"schema_version":1,"workspaces":[
                    {"id":group,"label":"Core group"}
                ]}),
                version: 3,
            },
        );
    });
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let tab = cx
        .update(|cx| {
            Store::update(cx, |store| {
                store.open_core(
                    &key,
                    Some(Location::CoreTerminal {
                        panes,
                        observe: false,
                        name: None,
                    }),
                )
            })
        })
        .unwrap();
    let (view, cx) = cx.add_window_view(fixture_core_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_join_for_test(no_core);
            assert!(view.show_core_group(&key, cx));
            view.poll_core_terminals(window, cx);
            for terminal in [id("t1"), id("t2")] {
                view.draw_core_view_for_test(tab, terminal, cx);
            }
            view.show_browser_tab(tab, window, cx);
            assert!(
                view.core_terminals.focused_pane(window, cx).is_some(),
                "the Core pane holds the keyboard"
            );
        });
    });
    (view, cx, tab)
}

#[gpui::test]
fn cmd_w_on_a_multi_pane_core_tab_asks_and_a_held_repeat_ends_nothing(cx: &mut TestAppContext) {
    let (view, cx, tab) = two_pane_window(cx);
    let (backend, _peer) = scripted_core::connect(HUB);
    view.update(cx, |view, _| {
        view.core_terminals.hub.set_backend_for_test(backend)
    });
    let shortcut = crate::controls::platform_default("cmd-w");
    let mut captured = Captured::open();
    cx.update(|window, cx| {
        assert!(
            window.is_action_available(
                &RunCommand {
                    command: Command::ClosePane,
                },
                cx,
            ),
            "Cmd-W reaches the window"
        );
    });
    cx.simulate_keystrokes(shortcut);
    assert!(
        captured.since().is_empty(),
        "Cmd-W ended a pane without asking"
    );
    view.update(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::ConfirmClose));
        assert_eq!(
            view.menu.close.as_ref().unwrap().core_pane(),
            Some((tab, &id("t1"))),
            "the dialog asks about the pane in use"
        );
    });
    assert_eq!(panes_of(cx, tab), [id("t1"), id("t2")], "nothing closed");
    // The repeats a held key sends, and its release, cannot close what the
    // dialog asks about.
    for _ in 0..3 {
        cx.update(|window, cx| {
            let _ = window.dispatch_event(
                PlatformInput::KeyDown(KeyDownEvent {
                    is_held: true,
                    ..key(shortcut)
                }),
                cx,
            );
        });
    }
    cx.update(|window, cx| {
        let _ = window.dispatch_event(
            PlatformInput::KeyUp(KeyUpEvent {
                keystroke: Keystroke::parse(shortcut).unwrap(),
            }),
            cx,
        );
    });
    assert!(captured.since().is_empty(), "a held repeat ended a pane");
    view.update(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::ConfirmClose), "still asking");
    });
    assert_eq!(panes_of(cx, tab), [id("t1"), id("t2")], "nothing closed");
}
