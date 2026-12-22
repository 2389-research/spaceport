// ABOUTME: Host the checks that replay committed Rex captures and break them on purpose.
// ABOUTME: Load every capture from the crate's corpus so CI runs what is committed.

use super::*;

/// Every committed capture, through the same reader the replay tests use.
fn corpus() -> Vec<Fixture> {
    [
        include_str!("../../tests/fixtures/replay/epoch-empty.json"),
        include_str!("../../tests/fixtures/replay/one-session.json"),
    ]
    .into_iter()
    .map(|json| match Fixture::decode(json.as_bytes()) {
        Ok(fixture) => fixture,
        Err(error) => panic!("a committed capture does not decode: {error}"),
    })
    .collect()
}

/// One capture by name, for a case that reads one exchange.
fn capture(name: &str) -> Fixture {
    corpus()
        .into_iter()
        .find(|fixture| fixture.name == name)
        .unwrap_or_else(|| panic!("no committed capture is named {name}"))
}

/// The committed capture with one field replaced, published as a capture again.
fn doctored(name: &str, change: impl FnOnce(&mut Fixture)) -> Result<Fixture, Error> {
    let mut fixture = capture(name);
    change(&mut fixture);
    Fixture::decode(&fixture.encode()?)
}

/// The error the control epoch ended with.
fn ended(report: &Report) -> &crate::Error {
    match &report.outcome {
        Outcome::Ended(error) => error,
        other => panic!("expected the epoch to end, got {other:?}"),
    }
}

mod corpus_checks;
mod faults;
mod fixtures;
mod plans;
mod redaction;
mod refusals;
