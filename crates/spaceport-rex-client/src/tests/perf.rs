//! Measure one path's cost on a deterministic harness and print the line the
//! Rex performance evidence records.
//!
//! Every cell of `docs/spaceport/evidence/rex-p1-perf-baselines.md` is one
//! `Samples`, so one spelling names one number. The shape matches
//! `crates/spaceport-acp/src/session/tests/performance.rs`. Nothing here waits:
//! a sample is the elapsed time of a call that already completed.
use std::time::Duration;

/// One path's samples, in microseconds, in the order they were taken.
pub(crate) struct Samples {
    label: &'static str,
    micros: Vec<f64>,
}

impl Samples {
    pub(crate) fn new(label: &'static str, capacity: usize) -> Self {
        Self {
            label,
            micros: Vec::with_capacity(capacity),
        }
    }

    pub(crate) fn push(&mut self, elapsed: Duration) {
        self.micros.push(elapsed.as_secs_f64() * 1_000_000.0);
    }

    /// Prints one line for this path and answers the p95, which is the number a
    /// recorded budget is compared with.
    pub(crate) fn report(&mut self) -> f64 {
        assert!(!self.micros.is_empty(), "{} measured nothing", self.label);
        self.micros.sort_by(f64::total_cmp);
        let at = |percent: usize| {
            self.micros[(self.micros.len() * percent)
                .div_ceil(100)
                .saturating_sub(1)]
        };
        let total: f64 = self.micros.iter().sum();
        let p95 = at(95);
        eprintln!(
            "PERF rex {} n={} us p50={:.1} p95={p95:.1} max={:.1} total={total:.1}",
            self.label,
            self.micros.len(),
            at(50),
            self.micros[self.micros.len() - 1],
        );
        p95
    }
}

/// The p95 budget this run was given for one path, if any. A recorded budget
/// lives in the evidence note, so a run without one measures and does not claim.
pub(crate) fn budget_micros(variable: &str) -> Option<f64> {
    std::env::var(variable).ok().map(|value| {
        value
            .parse()
            .unwrap_or_else(|_| panic!("{variable} is not a number of microseconds: {value:?}"))
    })
}

/// Prints the size of one payload the path carried, which costs no clock.
pub(crate) fn report_size(label: &str, bytes: usize) {
    eprintln!("PERF rex {label} bytes={bytes}");
}
