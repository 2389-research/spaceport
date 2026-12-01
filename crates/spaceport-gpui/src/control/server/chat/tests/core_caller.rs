// ABOUTME: Checks chat requests sent by a caller in a herdr-core terminal.
// ABOUTME: A core terminal's address names no Herdr pane, so each falls through.
use super::*;
use crate::chat::tests::core_panes::{DRIVEN, attached, id, tab};

/// What the command line puts in `Caller.pane_id` inside a herdr-core
/// terminal: `HC_TERMINAL_ID`, that terminal's address.
fn core_caller(pane: &str) -> Caller {
    Caller {
        pane_id: Some(pane.into()),
        ..Caller::default()
    }
}

fn new_chat(caller: Caller) -> Call<ChatOp> {
    Call {
        caller,
        op: ChatOp::New {
            agent: "claude".into(),
            pane: None,
        },
    }
}

#[gpui::test]
fn chat_new_from_a_core_terminal_takes_the_core_path(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| crate::core_feature::install(true, cx));
    let group = uuid::Uuid::from_u128(72);
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.cx.update(|cx| {
        set_document_for_test_as(
            cx,
            "hub-a",
            spaceport_core_client::wire::Doc {
                value: serde_json::json!({"schema_version":1,"workspaces":[{"id":group,"label":"One"}]}),
                version: 3,
            },
        );
        let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
        view.update(cx, |view, cx| {
            assert!(view.show_core_group(&key, cx));
            // A Herdr start would refuse for the missing program instead, so
            // the answer says which path the request took.
            view.chats.program = crate::chat::Program::Missing;
        });
        // With no core terminal to split, the core path refuses. Had the
        // caller's terminal address been taken for a Herdr pane, the Herdr
        // path would have answered instead.
        let refused = serve(new_chat(core_caller("t7")), cx);
        assert!(
            matches!(refused, Response::Error { code: ErrorCode::Unsupported, ref message }
                if message == "Select a Core terminal tab before starting a chat in this group"),
            "{refused:?}"
        );
    });
}

#[gpui::test]
fn chat_show_from_a_core_terminal_shows_the_core_chat_holding_the_keyboard(
    cx: &mut gpui::TestAppContext,
) {
    let (view, _stream, _program, cx) = attached(cx);
    cx.update(|window, cx| {
        let focus = view
            .read(cx)
            .core_chat_focus(tab(DRIVEN, cx), &id("t1"), window, cx)
            .unwrap();
        window.focus(&focus, cx);
    });
    let response = cx.cx.update(|cx| {
        serve(
            Call {
                caller: core_caller("t1"),
                op: ChatOp::View {
                    switch: crate::control::protocol::app::Switch::On,
                    pane: None,
                },
            },
            cx,
        )
    });
    assert_eq!(
        response,
        Response::Chat {
            reply: Reply::View {
                pane_id: "core:t1".into(),
                shown: true,
            },
        }
    );
}
