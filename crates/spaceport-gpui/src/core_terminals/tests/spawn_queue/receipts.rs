// ABOUTME: Requires daemon acknowledgement and native placement before a Core receipt succeeds.
// ABOUTME: Checks runtime refusal and abandoned receivers without replaying submitted creation.
use super::*;
use crate::browser::{Location, Store};
use spaceport_backend::TerminalInfo;
use spaceport_panes::Panes;
use std::{io::Read, sync::mpsc::TryRecvError};

#[gpui::test]
fn a_core_chat_receipt_names_the_existing_tab_and_new_split(cx: &mut TestAppContext) {
    use crate::{browser::CoreGroupKey, core_terminals::TabPanes};
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let (backend, mut peer) = super::super::scripted_core::connect("hub-a");
    let (tab, receipt) = cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.config.features.acp_chats = true;
            view.chats.program = crate::chat::Program::Found("/fixture/spaceport-acp".into());
            let key =
                CoreGroupKey::new("hub-a", None, "spaceport", uuid::Uuid::from_u128(71)).unwrap();
            let at = spaceport_backend::TerminalId::new("original").unwrap();
            let tab = Store::update(cx, |store| {
                store.open_core(
                    &key,
                    Some(Location::CoreTerminal {
                        panes: Panes::single(at.clone()),
                        observe: false,
                        name: None,
                    }),
                )
            })
            .unwrap();
            view.core_terminals.tabs.insert(tab, TabPanes::new(at));
            (
                tab,
                view.start_core_chat(spaceport_chat_protocol::Agent::Claude, tab, cx)
                    .unwrap(),
            )
        })
    });
    let called = request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    assert!(matches!(receipt.try_recv(), Err(TryRecvError::Empty)));
    answer(
        &mut peer,
        &called,
        json!({"address":"chat-receipt", "labels":{}, "argv":["spaceport-acp","claude"], "state":"live", "created_ms":1, "screen":"", "cols":80, "rows":24}),
    );
    place_until(&view, cx, None);
    let created = receipt.try_recv().unwrap().unwrap();
    assert_eq!(created.tab, tab);
    assert_eq!(created.terminal.as_str(), "chat-receipt");
    cx.update(|_, cx| assert!(matches!(&cx.global::<Store>().get(tab).unwrap().location, Some(Location::CoreTerminal {panes, ..}) if panes.contains(&created.terminal))));
}

#[gpui::test]
fn creation_receipt_waits_for_acknowledgement_and_placement(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let (backend, mut peer) = super::super::scripted_core::connect("hub-a");
    let receipt = cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.start_core_program(purpose("created"), Spawn::default(), cx)
                .unwrap()
        })
    });
    let called = request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    assert!(matches!(receipt.try_recv(), Err(TryRecvError::Empty)));
    answer(
        &mut peer,
        &called,
        json!({"address":"receipt1", "labels":{}, "argv":["sh"], "state":"live", "created_ms":1, "screen":"", "cols":80, "rows":24}),
    );
    // A daemon answer alone cannot claim that the native tab exists.
    assert!(matches!(receipt.try_recv(), Err(TryRecvError::Empty)));
    place_until(&view, cx, None);
    let created = receipt.try_recv().unwrap().unwrap();
    assert_eq!(created.terminal.as_str(), "receipt1");
    cx.update(|_, cx| {
        let tab = cx.global::<Store>().get(created.tab).unwrap();
        assert!(matches!(&tab.location, Some(Location::CoreTerminal {panes, ..}) if panes.contains(&created.terminal)));
    });
    assert!(matches!(
        receipt.try_recv(),
        Err(TryRecvError::Disconnected)
    ));
}

/// A start on another machine this Core added keeps the machine-qualified
/// address it reports and names no folder from this computer.
#[gpui::test]
fn a_spawn_on_another_machine_places_its_qualified_address(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let (backend, mut peer) = super::super::scripted_core::connect("hub-a");
    let receipt = cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.start_core_program(
                purpose("remote"),
                Spawn {
                    machine: Some("lab".into()),
                    ..Spawn::default()
                },
                cx,
            )
            .unwrap()
        })
    });
    let called = request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    assert_eq!(called["params"]["on"], "lab");
    assert!(
        called["params"].get("cwd").is_none(),
        "a path on this computer names nothing on lab"
    );
    answer(
        &mut peer,
        &called,
        json!({"address":"lab/t7", "labels":{}, "argv":["sh"], "state":"live", "created_ms":1, "screen":"", "cols":80, "rows":24}),
    );
    place_until(&view, cx, None);
    let created = receipt.try_recv().unwrap().unwrap();
    assert_eq!(created.terminal.as_str(), "lab/t7");
    cx.update(|_, cx| {
        let tab = cx.global::<Store>().get(created.tab).unwrap();
        assert!(
            matches!(&tab.location, Some(Location::CoreTerminal { panes, .. }) if panes.contains(&created.terminal))
        );
    });
}

/// A terminal this Core added on the machine `lab`, in the folder that
/// machine reports.
fn machine_info() -> TerminalInfo {
    TerminalInfo {
        agent: spaceport_client::protocol::AgentStatus::Unknown,
        close_status: None,
        cwd: Some("/home/lab".into()),
        foreground: None,
        id: spaceport_backend::TerminalId::new("lab/t7").unwrap(),
        labels: Default::default(),
        name: None,
        pid: None,
        state: spaceport_backend::RunState::Running,
        title: None,
    }
}

/// A chat started beside a machine's terminal runs here, where this window
/// draws it: the pane's folder names another computer, so the run carries
/// none, and the split takes the pane in use in the group's tab.
#[gpui::test]
fn a_core_chat_beside_a_machine_terminal_runs_here_in_its_groups_tab(cx: &mut TestAppContext) {
    use crate::{browser::CoreGroupKey, chat::core_pane_key as key, core_terminals::TabPanes};
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let (backend, mut peer) = super::super::scripted_core::connect("hub-a");
    let receipt = cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.config.features.acp_chats = true;
            view.chats.program = crate::chat::Program::Found("/fixture/spaceport-acp".into());
            let at = machine_info().id;
            view.core_terminals.infos.insert(machine_info());
            let group =
                CoreGroupKey::new("hub-a", None, "spaceport", uuid::Uuid::from_u128(71)).unwrap();
            let tab = Store::update(cx, |store| {
                store.open_core(
                    &group,
                    Some(Location::CoreTerminal {
                        panes: Panes::single(at.clone()),
                        observe: false,
                        name: None,
                    }),
                )
            })
            .unwrap();
            view.core_terminals.tabs.insert(tab, TabPanes::new(at));
            view.start_core_chat(spaceport_chat_protocol::Agent::Claude, tab, cx)
                .unwrap()
        })
    });
    let called = request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    assert!(
        called["params"].get("cwd").is_none(),
        "a folder on lab names nothing on this computer"
    );
    assert!(
        called["params"].get("on").is_none(),
        "a chat this window draws runs on this computer"
    );
    answer(
        &mut peer,
        &called,
        json!({"address":"t9", "labels":{}, "argv":["spaceport-acp","claude"], "state":"live", "created_ms":1, "screen":"", "cols":80, "rows":24}),
    );
    place_until(&view, cx, None);
    let created = receipt.try_recv().unwrap().unwrap();
    assert_eq!(created.terminal.as_str(), "t9");
    assert_eq!(key(&created.terminal), "core:t9");
    cx.update(|_, cx| {
        let tab = cx.global::<Store>().get(created.tab).unwrap();
        let Some(Location::CoreTerminal { panes, .. }) = &tab.location else {
            panic!("the chat splits the group's terminal tab");
        };
        let machine = spaceport_backend::TerminalId::new("lab/t7").unwrap();
        assert!(panes.contains(&machine), "the machine's terminal stays");
        assert!(
            panes.contains(&created.terminal),
            "the chat split beside it"
        );
    });
}

#[gpui::test]
fn a_completion_from_a_core_the_window_left_places_nothing_and_names_nothing(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let (backend, mut peer) = super::super::scripted_core::connect("core-a");
    let receipt = cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.start_core_program(purpose("left"), Spawn::default(), cx)
                .unwrap()
        })
    });
    let called = request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    answer(
        &mut peer,
        &called,
        json!({"address":"left-behind", "labels":{}, "argv":["sh"], "state":"live", "created_ms":1, "screen":"", "cols":80, "rows":24}),
    );
    // The window joins another Core before the answer is placed, so the
    // terminal belongs to a Core it no longer shows.
    let (other, _other_peer) = super::super::scripted_core::connect("core-b");
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.core_terminals.hub.set_backend_for_test(other)
        })
    });
    place_until(&view, cx, None);
    // No receipt, so no caller can claim a tab or terminal this window lacks.
    assert!(matches!(
        receipt.try_recv(),
        Err(TryRecvError::Disconnected)
    ));
    view.read_with(cx, |view, _| {
        assert!(
            view.core_terminals
                .infos
                .get(&spaceport_backend::TerminalId::new("left-behind").unwrap())
                .is_none()
        )
    });
}

#[gpui::test]
fn runtime_refusal_keeps_its_error_and_dropped_receivers_do_not_retry(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let (backend, mut peer) = super::super::scripted_core::connect("hub-a");
    let receipt = cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.start_core_program(purpose("refused"), Spawn::default(), cx)
                .unwrap()
        })
    });
    let called = request(&mut peer);
    refuse(&mut peer, &called);
    place_until(&view, cx, None);
    assert!(matches!(
        receipt.try_recv().unwrap(),
        Err(super::super::super::Error::Core(_))
    ));
    let receipt = cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.start_core_program(purpose("abandoned"), Spawn::default(), cx)
                .unwrap()
        })
    });
    let called = request(&mut peer);
    drop(receipt);
    refuse(&mut peer, &called);
    place_until(&view, cx, None);
    view.read_with(cx, |view, _| {
        assert!(matches!(view.core_terminals.spawning, Spawning::Idle))
    });
    peer.set_read_timeout(Some(Duration::from_millis(100)))
        .unwrap();
    assert!(
        matches!(peer.read(&mut [0]), Err(error) if matches!(error.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut))
    );
}
