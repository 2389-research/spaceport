// ABOUTME: Check the supervision list a fleet of Rex devices prints.
// ABOUTME: Keep the text and its JSON the same rows, without the roster or terminal contents.
use super::*;
use crate::rex::fleet::{Filter, StateFilter};
use serde_json::{Value, json};

/// Two connected devices: one with a blocked agent and a child, one empty.
fn fleet() -> Value {
    json!({"schema":"rex.fleet.v2","devices":[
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
    let output = rex::agents_output(fleet(), &Filter::default()).unwrap();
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
        json!({"schema": "rex.fleet.v2", "devices": fleet()["devices"]})
    );
    assert!(output.json.get("roster").is_none());
}

#[test]
fn a_search_keeps_the_rows_it_names_in_text_and_json_alike() {
    let output = rex::agents_output(
        fleet(),
        &Filter {
            query: Some("office".into()),
            ..Filter::default()
        },
    )
    .unwrap();
    assert_eq!(
        output.text,
        "matching office\noffice  stale  observed -  0 sessions"
    );
    assert_eq!(output.json["devices"].as_array().unwrap().len(), 1);
    let none = rex::agents_output(
        fleet(),
        &Filter {
            query: Some("nowhere".into()),
            ..Filter::default()
        },
    )
    .unwrap();
    assert_eq!(none.text, "matching nowhere");
    assert_eq!(none.json["devices"], json!([]));
}

#[test]
fn a_state_filter_and_a_named_device_narrow_the_same_answer() {
    let output = rex::agents_output(
        fleet(),
        &Filter {
            state: Some(StateFilter::Blocked),
            ..Filter::default()
        },
    )
    .unwrap();
    assert!(
        output
            .text
            .starts_with("state blocked\nlab  live  observed 42  1 session\n")
    );
    assert_eq!(output.json["devices"].as_array().unwrap().len(), 1);
    assert_eq!(output.json["devices"][0]["target"], "lab");

    let working = rex::agents_output(
        fleet(),
        &Filter {
            state: Some(StateFilter::Working),
            ..Filter::default()
        },
    )
    .unwrap();
    assert_eq!(working.text, "state working");
    assert_eq!(working.json["devices"], json!([]));

    let named = rex::agents_output(
        fleet(),
        &Filter {
            target: Some("office".into()),
            state: Some(StateFilter::Blocked),
            ..Filter::default()
        },
    )
    .unwrap();
    // A state filter drops a device left with no matching agent.
    assert_eq!(named.text, "state blocked  target office");
    assert_eq!(named.json["devices"], json!([]));

    let office = rex::agents_output(
        fleet(),
        &Filter {
            target: Some("office".into()),
            ..Filter::default()
        },
    )
    .unwrap();
    assert_eq!(
        office.text,
        "target office\noffice  stale  observed -  0 sessions"
    );
}

#[test]
fn the_same_ids_and_names_on_two_hosts_stay_two_devices() {
    let mut value = fleet();
    let lab = value["devices"][0].clone();
    let mut second = lab.clone();
    second["target"] = json!("lab-two");
    value["devices"] = json!([lab, second]);
    let output = rex::agents_output(value, &Filter::default()).unwrap();
    let lines: Vec<&str> = output.text.lines().collect();
    assert_eq!(lines.len(), 6, "{lines:?}");
    assert!(lines[0].starts_with("lab  live"));
    assert!(lines[3].starts_with("lab-two  live"));
    assert_eq!(lines[1], lines[4]);
    assert_eq!(lines[2], lines[5]);
    let devices = output.json["devices"].as_array().unwrap();
    assert_eq!(devices.len(), 2);
    for (device, target) in devices.iter().zip(["lab", "lab-two"]) {
        assert_eq!(device["target"], target);
        assert_eq!(device["agents"][0]["session_id"], "s");
        assert_eq!(device["agents"][0]["block_id"], "a");
        assert_eq!(device["agents"][0]["name"], "pi");
        assert_eq!(device["agents"][0]["label"], "build");
    }
}

#[test]
fn process_owner_progress_and_unknown_data_ride_beside_the_state() {
    let mut value = fleet();
    let report = &mut value["devices"][0]["agents"][0]["reports"][1];
    report["title"] = json!("run build");
    report["app"] = json!("node");
    report["owner"] = json!({"name":"node","pid":4242});
    report["progress"] = json!(40);
    report["unknown"] = json!({"future":{"kept":1}});
    let output = rex::agents_output(value, &Filter::default()).unwrap();
    assert!(
        output.text.contains(
            "    build/approve  blocked  permission  run build  waiting for approval  \
             app node  owner node:4242  progress 40\n"
        ),
        "{}",
        output.text
    );
    let report = &output.json["devices"][0]["agents"][0]["reports"][1];
    assert_eq!(report["app"], "node");
    assert_eq!(report["owner"], json!({"name":"node","pid":4242}));
    assert_eq!(report["progress"], 40);
    assert_eq!(report["unknown"], json!({"future":{"kept":1}}));
    // The agent's state and the device's connection state stay their own.
    assert_eq!(output.json["devices"][0]["agents"][0]["state"], "blocked");
    assert_eq!(output.json["devices"][0]["state"], "live");
}

#[test]
fn an_agents_own_root_report_says_what_it_is_doing() {
    let mut value = fleet();
    let agent = &mut value["devices"][0]["agents"][0];
    agent["reports"] = json!([{
        "id":"", "kind":null, "state":"working", "title":"running tests",
        "reason":null, "updated_at":99
    }]);
    agent["state"] = json!("working");
    let output = rex::agents_output(value, &Filter::default()).unwrap();
    assert_eq!(
        output.text,
        "lab  live  observed 42  1 session\n  \
         working  s/a  pi · build · web  running tests  since 99\n\
         office  stale  observed -  0 sessions"
    );
}

#[test]
fn an_agent_that_names_no_program_shows_its_label_once() {
    let mut value = fleet();
    let agent = &mut value["devices"][0]["agents"][0];
    agent["name"] = Value::Null;
    agent["reports"] = json!([]);
    let output = rex::agents_output(value, &Filter::default()).unwrap();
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
    let output = rex::agents_output(value, &Filter::default()).unwrap();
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
fn an_empty_fleet_says_no_device_is_connected() {
    let output = rex::agents_output(
        json!({"schema": "rex.fleet.v2", "devices": []}),
        &Filter::default(),
    )
    .unwrap();
    assert_eq!(output.text, "No Rex device is connected");
    assert_eq!(
        output.json,
        json!({"schema": "rex.fleet.v2", "devices": []})
    );
    assert_eq!(output.status, 0);
}

#[test]
fn an_answer_with_another_schema_is_refused_not_printed() {
    for reply in [
        json!({"schema": "rex.fleet.v1", "devices": []}),
        json!({"devices": []}),
    ] {
        let error = match rex::agents_output(reply, &Filter::default()) {
            Err(error) => error,
            Ok(_) => panic!("a foreign schema is refused, not printed"),
        };
        assert_eq!(status(&error), exit::UNSUPPORTED);
    }
}
