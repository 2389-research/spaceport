// ABOUTME: Check advertised methods against the isolated Rex discovery capture.
// ABOUTME: Reject missing, duplicated or redirected calls without invoking them.
use super::*;
use serde_json::{Value, json};

fn api() -> Value {
    let mut fixture: Value = serde_json::from_str(include_str!(
        "../../../../docs/spaceport/evidence/rex-revision-31.json"
    ))
    .unwrap();
    fixture["api"].take()
}

fn inspect(data: &Value) -> Result<RosterApi> {
    RosterApi::decode(data.to_string().as_bytes())
}

#[test]
fn report_only_recognized_roster_calls_from_discovery() {
    let expected = api();
    let mut data = expected.clone();
    data["methods"].as_array_mut().unwrap().push(json!({
        "name":"server.stop", "invoke":{"method":"server.stop"}
    }));
    data["methods"][0]["response_example"] = json!({"private":"must not appear"});
    assert_eq!(
        serde_json::to_value(inspect(&data).unwrap()).unwrap(),
        expected
    );
}

#[test]
fn require_every_server_method_once_under_its_own_name() {
    let capture = api();
    for (index, method) in capture["methods"].as_array().unwrap().iter().enumerate() {
        let mut data = capture.clone();
        data["methods"].as_array_mut().unwrap().remove(index);
        assert!(matches!(inspect(&data), Err(Error::MissingMethod(_))));
        let mut data = capture.clone();
        data["methods"].as_array_mut().unwrap().push(method.clone());
        assert!(matches!(inspect(&data), Err(Error::AmbiguousMethod(_))));
        data["methods"].as_array_mut().unwrap().pop();
        data["methods"][index]["invoke"]["method"] = json!("wrong");
        assert!(matches!(inspect(&data), Err(Error::AmbiguousMethod(_))));
    }
}

#[test]
fn terminal_status_must_belong_to_one_terminal_creator() {
    let mut data = api();
    data["block_types"][0]["creator"] = json!("plugin");
    assert!(matches!(inspect(&data), Err(Error::MissingMethod(_))));
    let mut data = api();
    data["block_types"][0]["methods"][0]["invoke"]["method"] = json!("plugin.program_status");
    assert!(matches!(inspect(&data), Err(Error::AmbiguousMethod(_))));
    let mut data = api();
    let duplicate = data["block_types"][0].clone();
    data["block_types"].as_array_mut().unwrap().push(duplicate);
    assert!(matches!(inspect(&data), Err(Error::AmbiguousMethod(_))));
}

#[test]
fn refuse_malformed_and_oversized_catalogs() {
    let mut data = api();
    data["methods"][0]["invoke"] = json!(["server.status"]);
    assert!(matches!(inspect(&data), Err(Error::Malformed(_))));
    assert!(matches!(
        RosterApi::decode(&vec![b' '; MAX_ROSTER_BYTES + 1]),
        Err(Error::TooLarge)
    ));
}

#[test]
fn reject_a_second_route_even_under_an_unrelated_creator() {
    let mut data = api();
    data["block_types"].as_array_mut().unwrap().push(json!({
        "creator":"plugin",
        "methods":[{"name":"program_status","invoke":{"method":"plugin.program_status"}}]
    }));
    assert!(inspect(&data).is_ok());
    for route in ["com.superlogical.terminal.program_status", "session.view"] {
        data["block_types"][1]["methods"][0]["invoke"]["method"] = json!(route);
        assert!(
            matches!(inspect(&data), Err(Error::AmbiguousMethod(_))),
            "{route}"
        );
    }
    let mut data = api();
    data["methods"].as_array_mut().unwrap().push(json!({
        "name":"status", "invoke":{"method":"com.superlogical.terminal.program_status"}
    }));
    assert!(matches!(inspect(&data), Err(Error::AmbiguousMethod(_))));
}
