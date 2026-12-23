// ABOUTME: Check what the attention inbox prints, and what settling one event prints.
// ABOUTME: Keep the text and its JSON the same events, with no agent contact.
use super::*;
use serde_json::{Value, json};

/// Two events: one blocked and unread on a device, one finished and settled
/// on the window's own surface.
fn listing() -> Value {
    json!({"schema":"rex.attention.v1","now":1_700_000_900,"unread":1,"items":[
        {"id":"fedcba9876543210","target":"","session_id":"t","block_id":"b",
         "report_id":"tests","state":"done","first_seen":1_700_000_000,
         "last_seen":1_700_000_120,"acknowledged_at":1_700_000_200},
        {"id":"0123456789abcdef","target":"lab","session_id":"s","block_id":"a",
         "report_id":"build/approve","state":"blocked","kind":"permission",
         "reason":"waiting\u{1b} for approval","observed_at":1_700_000_000,
         "first_seen":1_700_000_000,"last_seen":1_700_000_060}
    ],"gaps":[]})
}

/// A fixed offset, so a gap's times read the same on every machine.
fn offset(seconds: u64) -> chrono::DateTime<chrono::FixedOffset> {
    chrono::DateTime::from_timestamp(seconds as i64, 0)
        .unwrap()
        .with_timezone(&chrono::FixedOffset::east_opt(2 * 3600).unwrap())
}

#[test]
fn attention_prints_a_gap_on_its_own_line_apart_from_the_events() {
    let document = json!({"schema":"rex.attention.v1","now":1_700_000_900,"unread":1,
        "items":[{"id":"0123456789abcdef","target":"lab","session_id":"s",
            "block_id":"a","report_id":"build/approve","state":"blocked",
            "first_seen":1_700_000_000,"last_seen":1_700_000_060}],
        "gaps":[{"target":"laptop","from":1_700_000_000,"to":1_700_020_000}]});
    let output = rex::attention_output_at(document, &offset(1_700_000_900)).unwrap();
    assert_eq!(
        output.text,
        "Rex attention  1 unread  at 1700000900\n\
         gap 00:13–05:46 (laptop): activity not recoverable\n\
         lab  blocked  s/a  build/approve  seen 1700000060"
    );
    // The JSON keeps the gaps apart from the events, exactly as the app sent
    // them: no gap is an event and no event is a gap.
    assert_eq!(output.json["gaps"][0]["target"], "laptop");
    assert_eq!(output.json["gaps"][0]["from"], 1_700_000_000);
    assert_eq!(output.json["gaps"][0]["to"], 1_700_020_000);
    assert_eq!(output.json["items"].as_array().unwrap().len(), 1);
}

#[test]
fn a_gap_on_another_day_names_its_weekday() {
    let document = json!({"schema":"rex.attention.v1","now":1_700_100_000,"unread":0,
        "items":[],"gaps":[{"target":"laptop","from":1_700_000_000,"to":1_700_020_000}]});
    let output = rex::attention_output_at(document, &offset(1_700_100_000)).unwrap();
    assert_eq!(
        output.text,
        "Rex attention  0 unreads  at 1700100000\n\
         gap Wed 00:13–Wed 05:46 (laptop): activity not recoverable"
    );
}

#[test]
fn attention_lists_each_event_with_its_device_state_and_place() {
    let output = rex::attention_output(listing()).unwrap();
    assert_eq!(
        output.text,
        "Rex attention  1 unread  at 1700000900\n\
         -  done  t/b  tests  seen 1700000120  acknowledged\n\
         lab  blocked  s/a  build/approve  seen 1700000060  waiting for approval"
    );
    // The answer is the document the app sent: no roster, no terminal text.
    assert_eq!(output.json, listing());
    assert!(output.json.get("roster").is_none());
}

#[test]
fn a_settlement_names_the_event_and_how_many_are_left() {
    let receipt = json!({"schema":"rex.attention.v1","now":1_700_000_900,"unread":1,
        "item":{"id":"0123456789abcdef","target":"lab","session_id":"s","block_id":"a",
            "report_id":"build/approve","state":"blocked","observed_at":1_700_000_000,
            "first_seen":1_700_000_000,"last_seen":1_700_000_060,
            "acknowledged_at":1_700_000_900}});
    let output = rex::settle_output(receipt.clone(), "acknowledged").unwrap();
    assert_eq!(output.text, "acknowledged 0123456789abcdef  1 unread");
    assert_eq!(output.json, receipt);
}

#[test]
fn a_receipt_without_its_event_is_an_answer_from_another_app_version() {
    let receipt = json!({"schema":"rex.attention.v1","now":1,"unread":0});
    assert!(rex::settle_output(receipt, "snoozed").is_err());
}

#[test]
fn malformed_documents_are_refused_rather_than_drawn() {
    for broken in [json!({"items":"none"}), json!({"now":"soon"})] {
        assert!(rex::attention_output(broken).is_err());
    }
}
