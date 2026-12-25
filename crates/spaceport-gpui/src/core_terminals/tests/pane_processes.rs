// ABOUTME: Checks the pane menu's process page over a herdr-core pane.
// ABOUTME: Drives the row that offers it and the page it opens for that pid.

use crate::{
    SpaceportWindow,
    browser::{Location, Scope, Store, TabId},
    core_terminals::menu::{Action, Target},
    pane_menu::PaneProcesses,
    processes::{Command, Entry, Identity, Listing, Row, Update, Watch},
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_panes::Panes;
use std::collections::BTreeMap;

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn info(name: &str, pid: Option<u32>) -> TerminalInfo {
    TerminalInfo {
        agent: spaceport_client::protocol::AgentStatus::Unknown,
        child_agents: None,
        cwd: None,
        foreground: None,
        id: id(name),
        labels: BTreeMap::new(),
        name: Some(name.to_owned()),
        pid,
        state: RunState::Running,
        title: None,
    }
}

/// Opens one herdr-core tab of `panes` in `view`, as a restored tab is: the
/// store keeps its tree, and the window the pane in use.
fn open_tab(
    cx: &mut VisualTestContext,
    view: &Entity<SpaceportWindow>,
    panes: Panes,
    observe: bool,
) -> TabId {
    let active = panes.first().clone();
    let tab = cx
        .update(|_, cx| {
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
    cx.update(|window, cx| {
        view.update(cx, |view, _| {
            view.core_terminals
                .tabs
                .insert(tab, crate::core_terminals::TabPanes::new(active));
        });
        window.draw(cx).clear(cx);
    });
    tab
}

fn row(pid: u32, depth: usize) -> Row {
    Row {
        entry: Entry {
            identity: Identity { pid, started: 1 },
            parent: None,
            name: format!("proc{pid}"),
            command: format!("proc{pid} --flag"),
            cpu: Some(1.5),
            memory: 3 << 20,
        },
        depth,
        foreground: pid == 20,
    }
}

fn listing(pids: &[(u32, usize)]) -> Update {
    Update::Listing(Ok(Listing {
        rows: pids.iter().map(|(pid, depth)| row(*pid, *depth)).collect(),
        hidden: 0,
        cpu: 4.5,
        memory: 9 << 20,
    }))
}

#[gpui::test]
fn a_core_panes_menu_offers_its_processes_only_with_a_pid_to_root_them(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    let tab = open_tab(cx, &view, Panes::single(id("t1")), false);
    let target = Target::Pane {
        tab,
        terminal: id("t1"),
    };
    // A terminal the core reported no pid for has ended: no tree to show.
    let before = cx.update(|_, cx| view.read(cx).core_menu_actions(&target, cx));
    assert!(!before.contains(&Action::Processes), "{before:?}");
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.core_terminals.infos.insert(info("t1", Some(4242)));
        })
    });
    // Where Herdr's own pane menu lists them: last of what acts on the pane,
    // before the rows that only close or watch. Asserted by membership and
    // order, not the whole list, so a sibling lane adding a row lands
    // elsewhere (the parallel-PR rule).
    let actions = cx.update(|_, cx| view.read(cx).core_menu_actions(&target, cx));
    assert!(actions.contains(&Action::Processes), "{actions:?}");
    let processes = actions
        .iter()
        .position(|a| *a == Action::Processes)
        .unwrap();
    let mirror = actions.iter().position(|a| *a == Action::Mirror).unwrap();
    let close = actions.iter().position(|a| *a == Action::Close).unwrap();
    assert!(processes < mirror && processes < close, "{actions:?}");
}

#[gpui::test]
fn a_tab_or_a_mirror_offers_no_processes(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    let tab = open_tab(cx, &view, Panes::single(id("t1")), true);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.core_terminals.infos.insert(info("t1", Some(4242)));
        })
    });
    cx.update(|_, cx| {
        for target in [
            Target::Tab(tab),
            Target::Pane {
                tab,
                terminal: id("t1"),
            },
        ] {
            assert!(
                !view
                    .read(cx)
                    .core_menu_actions(&target, cx)
                    .contains(&Action::Processes),
                "{target:?}"
            );
        }
    });
}

#[gpui::test]
fn the_menu_opens_the_pane_menus_process_page_over_the_core_terminal(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    let tab = open_tab(cx, &view, Panes::single(id("t1")), false);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.core_terminals.infos.insert(info("t1", Some(4242)));
        })
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_core_menu(
                Target::Pane {
                    tab,
                    terminal: id("t1"),
                },
                point(px(10.), px(10.)),
                window,
                cx,
            );
            view.activate_core_menu(Action::Processes, window, cx);
            assert_eq!(view.menu.page, Some(crate::menu::Page::PaneProcesses));
            assert!(view.menu.processes.is_some());
        });
        window.draw(cx).clear(cx);
    });
    assert!(
        cx.debug_bounds("pane-processes-end").is_some(),
        "the page is the pane menu's"
    );
}

#[gpui::test]
fn the_page_lists_and_ends_the_tree_under_the_core_terminal(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    let tab = open_tab(cx, &view, Panes::single(id("t1")), false);
    cx.simulate_resize(size(px(900.), px(700.)));
    let (watch, updates, commands) = Watch::fake();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_core_menu(
                Target::Pane {
                    tab,
                    terminal: id("t1"),
                },
                point(px(10.), px(10.)),
                window,
                cx,
            );
            view.show_processes(
                PaneProcesses::core(watch, tab, id("t1"), "build".into()),
                cx,
            );
        });
        window.draw(cx).clear(cx);
    });
    updates.send(listing(&[(10, 0), (20, 1)])).unwrap();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.poll_pane_processes(cx));
        window.draw(cx).clear(cx);
    });
    for selector in ["pane-process-0", "pane-process-1"] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    // The pane's own process ends with the pane, so choosing it chooses nothing.
    let root_center = cx.debug_bounds("pane-process-0").unwrap().center();
    cx.simulate_click(root_center, Modifiers::default());
    let end = cx.debug_bounds("pane-processes-end").unwrap().center();
    cx.simulate_click(end, Modifiers::default());
    assert_ne!(
        cx.update(|_, cx| view.read(cx).menu.page),
        Some(crate::menu::Page::KillProcesses),
        "nothing was chosen"
    );
    // The foreground job under it is the row the page ends.
    let job = cx.debug_bounds("pane-process-1").unwrap().center();
    cx.simulate_click(job, Modifiers::default());
    let end = cx.debug_bounds("pane-processes-end").unwrap().center();
    cx.simulate_click(end, Modifiers::default());
    assert_eq!(
        cx.update(|_, cx| view.read(cx).menu.page),
        Some(crate::menu::Page::KillProcesses)
    );
    let confirm = cx.debug_bounds("pane-processes-confirm").unwrap().center();
    cx.simulate_click(confirm, Modifiers::default());
    assert_eq!(
        commands.try_recv().unwrap(),
        Command::Kill(vec![Identity {
            pid: 20,
            started: 1
        }])
    );
}

#[gpui::test]
fn a_tab_that_no_longer_shows_the_terminal_stops_the_list(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    let tab = open_tab(cx, &view, Panes::single(id("t1")), false);
    cx.simulate_resize(size(px(900.), px(700.)));
    let (watch, updates, commands) = Watch::fake();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_core_menu(
                Target::Pane {
                    tab,
                    terminal: id("t1"),
                },
                point(px(10.), px(10.)),
                window,
                cx,
            );
            view.show_processes(
                PaneProcesses::core(watch, tab, id("t1"), "build".into()),
                cx,
            );
        });
        window.draw(cx).clear(cx);
    });
    updates.send(listing(&[(10, 0), (20, 1)])).unwrap();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.poll_pane_processes(cx));
        window.draw(cx).clear(cx);
    });
    let job = cx.debug_bounds("pane-process-1").unwrap().center();
    cx.simulate_click(job, Modifiers::default());
    let end = cx.debug_bounds("pane-processes-end").unwrap().center();
    cx.simulate_click(end, Modifiers::default());
    assert_eq!(
        cx.update(|_, cx| view.read(cx).menu.page),
        Some(crate::menu::Page::KillProcesses)
    );
    // Another window closes the tab, so the page names a pane that is gone: it
    // neither ends the chosen rows nor keeps listing.
    cx.update(|_, cx| Store::update(cx, |store| store.close(tab)));
    let confirm = cx.debug_bounds("pane-processes-confirm").unwrap().center();
    cx.simulate_click(confirm, Modifiers::default());
    assert!(commands.try_recv().is_err());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.poll_pane_processes(cx);
            assert_eq!(
                view.menu.page,
                Some(crate::menu::Page::PaneProcesses),
                "the confirmation closes with the refusal"
            );
        });
        window.draw(cx).clear(cx);
    });
    assert!(
        cx.debug_bounds("pane-processes-status").is_some(),
        "the refusal reads on the page"
    );
}
