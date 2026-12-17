// ABOUTME: Checks the correlation a resolved response's records name.
// ABOUTME: Reads the terms on the emitting thread through a minimal subscriber, adding no dependency.
use super::*;
use std::sync::{Arc, Mutex};

/// Collects what each event captured, read on the thread that emitted it.
struct Capture(Arc<Mutex<Vec<correlation::Correlation>>>);

impl tracing::Subscriber for Capture {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, _: &tracing::Event<'_>) {
        self.0.lock().unwrap().push(correlation::current());
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

#[test]
fn a_resolved_response_names_the_request_it_answers() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let bytes = br#"{"id":"gpui-7","result":null}"#;
    tracing::subscriber::with_default(Capture(seen.clone()), || {
        completed(bytes, "gpui-7", Instant::now()).unwrap();
    });
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1, "one completion record");
    assert_eq!(
        seen[0].operation.as_deref(),
        Some("gpui-7"),
        "the response names the dispatch that asked"
    );
    assert!(
        correlation::current().operation.is_none(),
        "the scope ends with the response, not with the connection"
    );
}

#[test]
fn a_refused_activation_names_the_operation_it_is_resent_for() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let activation = Barrier::new(
        Pending {
            id: "gpui-9".into(),
            method: Method::ClientShellSurfaceSet,
            bytes: Vec::new(),
            started: Instant::now(),
        },
        Vec::new(),
    );
    let (mut pending, mut barrier) = (None, Some(activation));
    let mut pipeline_barriers = true;
    let refusal = br#"{"id":"gpui-9","error":{"code":"endpoint_busy","message":"busy"}}"#;
    tracing::subscriber::with_default(Capture(seen.clone()), || {
        let due = receive(
            &mut pending,
            &mut barrier,
            &mut pipeline_barriers,
            "gpui-9".into(),
            true,
            refusal.to_vec(),
        )
        .unwrap();
        assert!(
            due.iter().all(Option::is_none),
            "a refusal delivers nothing"
        );
        assert!(!pipeline_barriers, "a refusal stops pipelining activation");
    });
    let seen = seen.lock().unwrap();
    assert!(!seen.is_empty(), "the refusal is recorded");
    assert!(
        seen.iter()
            .all(|record| record.operation.as_deref() == Some("gpui-9")),
        "every record names the dispatch, including the one captured after the answer resolved"
    );
    assert!(
        correlation::current().operation.is_none(),
        "the scope ends with the record, not with the connection"
    );
}

#[test]
fn a_response_answering_another_request_is_refused_before_any_record() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let bytes = br#"{"id":"gpui-8","result":null}"#;
    tracing::subscriber::with_default(Capture(seen.clone()), || {
        assert!(completed(bytes, "gpui-7", Instant::now()).is_err());
    });
    assert!(seen.lock().unwrap().is_empty());
}
