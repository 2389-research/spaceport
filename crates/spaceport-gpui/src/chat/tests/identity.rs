//! A chat's identity: its agent, host, folder, model and input owner, both
//! as data and as the row the header draws.

use super::overlay::{attach_with, open};
use super::*;
use crate::chat::identity::{Host, Identity};
use crate::i18n::fl;
use gpui::TestAppContext;
use spaceport_chat_protocol::{
    Choice, ConfigOption, EndpointId, OptionCategory, OptionKind, SessionInfo,
};
use spaceport_client::ConnectTarget;

const ENDPOINT: &str = "0123456789abcdef0123456789abcdef";

fn target(route: Route) -> Target {
    Target {
        pane_id: "w1:p1".into(),
        route,
        source: Source::Program(ENDPOINT.parse::<EndpointId>().unwrap()),
        surface: Surface::Herdr,
    }
}

fn reported(transcript: &mut Transcript) {
    transcript.session = Some(SessionInfo {
        cwd: Some("/repo".into()),
        id: "session-1".into(),
        title: None,
    });
    transcript.options = vec![ConfigOption {
        category: OptionCategory::Model,
        description: None,
        id: "model".into(),
        kind: OptionKind::Select {
            choices: vec![Choice {
                description: None,
                group: None,
                id: "opus".into(),
                name: "Opus 4.5".into(),
            }],
            current: "opus".into(),
        },
        name: "Model".into(),
    }];
}

#[test]
fn an_identity_names_its_agent_host_folder_and_reported_model() {
    let mut transcript = Transcript::new("Claude");
    reported(&mut transcript);
    let identity = Identity::of(
        &target(Route::Ssh("build.example".into())),
        &transcript,
        ChatInput::Composer,
    );
    assert_eq!(identity.agent, "Claude");
    assert_eq!(identity.host, Host::Ssh("build.example".into()));
    assert_eq!(identity.folder.as_deref(), Some("/repo"));
    assert_eq!(identity.model.as_deref(), Some("Opus 4.5"));
    assert_eq!(identity.input, ChatInput::Composer);
}

#[test]
fn an_identity_names_no_folder_or_model_the_session_did_not_report() {
    let identity = Identity::of(
        &target(Route::Local),
        &Transcript::new("Codex"),
        ChatInput::Terminal,
    );
    assert_eq!(identity.host, Host::Local);
    assert!(identity.folder.is_none());
    assert!(identity.model.is_none());
    assert_eq!(identity.input, ChatInput::Terminal);
}

#[test]
fn the_input_owner_follows_what_takes_the_typing() {
    let transcript = Transcript::new("Claude");
    for (input, label) in [
        (ChatInput::Composer, fl!("chat-identity-input-owned")),
        (ChatInput::ReadOnly, fl!("chat-identity-input-read-only")),
        (ChatInput::Terminal, fl!("chat-identity-input-terminal")),
    ] {
        let identity = Identity::of(&target(Route::Local), &transcript, input);
        assert_eq!(identity.input_label(), label);
    }
}

#[gpui::test]
fn the_header_states_the_host_folder_model_and_input_owner(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut snapshot = snapshot(cursor(1, 0), vec![agent(1, "Ready.")]);
    if let ServerMessage::Snapshot { transcript, .. } = &mut snapshot {
        reported(transcript);
    }
    let _stream = attach_with(&view, &program, snapshot, cx);
    assert!(cx.debug_bounds("chat-identity").is_some());
    assert!(cx.debug_bounds("chat-identity-host").is_some());
    assert!(cx.debug_bounds("chat-identity-folder").is_some());
    assert!(cx.debug_bounds("chat-identity-model").is_some());
    assert!(cx.debug_bounds("chat-identity-input").is_some());
}

#[gpui::test]
fn the_header_states_a_host_that_reported_no_folder(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(
        &view,
        &program,
        snapshot(cursor(1, 0), vec![agent(1, "Ready.")]),
        cx,
    );
    assert!(cx.debug_bounds("chat-identity-host").is_some());
    assert!(cx.debug_bounds("chat-identity-folder").is_none());
    assert!(cx.debug_bounds("chat-identity-model").is_none());
    assert!(cx.debug_bounds("chat-identity-input").is_some());
}
