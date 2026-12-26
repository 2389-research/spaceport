// ABOUTME: Exercises chat targets owned by isolated herdr-core pane fixtures.
// ABOUTME: Checks mirror visibility, pane focus, and CLI targeting.
//! Chats in herdr-core panes, attached in a headless window: a mirror tab
//! shows none, a click moves the pane in use without a Herdr connection,
//! and the CLI's default pane is the herdr-core chat holding the keyboard.

use super::{overlay::open, *};
use crate::{
    SpaceportWindow,
    browser::{Location, Store, TabId},
    chat::core_pane::key,
    sidebar::layout_tests::full_draw,
};
use gpui::{App, Entity, TestAppContext, VisualTestContext};
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_client::{ConnectTarget, protocol::AgentStatus};
use spaceport_panes::Panes;
use std::collections::BTreeMap;

pub(crate) fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn info(name: &str, endpoint: Option<&str>) -> TerminalInfo {
    TerminalInfo {
        agent: AgentStatus::Unknown,
        close_status: None,
        cwd: None,
        foreground: None,
        id: id(name),
        labels: endpoint
            .map(|endpoint| {
                BTreeMap::from([(
                    spaceport_chat_protocol::TOKEN.to_owned(),
                    endpoint.to_owned(),
                )])
            })
            .unwrap_or_default(),
        name: None,
        pid: None,
        state: RunState::Running,
        title: None,
    }
}

/// The fixture's tab that drives its terminals, or its mirror.
pub(crate) fn tab(mirror: bool, cx: &App) -> TabId {
    let tab = cx.global::<Store>().tabs().find(|tab| {
        matches!(&tab.location, Some(Location::CoreTerminal { observe, .. }) if *observe == mirror)
    });
    tab.unwrap().id
}

pub(crate) const DRIVEN: bool = false;
const MIRROR: bool = true;

/// The endpoint the fixture's chat reports, so its target is found.
const ENDPOINT: &str = "fedcba9876543210fedcba9876543210";

/// A terminal this Core added on the machine `box`.
const MACHINE: &str = "box/t7";
/// This machine's own terminal, which shares its local id and runs no chat.
const LOCAL: &str = "t7";

/// The name the stand-in shell is spawned with, as `core_terminals`'
/// fallback has it.
const SHELL: &str = "herdr-ui";

/// A window whose only chat runs in herdr-core terminal t1, split beside a
/// shell in t2 that is in use, with a mirror tab of t1; the chat attached to
/// `program`.
pub(crate) fn attached(
    cx: &mut TestAppContext,
) -> (
    Entity<SpaceportWindow>,
    Peer,
    Program,
    &mut VisualTestContext,
) {
    attached_with(cx, Opened::StandIn)
}

/// `attached` with Core on and the driving tab opened in the workspace the
/// window shows, so the window draws the chat's pane and its composer joins
/// the keys it dispatches. Unix-only with its one caller, which drives a
/// scripted Core.
#[cfg(unix)]
pub(crate) fn attached_drawn(
    cx: &mut TestAppContext,
) -> (
    Entity<SpaceportWindow>,
    Peer,
    Program,
    &mut VisualTestContext,
) {
    cx.update(|cx| crate::core_feature::install(true, cx));
    attached_with(cx, Opened::Drawn)
}

/// Where the driving tab is filed: [`show_for_test`]'s stand-in scope, which
/// no window shows, or the workspace key this window draws.
#[derive(Clone, Copy)]
enum Opened {
    StandIn,
    #[cfg(unix)]
    Drawn,
}

/// `attached` with the driving tab holding a machine's terminal `box/t7`
/// beside the local `t7` that shares its local id, and a mirror of the
/// machine's.
pub(crate) fn attached_machine(
    cx: &mut TestAppContext,
) -> (
    Entity<SpaceportWindow>,
    Peer,
    Program,
    &mut VisualTestContext,
) {
    let mut panes = Panes::single(id(MACHINE));
    panes
        .split(&id(MACHINE), spaceport_panes::Axis::Row, id(LOCAL))
        .unwrap();
    let infos = vec![info(MACHINE, Some(ENDPOINT)), info(LOCAL, None)];
    attached_panes(cx, Opened::StandIn, panes, infos, id(LOCAL))
}

fn attached_with(
    cx: &mut TestAppContext,
    opened: Opened,
) -> (
    Entity<SpaceportWindow>,
    Peer,
    Program,
    &mut VisualTestContext,
) {
    let mut panes = Panes::single(id("t1"));
    panes
        .split(&id("t1"), spaceport_panes::Axis::Row, id("t2"))
        .unwrap();
    let infos = vec![info("t1", Some(ENDPOINT)), info("t2", None)];
    attached_panes(cx, opened, panes, infos, id("t2"))
}

/// The window `opened` with `panes` driven as the herdr-core terminals
/// `infos`, its pane `active` in use, and the chat in its first pane attached
/// to a scripted program.
fn attached_panes(
    cx: &mut TestAppContext,
    opened: Opened,
    panes: Panes,
    infos: Vec<TerminalInfo>,
    active: TerminalId,
) -> (
    Entity<SpaceportWindow>,
    Peer,
    Program,
    &mut VisualTestContext,
) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let chat = panes.first().clone();
    view.update(cx, |view, cx| {
        // The fixture's Herdr pane runs no chat here.
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        snapshot.agents[0].tokens.clear();
        let driven = match opened {
            Opened::StandIn => view.core_terminals.show_for_test(panes, false, infos, cx),
            #[cfg(unix)]
            Opened::Drawn => {
                let (scope, workspace) = view.active_browser_key(cx).unwrap();
                let location = Location::CoreTerminal {
                    panes: panes.clone(),
                    observe: false,
                    name: None,
                };
                let tab = Store::update(cx, |store| {
                    store.open(scope, &workspace, Some(location), None)
                })
                .unwrap();
                view.core_terminals.adopt_for_test(tab, &panes, infos);
                tab
            }
        };
        view.core_terminals.set_active(driven, active, cx);
        view.core_terminals
            .show_for_test(Panes::single(chat.clone()), true, Vec::new(), cx);
    });
    let path = program.path.clone();
    let poll = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.poll_chats_with(
                    &mut |_, since| {
                        crate::chat::link::Link::start(path.clone(), since).map_err(Error::from)
                    },
                    window,
                    cx,
                );
            });
            full_draw(window, cx).clear(cx);
        });
    };
    poll(cx);
    let (mut stream, _) = program.accept();
    send(&mut stream, &welcome());
    send(
        &mut stream,
        &snapshot(cursor(1, 0), vec![agent(1, "Ready.")]),
    );
    wait_until(|| {
        poll(cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane(&key(&chat))
                .is_some_and(|chat| chat.available() && chat.composer.is_some())
        })
    });
    (view, stream, program, cx)
}

#[gpui::test]
fn only_the_tab_that_drives_the_terminal_gives_its_chat_the_keyboard(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = attached(cx);
    cx.update(|window, cx| {
        let view = view.read(cx);
        assert_eq!(
            view.chats
                .pane(&key(&id("t1")))
                .map(|chat| &chat.target.surface),
            Some(&Surface::Core(id("t1")))
        );
        assert!(
            view.core_chat_focus(tab(DRIVEN, cx), &id("t1"), window, cx)
                .is_some()
        );
        // A mirror only watches: no composer, no permission buttons.
        assert!(
            view.core_chat_focus(tab(MIRROR, cx), &id("t1"), window, cx)
                .is_none()
        );
        assert!(view.core_terminals.drives(tab(DRIVEN, cx), cx));
        assert!(!view.core_terminals.drives(tab(MIRROR, cx), cx));
    });
}

#[gpui::test]
fn a_click_on_a_core_chat_moves_the_pane_in_use_without_herdr(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = attached(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            // No Herdr frame is ready for input.
            view.live.surface = None;
            assert!(!view.input_ready());
            assert_eq!(
                view.core_terminals.chat_split_at(tab(DRIVEN, cx), cx),
                Some(id("t2"))
            );
            // What a click on the chat runs.
            view.focus_chat(&key(&id("t1")), window, cx);
            assert_eq!(
                view.core_terminals.chat_split_at(tab(DRIVEN, cx), cx),
                Some(id("t1"))
            );
        });
    });
}

#[gpui::test]
fn a_chat_in_the_stand_in_shell_is_a_target(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = attached(cx);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            // No Herdr 1 is installed and an earlier launch's shell still
            // runs: herdr-core lists it under an address and the stand-in
            // holds it, with the chat the shell reports a label for.
            view.show_core_shell_for_test(info(SHELL, Some(ENDPOINT)), cx);
            assert!(
                view.core_chat_targets(cx)
                    .iter()
                    .any(|target| target.surface == Surface::Core(id(SHELL))),
                "the shell is no tab, so its chat is found through the panes"
            );
        });
    });
}

#[gpui::test]
fn the_default_pane_is_the_core_chat_holding_the_keyboard(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = attached(cx);
    cx.update(|window, cx| {
        assert_eq!(view.read(cx).focused_core_chat_key(window, cx), None);
        let focus = view
            .read(cx)
            .core_chat_focus(tab(DRIVEN, cx), &id("t1"), window, cx)
            .unwrap();
        window.focus(&focus, cx);
        assert_eq!(
            view.read(cx).focused_core_chat_key(window, cx).as_deref(),
            Some("core:t1")
        );
    });
}

/// A chat in a machine's terminal belongs to that address alone: the local
/// terminal with the same local id beside it keeps its own cells, and the
/// pane it would keep open is the machine's.
#[gpui::test]
fn a_machines_chat_is_routed_to_its_own_address_and_no_local_namesake(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = attached_machine(cx);
    cx.update(|window, cx| {
        let view = view.read(cx);
        assert!(
            view.core_chat_targets(cx)
                .iter()
                .any(|target| target.surface == Surface::Core(id(MACHINE))),
            "a terminal on another machine this Core added is a chat target"
        );
        assert_eq!(
            view.chats
                .pane(&key(&id(MACHINE)))
                .map(|chat| &chat.target.surface),
            Some(&Surface::Core(id(MACHINE)))
        );
        assert!(
            view.chats.pane(&key(&id(LOCAL))).is_none(),
            "the local terminal with the same local id runs no chat"
        );
        assert!(
            view.core_chat_focus(tab(DRIVEN, cx), &id(MACHINE), window, cx)
                .is_some()
        );
        assert!(
            view.core_chat_focus(tab(DRIVEN, cx), &id(LOCAL), window, cx)
                .is_none()
        );
        assert!(view.core_pane_has_chat(tab(DRIVEN, cx), &id(MACHINE), cx));
        assert!(!view.core_pane_has_chat(tab(DRIVEN, cx), &id(LOCAL), cx));
    });
}
