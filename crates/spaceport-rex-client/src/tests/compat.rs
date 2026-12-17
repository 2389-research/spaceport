// ABOUTME: Check what a mixed-version Rex fleet reads and what it refuses.
// ABOUTME: An unknown field, a missing method and another revision each say
// ABOUTME: which one they are, so one difference never disables another read.
use super::*;
use serde_json::{Value, json};

/// What a read answered, without printing a payload the server sent.
fn name<T>(result: &Result<T>) -> &'static str {
    match result {
        Ok(_) => "a complete read",
        Err(Error::Incompatible(_)) => "an unsupported revision",
        Err(Error::MissingMethod(_)) => "a missing method",
        Err(Error::Version) => "another server version",
        Err(_) => "another error",
    }
}

fn api() -> Value {
    let mut fixture: Value = serde_json::from_str(include_str!(
        "../../../../docs/spaceport/evidence/rex-revision-31.json"
    ))
    .unwrap();
    fixture["api"].take()
}

#[test]
fn a_field_this_client_does_not_know_is_not_a_reason_to_drop_a_roster() {
    let mut value = roster::sample();
    value["quota"] = json!({"panes":"unlimited"});
    value["principal"]["future"] = json!({"tag":["x"]});
    value["sessions"][0]["future"] = json!(true);
    value["sessions"][0]["blocks"][0]["future"] = json!({"title":"x"});
    value["sessions"][0]["blocks"][0]["status"]["records"][0]["future"] = json!(7);
    let roster = Roster::decode(value.to_string().as_bytes()).unwrap();
    // The known part survives with its own meaning: the blocked child stays
    // blocked, and an unknown record field is not read as a state.
    assert_eq!(
        roster.sessions[0].blocks[0].attention(),
        Some(State::Blocked)
    );
    assert_eq!(roster.api_revision, 31);
}

#[test]
fn an_advertised_catalog_that_lacks_a_method_names_that_method() {
    let capture = api();
    let routes: Vec<String> = capture["methods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|method| method["invoke"]["method"].as_str().unwrap().to_owned())
        .collect();
    // One missing method is reported by its own route, so a caller knows which
    // read it may still make and which one it may not.
    for (index, route) in routes.iter().enumerate() {
        let mut data = capture.clone();
        data["methods"].as_array_mut().unwrap().remove(index);
        match RosterApi::decode(data.to_string().as_bytes()) {
            Err(Error::MissingMethod(missing)) => assert_eq!(missing, route, "{route}"),
            other => panic!("{route} read as {}", name(&other)),
        }
    }
}

#[test]
fn a_revision_this_client_does_not_speak_is_refused_with_its_number() {
    // An older server, a newer one and another build all fail before any read
    // is trusted, and each keeps the value the server sent.
    for revision in [29, 30, 32] {
        let mut value = roster::sample();
        value["api_revision"] = json!(revision);
        match Roster::decode(value.to_string().as_bytes()) {
            Err(Error::Incompatible(reported)) => assert_eq!(reported, revision),
            other => panic!("revision {revision} read as {}", name(&other)),
        }
    }
    let mut other = roster::sample();
    other["rex_version"] = json!("1.1.0");
    assert!(matches!(
        Roster::decode(other.to_string().as_bytes()),
        Err(Error::Version)
    ));
}
