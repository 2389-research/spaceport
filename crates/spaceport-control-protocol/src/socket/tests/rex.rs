// ABOUTME: Exercise the Rex roster contract through the local control socket.
// ABOUTME: Require exact terminal addresses for focus and refuse oversized observations.
use super::*;

#[test]
fn rex_list_reads_the_cached_report_without_waiting() {
    let request: Request =
        serde_json::from_str(r#"{"method":"rex","caller":{"window":7},"op":{"op":"list"}}"#)
            .unwrap();
    assert_eq!(request.caller().window, Some(7));
    assert_eq!(request.wait_seconds(), 0);

    let address = address();
    let server = Server::bind(&address.path).unwrap();
    for label in ["build".to_owned(), "a".repeat(MAX_MESSAGE)] {
        let caller = thread::spawn({
            let path = address.path.clone();
            let request = request.clone();
            move || call(&path, &request)
        });
        let incoming = server.next().unwrap();
        assert_eq!(incoming.request, request);
        let answer = serde_json::json!({
            "status": "rex",
            "reply": {"state":"live", "observed_at":5, "roster":{"sessions":[{"label":label}]}}
        });
        incoming.respond(serde_json::from_value(answer.clone()).unwrap());
        let response = caller.join().unwrap().unwrap();
        if label.len() == MAX_MESSAGE {
            assert!(matches!(
                response,
                Response::Error {
                    code: ErrorCode::Failed,
                    ..
                }
            ));
        } else {
            assert_eq!(serde_json::to_value(response).unwrap(), answer);
        }
    }
}

#[test]
fn rex_refuses_attach_and_arguments_to_list() {
    for op in [r#"{"op":"attach"}"#, r#"{"op":"list","endpoint":"other"}"#] {
        let request = format!(r#"{{"method":"rex","caller":{{}},"op":{op}}}"#);
        assert!(
            serde_json::from_str::<Request>(&request).is_err(),
            "{request}"
        );
    }
}

#[test]
fn focus_needs_both_native_ids_and_cannot_send_input() {
    let request = |op: &str| {
        serde_json::from_str::<Request>(&format!(r#"{{"method":"rex","caller":{{}},"op":{op}}}"#))
    };
    let focus = request(r#"{"op":"focus","session_id":"s","block_id":"b"}"#).unwrap();
    assert_eq!(focus.wait_seconds(), 0);
    for op in [
        r#"{"op":"focus","session_id":"s"}"#,
        r#"{"op":"focus","block_id":"b"}"#,
        r#"{"op":"focus","session_id":"s","block_id":"b","input":"run"}"#,
    ] {
        assert!(request(op).is_err());
    }
}

#[test]
fn doctor_names_one_saved_device_and_refuses_an_endpoint() {
    let request = |op: &str| {
        serde_json::from_str::<Request>(&format!(r#"{{"method":"rex","caller":{{}},"op":{op}}}"#))
    };
    // Reading the state the app holds waits for nothing; a probe waits.
    assert_eq!(request(r#"{"op":"doctor"}"#).unwrap().wait_seconds(), 0);
    assert_eq!(
        request(r#"{"op":"doctor","probe":true}"#)
            .unwrap()
            .wait_seconds(),
        crate::protocol::rex::DOCTOR_PROBE_WAIT_SECONDS
    );
    for op in [
        r#"{"op":"doctor","endpoint":"unix:///run/user/501/rex.sock"}"#,
        r#"{"op":"doctor","device":"d1","input":"ls"}"#,
        r#"{"op":"doctor","device":7}"#,
    ] {
        assert!(request(op).is_err(), "{op}");
    }
}
