//! A call's structured input and output show when it is opened, and only
//! then; a payload the program cut says so.

use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::{
    SpaceportWindow,
    chat::selection::{Cell, Region},
    i18n::fl,
};
use gpui::{Modifiers, TestAppContext};
use spaceport_chat_protocol::{
    EntryId, EntryKind, Tool, ToolDetail, ToolKind, ToolPayload, ToolStatus,
};
use spaceport_client::ConnectTarget;

const PANE: &str = "w1:p1";

/// The call the fixtures below draw: a tool this program does not know, with
/// what it was given and what it returned.
fn teleport() -> Entry {
    Entry {
        id: EntryId(1),
        kind: EntryKind::Tool(Tool {
            call_id: "call".into(),
            content: Vec::new(),
            detail: Some(Box::new(ToolDetail {
                command: Some("cargo test".into()),
                exit_code: Some(2),
                input: Some(ToolPayload {
                    cut: true,
                    text: "{\n  \"widget\": 3\n}".into(),
                }),
                name: Some("mcp__notes__search".into()),
                output: Some(ToolPayload {
                    cut: false,
                    text: "three widgets".into(),
                }),
            })),
            kind: ToolKind::Other,
            locations: Vec::new(),
            parent: None,
            started_ms: None,
            status: ToolStatus::Failed,
            title: "teleport".into(),
        }),
    }
}

/// The document's text at a place, when it holds any.
fn segment(
    view: &gpui::Entity<SpaceportWindow>,
    cx: &mut gpui::VisualTestContext,
    entry: u64,
    region: Region,
) -> Option<String> {
    view.read_with(cx, |view, _| {
        let document = view.chats.pane(PANE).unwrap().prepared.text();
        let key = document.key(EntryId(entry), region, Cell::default())?;
        Some(document.segment(key)?.text().to_owned())
    })
}

#[gpui::test]
fn an_opened_call_shows_its_structured_input_and_output(cx: &mut TestAppContext) {
    crate::i18n::show(&spaceport_i18n::Locale::FALLBACK);
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(
        &view,
        &program,
        snapshot(cursor(1, 0), vec![teleport()]),
        cx,
    );
    poll(&view, &program, cx);
    // Folded, the card keeps its header and nothing else of the record.
    assert!(cx.debug_bounds("chat-tool-input-1").is_none());
    assert!(cx.debug_bounds("chat-tool-output-1").is_none());
    assert_eq!(segment(&view, cx, 1, Region::ToolInput), None);

    let header = cx.debug_bounds("chat-tool-1").unwrap();
    cx.simulate_click(header.center(), Modifiers::default());
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-tool-input-1").is_some());
    assert!(cx.debug_bounds("chat-tool-output-1").is_some());
    let cut = fl!("chat-tool-payload-cut");
    assert_eq!(
        segment(&view, cx, 1, Region::ToolInput).as_deref(),
        Some(format!("{{\n  \"widget\": 3\n}}\n{cut}").as_str())
    );
    assert_eq!(
        segment(&view, cx, 1, Region::ToolOutput).as_deref(),
        Some("three widgets")
    );
    // The header's own record names the program, the command and the status.
    let record = segment(&view, cx, 1, Region::ToolTitle).unwrap_or_default();
    assert!(record.starts_with("teleport"), "{record}");
    assert!(
        record.contains(&fl!("chat-tool-command", command = "cargo test")),
        "{record}"
    );
    assert!(
        record.contains(&fl!("chat-tool-exit", code = 2)),
        "{record}"
    );
}
