//! Pins how pi's free-text and editor dialogs become shared questions, and how
//! a submitted, declined or dismissed answer returns to the extension.
use super::*;

/// The question the bridge asked its session for, with the id that answers it.
fn asked(outs: &[Out]) -> (i64, Value) {
    let Out::Session(Inbound::Request {
        id: wire::RequestId::Number(id),
        method,
        params,
    }) = &outs[0]
    else {
        panic!("expected a request to the session, got {:?}", outs[0]);
    };
    assert_eq!(method, "elicitation/create");
    (*id, params.clone())
}

/// The session's answer to the question, as the shared model's settle writes
/// it.
fn settled(bridge: &mut Bridge, request: i64, result: Value) -> Vec<Out> {
    bridge.on_session(Inbound::Response {
        id: wire::RequestId::Number(request),
        result: Ok(result),
    })
}

/// An accepted question carrying one field's free text.
fn submitted(text: &str) -> Value {
    json!({"action": "accept", "content": {"text": text}})
}

fn cancel(request: &str) -> Value {
    json!({"cancelled": true, "id": request, "type": "extension_ui_response"})
}

#[test]
fn an_input_dialog_asks_one_required_line_of_text() {
    let mut bridge = opened();
    let outs = bridge.on_harness(&json!({"type": "extension_ui_request", "id": "ui-1",
        "method": "input", "title": "Enter a value", "placeholder": "type something..."}));
    let (request, params) = asked(&outs);
    assert_eq!(
        params,
        json!({
            "mode": "form",
            "sessionId": SESSION,
            "message": "Enter a value",
            "requestedSchema": {
                "type": "object",
                "properties": {"text": {
                    "type": "string",
                    "title": "Enter a value",
                    "maxLength": MAX_ANSWER_SIZE,
                }},
                "required": ["text"],
            },
        })
    );
    let answered = settled(&mut bridge, request, submitted("a value"));
    assert_eq!(
        harness(&answered[0]),
        &json!({"type": "extension_ui_response", "id": "ui-1", "value": "a value"})
    );
}

#[test]
fn an_editor_dialog_asks_for_text_over_several_lines() {
    let mut bridge = opened();
    let outs = bridge.on_harness(&json!({"type": "extension_ui_request", "id": "ui-2",
        "method": "editor", "title": "Edit some text", "prefill": "Line 1\nLine 2"}));
    let (request, params) = asked(&outs);
    assert_eq!(
        params["requestedSchema"]["properties"]["text"],
        json!({
            "type": "string",
            "title": "Edit some text",
            "maxLength": MAX_ANSWER_SIZE,
            "default": "Line 1\nLine 2",
            "_meta": {out::EDITOR: true},
        })
    );
    assert_eq!(params["requestedSchema"]["required"], json!(["text"]));
    let answered = settled(&mut bridge, request, submitted("Line 1\nLine 2\nLine 3"));
    assert_eq!(
        harness(&answered[0]),
        &json!({"type": "extension_ui_response", "id": "ui-2", "value": "Line 1\nLine 2\nLine 3"})
    );
}

#[test]
fn an_empty_answer_is_an_answer_and_not_a_cancellation() {
    let mut bridge = opened();
    let outs = bridge.on_harness(&json!({"type": "extension_ui_request", "id": "ui-3",
        "method": "input", "title": "Name?"}));
    let (request, params) = asked(&outs);
    assert_eq!(
        params["requestedSchema"]["required"],
        json!(["text"]),
        "the one field is required, and an empty one is still answered"
    );
    let answered = settled(&mut bridge, request, submitted(""));
    assert_eq!(
        harness(&answered[0]),
        &json!({"type": "extension_ui_response", "id": "ui-3", "value": ""})
    );
}

#[test]
fn a_declined_question_tells_pi_the_dialog_was_cancelled() {
    let mut bridge = opened();
    let outs = bridge.on_harness(&json!({"type": "extension_ui_request", "id": "ui-4",
        "method": "input", "title": "Name?"}));
    let (request, _) = asked(&outs);
    let answered = settled(&mut bridge, request, json!({"action": "decline"}));
    assert_eq!(harness(&answered[0]), &cancel("ui-4"));
}

#[test]
fn a_dismissed_question_tells_pi_the_dialog_was_cancelled() {
    let mut bridge = opened();
    let outs = bridge.on_harness(&json!({"type": "extension_ui_request", "id": "ui-5",
        "method": "editor", "title": "Edit some text"}));
    let (request, _) = asked(&outs);
    let answered = settled(&mut bridge, request, json!({"action": "cancel"}));
    assert_eq!(harness(&answered[0]), &cancel("ui-5"));
}

#[test]
fn a_question_the_session_refused_is_cancelled_never_answered() {
    let mut bridge = opened();
    let outs = bridge.on_harness(&json!({"type": "extension_ui_request", "id": "ui-6",
        "method": "input", "title": "Name?"}));
    let (request, _) = asked(&outs);
    let refused = bridge.on_session(Inbound::Response {
        id: wire::RequestId::Number(request),
        result: Err(wire::Error::method_not_found()),
    });
    assert_eq!(harness(&refused[0]), &cancel("ui-6"));
}

#[test]
fn a_dialog_this_chat_cannot_show_is_cancelled_and_named() {
    let mut bridge = opened();
    let outs = bridge.on_harness(&json!({"type": "extension_ui_request", "id": "ui-7",
        "method": "custom"}));
    assert_eq!(
        update(&outs[0])["title"],
        "pi asked with a dialog this chat cannot show (custom)."
    );
    assert_eq!(update(&outs[0])["severity"], "warning");
    assert_eq!(harness(&outs[1]), &cancel("ui-7"));
}

#[test]
fn a_dialog_pi_waits_for_no_answer_to_is_never_answered() {
    let mut bridge = opened();
    for method in ["setStatus", "setWidget", "setTitle", "set_editor_text"] {
        let outs = bridge.on_harness(&json!({"type": "extension_ui_request", "id": "ui-8",
            "method": method}));
        assert!(outs.is_empty(), "{method} is not a dialog");
    }
}

#[test]
fn a_dialog_before_the_session_opens_is_cancelled() {
    let mut bridge = Bridge::default();
    let outs = bridge.on_harness(&json!({"type": "extension_ui_request", "id": "ui-9",
        "method": "editor", "title": "Edit some text"}));
    assert_eq!(
        outs.len(),
        1,
        "a session that does not exist is asked nothing"
    );
    assert_eq!(harness(&outs[0]), &cancel("ui-9"));
}
