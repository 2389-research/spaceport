//! Checks that closing a herdr-core pane asks first, as a Herdr pane's does.
//! The panes live in the window, so a cancelled close leaves them running.

use super::*;
use crate::{
    browser::{CoreGroupKey, Location, Store, TabId},
    core_terminals::{self, Start},
    sidebar::layout_tests::fixture_core_window,
};
use spaceport_backend::TerminalId;
use spaceport_core_client::wire::Doc;
use spaceport_panes::{Axis, Panes};
use uuid::Uuid;

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn no_core(_: Start) -> Result<spaceport_core_client::CoreBackend, core_terminals::Error> {
    Err(core_terminals::Error::NotInstalled)
}

fn split(names: &[&str]) -> Panes {
    let mut panes = Panes::single(id(names[0]));
    for pair in names.windows(2) {
        panes.split(&id(pair[0]), Axis::Row, id(pair[1])).unwrap();
    }
    panes
}

/// The key the dialog's own handler reads, as the window's keys deliver it.
fn key(typed: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(typed).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

/// A window on one Core group whose tab holds `panes`, each with a view, the
/// first holding the keyboard, and no Core answering.
fn core_window(
    cx: &mut TestAppContext,
    panes: Panes,
    observe: bool,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext, TabId) {
    let group = Uuid::from_u128(91);
    let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
    cx.update(|cx| {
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
    });
    let terminals: Vec<TerminalId> = panes.terminals().into_iter().cloned().collect();
    let tab = cx
        .update(|cx| {
            Store::update(cx, |store| {
                store.open_core(
                    &key,
                    Some(Location::CoreTerminal {
                        panes,
                        observe,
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
            for terminal in terminals {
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

/// The confirmation the window is showing, which must name the Core pane.
fn asking(view: &SpaceportWindow, tab: TabId, terminal: &TerminalId) -> CloseConfirmation {
    assert_eq!(view.menu.page, Some(Page::ConfirmClose));
    let close = view.menu.close.clone().unwrap();
    assert_eq!(
        close.target,
        CloseTarget::Core {
            owner: Some("hub-a".to_owned()),
            tab,
            terminal: terminal.clone(),
        }
    );
    close
}

#[gpui::test]
fn cmd_w_on_a_core_pane_asks_before_closing_it(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["t1", "t2"]), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert_eq!(view.config.confirm_close_pane, ClosePrompt::Always);
            // The command Cmd-W runs, with the pane in use holding the keys.
            view.command(Command::ClosePane, window, cx);
            let close = asking(view, tab, &id("t1"));
            assert!(close.closes_pane(), "a Core pane asks as Herdr panes do");
            assert_eq!(
                view.close_warning(&close, cx).as_deref(),
                Some("Spaceport can't tell whether anything is still running here."),
                "nothing has reported on the terminal yet"
            );
            assert_eq!(
                close.focused(),
                CloseStop::Cancel,
                "Cancel is the safe default"
            );
        })
    });
    assert_eq!(
        panes_of(cx, tab),
        [id("t1"), id("t2")],
        "nothing closed yet"
    );
}

#[gpui::test]
fn cancelling_the_core_close_leaves_the_pane_running(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["t1", "t2"]), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t1"));
            view.close_confirmation_key(&key("escape"), window, cx);
            assert!(view.menu.page.is_none(), "the dialog is gone");
        })
    });
    assert_eq!(panes_of(cx, tab), [id("t1"), id("t2")]);
    assert!(
        !cx.update(|_, cx| cx.global::<Store>().has_ending()),
        "a cancelled close ends no terminal"
    );
    cx.update(|window, cx| {
        assert_eq!(
            view.read(cx).core_terminals.focused_pane(window, cx),
            Some((tab, id("t1"))),
            "the pane it asked about keeps the keys"
        )
    });
}

#[gpui::test]
fn cancelling_returns_to_the_current_view_of_the_same_pane(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["t1", "t2"]), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t1"));
            view.draw_core_view_for_test(tab, id("t1"), cx);
            assert!(view.core_terminals.set_active(tab, id("t2"), cx));
            view.close_confirmation_key(&key("escape"), window, cx);
            assert_eq!(
                view.core_terminals.focused_pane(window, cx),
                Some((tab, id("t1")))
            );
        })
    });
}

#[gpui::test]
fn cancelling_after_the_pane_ends_focuses_its_active_neighbor(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["t1", "t2", "t3"]), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::FocusRight, window, cx);
            view.command(Command::FocusRight, window, cx);
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t3"));
            // Remove the view and choose its neighbor as a process exit does.
            assert!(view.close_core_pane(tab, &id("t3"), window, cx).is_some());
            view.close_confirmation_key(&key("enter"), window, cx);
            assert_eq!(
                view.core_terminals.focused_pane(window, cx),
                Some((tab, id("t2")))
            );
        })
    });
}

#[gpui::test]
fn cancelling_after_the_owning_tab_closes_focuses_the_window(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, Panes::single(id("t1")), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t1"));
            Store::update(cx, |store| store.close(tab));
            view.close_confirmation_key(&key("escape"), window, cx);
            assert!(view.focus.is_focused(window));
        })
    });
}

#[gpui::test]
fn confirming_the_core_close_takes_only_that_pane_out_of_the_tab(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["t1", "t2"]), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t1"));
            // Tab walks Cancel -> checkbox -> Close; Enter on Close confirms.
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("enter"), window, cx);
            assert!(view.menu.page.is_none());
        })
    });
    assert_eq!(panes_of(cx, tab), [id("t2")], "only the closed pane goes");
    assert!(
        !cx.update(|_, cx| cx.global::<Store>().has_ending()),
        "the tab keeps a pane, so it closes nothing else"
    );
    cx.update(|window, cx| {
        assert_eq!(
            view.read(cx).core_terminals.focused_pane(window, cx),
            Some((tab, id("t2"))),
            "the pane the close leaves keeps the keys"
        )
    });
}

#[gpui::test]
fn a_core_tab_asks_before_its_last_pane_closes_the_tab(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, Panes::single(id("t1")), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t1"));
            view.close_confirmation_key(&key("escape"), window, cx);
        })
    });
    assert_eq!(panes_of(cx, tab), [id("t1")], "cancelling keeps the tab");

    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t1"));
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("enter"), window, cx);
        })
    });
    assert!(
        cx.update(|_, cx| cx.global::<Store>().get(tab).is_none()),
        "the last pane closes its tab"
    );
    assert!(
        cx.update(|_, cx| cx.global::<Store>().has_ending()),
        "the tab's terminal is queued to end"
    );
}

#[gpui::test]
fn without_the_preference_a_core_pane_closes_at_once(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["t1", "t2"]), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.config.confirm_close_pane = ClosePrompt::Never;
            view.command(Command::ClosePane, window, cx);
            assert!(view.menu.page.is_none(), "no dialog without the preference");
        })
    });
    assert_eq!(panes_of(cx, tab), [id("t2")]);
    cx.update(|window, cx| {
        assert_eq!(
            view.read(cx).core_terminals.focused_pane(window, cx),
            Some((tab, id("t2"))),
            "an immediate close leaves the keys in the pane beside it"
        )
    });
}

#[gpui::test]
fn only_when_busy_is_offered_and_moves_nothing_until_the_close_goes(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["t1", "t2"]), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t1"));
            assert!(!view.menu.close.as_ref().unwrap().only_when_busy);
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("space"), window, cx);
            assert!(view.menu.close.as_ref().unwrap().only_when_busy);
            assert_eq!(view.menu.page, Some(Page::ConfirmClose));
            assert_eq!(
                view.config.confirm_close_pane,
                ClosePrompt::Always,
                "nothing saved mid-dialog"
            );
        })
    });
    assert_eq!(panes_of(cx, tab), [id("t1"), id("t2")]);
}

#[gpui::test]
fn a_mirror_stops_watching_without_asking(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["m1", "m2"]), true);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            assert!(
                view.menu.page.is_none(),
                "a mirror ends nothing to ask about"
            );
        })
    });
    assert_eq!(panes_of(cx, tab), [id("m2")]);
}

#[gpui::test]
fn a_close_of_a_pane_another_window_removed_refuses_and_says_so(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["t1", "t2"]), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.command(Command::ClosePane, window, cx))
    });
    // Another window takes the pane out of the tab while the dialog is open.
    cx.update(|_, cx| {
        Store::update(cx, |store| {
            store.edit_panes(tab, |panes| panes.remove(&id("t1")));
        });
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert_eq!(view.send_close(window, cx), None);
            assert!(
                view.menu.close.as_ref().unwrap().error.is_some(),
                "the dialog keeps the refusal in view"
            );
            // The window has not yet polled away the old view.
            view.close_confirmation_key(&key("escape"), window, cx);
            assert_eq!(
                view.core_terminals.focused_pane(window, cx),
                Some((tab, id("t2")))
            );
        })
    });
    assert_eq!(panes_of(cx, tab), [id("t2")]);
}

#[gpui::test]
fn only_when_busy_is_not_saved_when_no_core_ends_the_terminal(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, split(&["t1", "t2"]), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t1"));
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("space"), window, cx);
            assert!(view.menu.close.as_ref().unwrap().only_when_busy);
            // No Core answers this window, so the pane closes here and its
            // terminal is never told to end. The choice to stop asking would
            // then hide that from every close after it.
            assert_eq!(view.send_close(window, cx), None);
            assert!(view.menu.page.is_none(), "the dialog still closes");
        })
    });
    assert_eq!(panes_of(cx, tab), [id("t2")], "the pane still closes here");
}

#[gpui::test]
fn only_when_busy_is_saved_when_the_tab_close_queues_the_end(cx: &mut TestAppContext) {
    let (view, cx, tab) = core_window(cx, Panes::single(id("t1")), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("t1"));
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("space"), window, cx);
            // The last pane closes its tab, and the store ends the terminal it
            // proved, retrying until the Core takes it.
            assert_eq!(
                view.send_close(window, cx),
                Some(Preference::ConfirmClosePane(ClosePrompt::WhenBusy))
            );
        })
    });
    assert!(
        cx.update(|_, cx| cx.global::<Store>().get(tab).is_none()),
        "the last pane closes its tab"
    );
    assert!(
        cx.update(|_, cx| cx.global::<Store>().has_ending()),
        "its terminal is queued to end"
    );
}

#[gpui::test]
fn only_when_busy_is_not_saved_for_a_terminal_the_store_cannot_end(cx: &mut TestAppContext) {
    // A Core may name a pane the store does not end by address: closing its
    // tab leaves that terminal running, so the next close still asks.
    let (view, cx, tab) = core_window(cx, Panes::single(id("pane-a")), false);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::ClosePane, window, cx);
            asking(view, tab, &id("pane-a"));
            view.close_confirmation_key(&key("tab"), window, cx);
            view.close_confirmation_key(&key("space"), window, cx);
            assert_eq!(view.send_close(window, cx), None);
        })
    });
    assert!(
        cx.update(|_, cx| cx.global::<Store>().get(tab).is_none()),
        "the last pane still closes its tab"
    );
    assert!(!cx.update(|_, cx| cx.global::<Store>().has_ending()));
}
