//! What a New Chat entry says before a chat starts: the host it will run on,
//! the focused pane's folder, and a reason when none can start.

use super::start::local_window;
use crate::{
    chat::{Program, identity::Host, start::Error as StartError},
    sidebar::layout_tests::fixture_window,
    window::MockPeer,
};
use gpui::TestAppContext;
use spaceport_client::ConnectTarget;
use std::sync::Arc;

#[gpui::test]
fn a_local_entry_names_this_machine_and_the_focused_folder(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    let peer = MockPeer::new();
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            local_window(view, &peer, cx);
            let entry = view.chat_entry(None, cx).unwrap();
            assert_eq!(entry.host, Host::Local);
            assert_eq!(entry.folder.as_deref(), Some("/repo"));
            let detail = entry.detail();
            assert!(detail.contains("/repo"), "{detail}");
            assert!(detail.contains("this machine"), "{detail}");
        })
    });
}

#[gpui::test]
fn an_ssh_host_names_itself_and_needs_no_local_program(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    let peer = MockPeer::new();
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            local_window(view, &peer, cx);
            view.chats.program = Program::Missing;
            view.endpoints[0].connection.target = ConnectTarget::Ssh {
                target: "build.example".into(),
                session: "default".into(),
            };
            let entry = view.chat_entry(None, cx).unwrap();
            assert_eq!(entry.host, Host::Ssh("build.example".into()));
            assert_eq!(entry.folder.as_deref(), Some("/repo"));
        })
    });
}

#[gpui::test]
fn an_entry_states_why_no_chat_can_start(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    let peer = MockPeer::new();
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            local_window(view, &peer, cx);
            view.config.features.acp_chats = false;
            assert!(matches!(
                view.chat_entry(None, cx),
                Err(StartError::Disabled)
            ));

            view.config.features.acp_chats = true;
            view.chats.program = Program::Missing;
            assert!(matches!(
                view.chat_entry(None, cx),
                Err(StartError::ProgramMissing)
            ));
            view.chats.program = Program::Looking;
            assert!(matches!(
                view.chat_entry(None, cx),
                Err(StartError::ProgramUnknown)
            ));

            view.chats.program = Program::Found("/opt/herdr-acp".into());
            view.endpoints[0].connection.target = ConnectTarget::Socket("/tmp/herdr.sock".into());
            assert!(matches!(
                view.chat_entry(None, cx),
                Err(StartError::NotLocal)
            ));

            view.endpoints[0].connection.target = ConnectTarget::Local;
            view.live.snapshot = None;
            assert!(matches!(
                view.chat_entry(None, cx),
                Err(StartError::NotConnected)
            ));

            let mut snapshot = crate::sidebar::layout_tests::snapshot(1);
            snapshot.focused_pane_id = None;
            snapshot.focused_workspace_id = None;
            view.live.snapshot = Some(Arc::new(snapshot));
            assert!(matches!(
                view.chat_entry(None, cx),
                Err(StartError::NoWorkspace)
            ));
        })
    });
}
