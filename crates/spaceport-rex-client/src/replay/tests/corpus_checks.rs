// ABOUTME: Replay every committed capture unbroken and compare it to its own snapshot.
// ABOUTME: Prove the client writes each captured request once and publishes once.

use super::*;
use crate::replay::fixture::Direction;
use crate::replay::plan::Injection;

#[::std::prelude::v1::test]
fn every_committed_capture_converges_on_its_own_snapshot() -> crate::Result<()> {
    for fixture in corpus() {
        let report = replay(&fixture, &Plan::Clean)?;
        assert!(report.converged(), "{}: {:?}", fixture.name, report.outcome);
        assert_eq!(report.published, [Some(fixture.expected.clone())]);
        assert_eq!(report.handshakes, 1);
        // No duplicate write and no replay: every captured request, exactly once.
        assert_eq!(report.writes, fixture.methods().len(), "{}", fixture.name);
        assert!(!report.refused);
        assert_eq!(report.receipts, 0);
        assert_eq!(report.plan, Plan::Clean);
    }
    Ok(())
}

#[::std::prelude::v1::test]
fn a_capture_that_disagrees_with_its_projection_reports_the_roster_divergence() -> crate::Result<()>
{
    let mut fixture = capture("epoch-empty");
    // The capture's exchange serves an empty roster; the expectation claims one session.
    fixture.expected = capture("one-session").expected;
    let report = replay(&fixture, &Plan::Clean)?;
    let Outcome::Roster { actual, expected } = &report.outcome else {
        panic!("expected a roster divergence, got {:?}", report.outcome);
    };
    assert!(actual.sessions.is_empty());
    assert_eq!(expected, &fixture.expected);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_capture_is_replayed_only_against_the_target_it_recorded() -> crate::Result<()> {
    let fixture = doctored("epoch-empty", |fixture| {
        fixture.target.account = "another-account".to_owned();
    })?;
    // The server still answers with the recorded account, so the verified identity
    // is not the capture's target and the epoch ends before any session read.
    let report = replay(&fixture, &Plan::Clean)?;
    assert_eq!(report.writes, 4);
    assert!(
        matches!(ended(&report), crate::Error::Identity),
        "{:?}",
        report.outcome
    );
    Ok(())
}

#[::std::prelude::v1::test]
fn a_seeded_corpus_converges_or_ends_without_a_stray_write() -> crate::Result<()> {
    for fixture in corpus() {
        for seed in 0..16 {
            let plan = Plan::seeded(&fixture, seed)?;
            let report = replay(&fixture, &plan)?;
            assert!(
                !matches!(report.outcome, Outcome::Write(_)),
                "{} seed {seed}: {:?}",
                fixture.name,
                report.outcome
            );
            // A restart is the only fault that never lets the epoch converge.
            assert_eq!(report.handshakes, 1, "{} seed {seed}", fixture.name);
            assert!(report.writes <= fixture.methods().len());
            assert_eq!(report.plan, plan);
        }
    }
    Ok(())
}

#[::std::prelude::v1::test]
fn the_same_seed_replays_to_the_same_outcome() -> crate::Result<()> {
    for fixture in corpus() {
        for seed in 0..16 {
            let plan = Plan::seeded(&fixture, seed)?;
            let first = shape(&replay(&fixture, &plan)?);
            let second = shape(&replay(&fixture, &plan)?);
            assert_eq!(first, second, "{} seed {seed}", fixture.name);
        }
    }
    Ok(())
}

/// Everything a reader compares between two runs of one plan.
fn shape(report: &Report) -> (usize, usize, bool, String) {
    let outcome = match &report.outcome {
        Outcome::Converged => "converged".to_owned(),
        Outcome::Ended(error) => format!("ended: {error}"),
        Outcome::Roster { .. } => "roster".to_owned(),
        Outcome::Write(mismatch) => format!("write: {mismatch:?}"),
    };
    (report.writes, report.receipts, report.refused, outcome)
}

/// Every named checkpoint of every committed capture, with the faults it carries
/// and the ones it refuses: a plan the capture cannot support is refused by
/// name, and a supported one resolves to its own frame. Neither list is written
/// down here — both come from `Fixture::checkpoints` and `Fault::ALL`.
#[::std::prelude::v1::test]
fn a_capture_carries_only_the_faults_it_can_and_refuses_the_rest_by_name() -> crate::Result<()> {
    for fixture in corpus() {
        let named = fixture.checkpoints();
        assert!(!named.is_empty(), "{} names no checkpoint", fixture.name);
        for checkpoint in &named {
            let frame = fixture.checkpoint(checkpoint).unwrap_or_else(|| {
                panic!(
                    "{}: named checkpoint {checkpoint} does not resolve",
                    fixture.name
                )
            });
            let direction = fixture.frames[frame].direction;
            let later_in = fixture.frames[frame + 1..]
                .iter()
                .any(|later| later.direction == Direction::In);
            for fault in Fault::ALL {
                let plan = Plan::at(checkpoint, fault);
                let resolved = plan.injection(&fixture);
                if fault.direction() != direction {
                    assert!(
                        matches!(resolved, Err(Error::Inapplicable(that)) if that == fault),
                        "{}: {checkpoint} / {fault:?} should be inapplicable, got {resolved:?}",
                        fixture.name
                    );
                } else if fault == Fault::Reorder && !later_in {
                    assert!(
                        matches!(resolved, Err(Error::Fault(that)) if that == fault),
                        "{}: {checkpoint} / reorder has no later frame to take, got {resolved:?}",
                        fixture.name
                    );
                } else {
                    assert_eq!(
                        resolved?,
                        Some(Injection { fault, frame }),
                        "{}: {checkpoint} / {fault:?}",
                        fixture.name
                    );
                }
            }
        }
        // A checkpoint the capture does not name is refused by the name it was given.
        for fault in Fault::ALL {
            assert!(
                matches!(
                    Plan::at("no-such-checkpoint", fault).injection(&fixture),
                    Err(Error::Unknown(ref name)) if name == "no-such-checkpoint"
                ),
                "{}: a checkpoint the capture does not name was taken",
                fixture.name
            );
        }
    }
    Ok(())
}
