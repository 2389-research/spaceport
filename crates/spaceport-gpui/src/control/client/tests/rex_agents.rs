// ABOUTME: Check the supervision list a fleet of Rex devices prints.
// ABOUTME: Keep the text and its JSON the same rows, without the roster or terminal contents.
use super::*;
use serde_json::{Value, json};

/// Two connected devices: one with a blocked agent and a child, one empty.
fn fleet() -> Value {
    json!({"devices":[
        {"target":"lab","state":"live","observed_at":42,"sessions":1,"agents":[
            {"session_id":"s","block_id":"a","name":"pi","label":"build","session":"web",
             "state":"blocked","reported":true,"detached":false,"updated_at":99,
             "reports":[
                {"id":"","kind":null,"state":"blocked","title":null,"reason":null,"updated_at":99},
                {"id":"build/approve","kind":"permission","state":"blocked",
                 "title":null,"reason":"waiting\u{1b} for approval","updated_at":99}
             ]}
        ]},
        {"target":"office","state":"stale","observed_at":null,"sessions":0,"agents":[]}
    ]})
}

#[test]
fn agents_show_each_device_and_its_most_urgent_first() {
    let output = rex::agents_output(fleet(), None).unwrap();
    assert_eq!(
        output.text,
        "lab  live  observed 42  1 session\n  \
         blocked  s/a  pi · build · web  since 99\n    \
         build/approve  blocked  permission  waiting for approval\n\
         office  stale  observed -  0 sessions"
    );
    // The answer is the fleet alone, named by the schema it is: no roster,
    // no terminal text.
    assert_eq!(
        output.json,
        json!({"schema": "rex.fleet.v1", "devices": fleet()["devices"]})
    );
    assert!(output.json.get("roster").is_none());
}

#[test]
fn a_search_keeps_the_rows_it_names_in_text_and_json_alike() {
    let output = rex::agents_output(fleet(), Some("office")).unwrap();
    assert_eq!(
        output.text,
        "matching office\noffice  stale  observed -  0 sessions"
    );
    assert_eq!(output.json["devices"].as_array().unwrap().len(), 1);
    let none = rex::agents_output(fleet(), Some("nowhere")).unwrap();
    assert_eq!(none.text, "matching nowhere");
    assert_eq!(none.json["devices"], json!([]));
}

#[test]
fn an_agent_that_names_no_program_shows_its_label_once() {
    let mut value = fleet();
    let agent = &mut value["devices"][0]["agents"][0];
    agent["name"] = Value::Null;
    agent["reports"] = json!([]);
    let output = rex::agents_output(value, None).unwrap();
    assert_eq!(
        output.text,
        "lab  live  observed 42  1 session\n  blocked  s/a  build · web  since 99\n\
         office  stale  observed -  0 sessions"
    );
}

#[test]
fn a_child_without_a_reason_leaves_no_column_behind() {
    let mut value = fleet();
    value["devices"][0]["agents"][0]["reports"][1]["reason"] = Value::Null;
    let output = rex::agents_output(value, None).unwrap();
    assert_eq!(
        output.text,
        "lab  live  observed 42  1 session\n  \
         blocked  s/a  pi · build · web  since 99\n    \
         build/approve  blocked  permission\n\
         office  stale  observed -  0 sessions"
    );
    assert!(!output.text.lines().any(|line| line.ends_with(' ')));
}

#[test]
fn an_answer_with_no_devices_prints_nothing() {
    let output = rex::agents_output(json!({"devices":[]}), None).unwrap();
    assert_eq!(output.text, "");
    assert_eq!(
        output.json,
        json!({"schema": "rex.fleet.v1", "devices": []})
    );
}
