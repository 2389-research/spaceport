// ABOUTME: Checks the connection and operation a captured record names.
// ABOUTME: Keeps every case thread-local so no test changes another's capture.
use super::*;

fn capture_one(emit: impl FnOnce()) -> Record {
    let (capture, queued, _) = sink(QUEUE);
    tracing::subscriber::with_default(subscriber(capture, TARGETS), emit);
    let mut records = queued_records(&queued);
    assert_eq!(records.len(), 1);
    records.remove(0)
}

#[test]
fn a_record_names_its_threads_connection_and_operation() {
    let scope = spaceport_client::correlation::enter(Connection {
        endpoint: Some("ssh:build".into()),
        epoch: 4,
        boot: Some("boot-a".into()),
    });
    let operation = spaceport_client::correlation::operation("gpui-7");
    let record =
        capture_one(|| tracing::info!(target: "spaceport_client::session", "request sent"));
    drop((operation, scope));
    assert_eq!(
        record.correlation,
        Correlation {
            connection: Some(Connection {
                endpoint: Some("ssh:build".into()),
                epoch: 4,
                boot: Some("boot-a".into()),
            }),
            operation: Some("gpui-7".into()),
        }
    );
    let body = record.body();
    assert!(body.contains("correlation.endpoint=ssh:build"), "{body}");
    assert!(body.contains("correlation.epoch=4"), "{body}");
    assert!(body.contains("correlation.boot=boot-a"), "{body}");
    assert!(body.contains("correlation.operation=gpui-7"), "{body}");
}

#[test]
fn a_record_without_correlation_omits_it_from_the_file_and_the_line() {
    let record = capture_one(|| tracing::info!(target: "spaceport_gpui", "paint"));
    assert!(record.correlation.is_empty());
    let encoded = serde_json::to_string(&record).unwrap();
    assert!(!encoded.contains("correlation"), "{encoded}");
    assert!(!record.line().contains("correlation."));
}

#[test]
fn correlation_terms_are_bounded_and_stripped_like_untrusted_text() {
    let long = "b".repeat(MAX_BOOT_BYTES + 64);
    let _scope = spaceport_client::correlation::enter(Connection {
        endpoint: Some("local".into()),
        epoch: 9,
        boot: Some(format!("bad\u{1b}boot\n{long}")),
    });
    let record = capture_one(|| tracing::info!(target: "spaceport_gpui", "paint"));
    let boot = record.correlation.connection.unwrap().boot.unwrap();
    assert!(!boot.contains('\u{1b}') && !boot.contains('\n'), "{boot:?}");
    assert!(boot.len() <= MAX_BOOT_BYTES, "{boot:?}");
    assert!(record.truncated, "bounding a term marks the record");
}

#[test]
fn a_file_line_written_before_correlation_still_parses() {
    let line = concat!(
        r#"{"type":"event","level":"INFO","timestamp":"[2025-09-26 15:03:45]","#,
        r#""target":"spaceport_gpui","namespace":"spaceport_gpui","message":"paint","#,
        r#""fields":{},"spans":[],"truncated":false}"#,
    );
    let record: Record = serde_json::from_str(line).unwrap();
    assert!(record.correlation.is_empty());
}
