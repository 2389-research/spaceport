//! The About box's review measurements: the counters and timings the slice-6
//! harness reads off a real window — frames asked for and presented, the time
//! the worker spends drawing one, the UI-thread scopes that present a picture,
//! and the wait for first art.
//!
//! Compiled with the tests and the integration fixtures only, and idle until a
//! harness begins a run: every hook checks one relaxed atomic first, so a
//! shipped box carries no recording and a fixture that is not measuring pays
//! nothing but the check.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Whether a harness has begun a run; checked before the recorder is locked.
static ENABLED: AtomicBool = AtomicBool::new(false);

/// What a timed scope was doing on the thread that ran it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `advance_about`: the clocks, the stale check and the request.
    Advance,
    /// A finished frame filed and the next request started.
    Finish,
    /// The stage view building its element.
    Render,
    /// The stage painting its picture, including the window's own upload.
    Paint,
}

/// A scope timed by `Drop`, so no return path loses its sample.
pub(crate) struct Scope {
    kind: Kind,
    started: Instant,
}

impl Drop for Scope {
    fn drop(&mut self) {
        record(self.kind, self.started.elapsed());
    }
}

/// One run's samples, in milliseconds.
#[derive(Clone, Debug, Default)]
pub(crate) struct Snapshot {
    pub(crate) requested: u64,
    pub(crate) presented: u64,
    pub(crate) worker: Vec<f64>,
    pub(crate) advance: Vec<f64>,
    pub(crate) finish: Vec<f64>,
    pub(crate) render: Vec<f64>,
    pub(crate) paint: Vec<f64>,
}

#[derive(Default)]
struct Recorder {
    requested: u64,
    presented: u64,
    worker: Vec<f64>,
    advance: Vec<f64>,
    finish: Vec<f64>,
    render: Vec<f64>,
    paint: Vec<f64>,
    /// When the open whose first art is being timed began.
    opening: Option<Instant>,
    /// The first art that open painted, in milliseconds from `opening`.
    art: Option<f64>,
}

impl Recorder {
    /// Starts this leg over: counters and samples empty, the open still timed.
    fn clear(&mut self) {
        *self = Self::default();
    }

    fn slot(&mut self, kind: Kind) -> &mut Vec<f64> {
        match kind {
            Kind::Advance => &mut self.advance,
            Kind::Finish => &mut self.finish,
            Kind::Render => &mut self.render,
            Kind::Paint => &mut self.paint,
        }
    }
}

static RECORDER: Mutex<Option<Recorder>> = Mutex::new(None);

fn edit(edit: impl FnOnce(&mut Recorder)) {
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let Ok(mut recorder) = RECORDER.lock() else {
        return;
    };
    let recorder = recorder.get_or_insert_with(Recorder::default);
    edit(recorder);
}

/// Begins a run: hooks record and the previous leg's samples are let go.
pub(crate) fn begin() {
    ENABLED.store(true, Ordering::Relaxed);
    edit(|recorder| recorder.clear());
}

/// Ends a run: hooks stop recording and the samples are let go.
pub(crate) fn end() {
    ENABLED.store(false, Ordering::Relaxed);
    if let Ok(mut recorder) = RECORDER.lock() {
        *recorder = None;
    }
}

/// The leg's counters and samples.
pub(crate) fn snapshot() -> Snapshot {
    if !ENABLED.load(Ordering::Relaxed) {
        return Snapshot::default();
    }
    let Ok(recorder) = RECORDER.lock() else {
        return Snapshot::default();
    };
    let Some(recorder) = recorder.as_ref() else {
        return Snapshot::default();
    };
    Snapshot {
        requested: recorder.requested,
        presented: recorder.presented,
        worker: recorder.worker.clone(),
        advance: recorder.advance.clone(),
        finish: recorder.finish.clone(),
        render: recorder.render.clone(),
        paint: recorder.paint.clone(),
    }
}

/// Starts timing the first art of one open.
pub(crate) fn opening() {
    edit(|recorder| {
        recorder.opening = Some(Instant::now());
        recorder.art = None;
    });
}

/// The first art the open being timed has painted, in milliseconds from its
/// [`opening`], once one has.
pub(crate) fn art_ms() -> Option<f64> {
    if !ENABLED.load(Ordering::Relaxed) {
        return None;
    }
    RECORDER
        .lock()
        .ok()
        .and_then(|recorder| recorder.as_ref().and_then(|recorder| recorder.art))
}

/// Records the first picture painted for the open being timed.
pub(crate) fn art_painted() {
    edit(|recorder| {
        if let (Some(started), None) = (recorder.opening, recorder.art) {
            recorder.art = Some(started.elapsed().as_secs_f64() * 1000.);
        }
    });
}

/// Records that the stage asked for a picture it did not have in hand.
pub(crate) fn requested() {
    edit(|recorder| recorder.requested += 1);
}

/// Records that a new picture reached the stage.
pub(crate) fn presented() {
    edit(|recorder| recorder.presented += 1);
}

/// Records one worker draw, in its own time.
pub(crate) fn worker(duration: Duration) {
    edit(|recorder| recorder.worker.push(millis(duration)));
}

/// Starts timing a UI scope.
pub(crate) fn scope(kind: Kind) -> Scope {
    Scope {
        kind,
        started: Instant::now(),
    }
}

fn record(kind: Kind, duration: Duration) {
    edit(|recorder| recorder.slot(kind).push(millis(duration)));
}

fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.
}

/// The `p`th percentile of `samples`, nearest rank: the p95 of a leg is the
/// sample 95% of the leg sits at or below.
pub(crate) fn percentile(samples: &[f64], p: usize) -> Option<f64> {
    if samples.is_empty() {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = (sorted.len() * p).div_ceil(100).saturating_sub(1);
    sorted.get(at).copied()
}

#[cfg(test)]
mod tests;
