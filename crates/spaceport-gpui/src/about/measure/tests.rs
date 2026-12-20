//! The recorder behind the review harness: percentiles are nearest rank, and
//! a run records nothing until it begins and nothing once it ends.

use super::*;

/// The p95 of ten samples is the tenth, and the p50 the fifth: nearest rank,
/// so a leg shorter than a hundred samples still names a sample it took.
#[test]
fn a_percentile_is_nearest_rank() {
    let mut samples: Vec<f64> = (1..=10).map(f64::from).collect();
    samples.reverse();
    assert_eq!(percentile(&samples, 95), Some(10.));
    assert_eq!(percentile(&samples, 50), Some(5.));
    assert_eq!(percentile(&samples, 1), Some(1.));
    assert_eq!(percentile(&samples, 100), Some(10.));
    assert_eq!(percentile(&[], 95), None);
}

/// A run records between `begin` and `end` and nothing outside it.
#[test]
fn a_run_records_between_its_begin_and_its_end() {
    end();
    requested();
    assert_eq!(snapshot().requested, 0, "a hook recorded without a run");
    begin();
    requested();
    presented();
    worker(Duration::from_millis(2));
    {
        let _scope = scope(Kind::Paint);
    }
    let recorded = snapshot();
    assert_eq!(recorded.requested, 1);
    assert_eq!(recorded.presented, 1);
    assert_eq!(recorded.worker.len(), 1);
    assert_eq!(recorded.paint.len(), 1);
    requested();
    end();
    assert_eq!(snapshot().requested, 0, "a run recorded after its end");
}
