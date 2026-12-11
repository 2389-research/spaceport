//! Spreads the work every host does on the same schedule. Hosts connect
//! together at launch and drop together when the network goes, so a job timed
//! from then runs for all of them on one frame: a burst of SSH commands and
//! redraws instead of a steady trickle.

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    time::Duration,
};

/// Steps a share can land on: enough that a handful of hosts rarely takes the
/// same one, few enough to keep the arithmetic exact.
const STEPS: u64 = 1024;

/// A share in `0.0..1.0`, the same for the same key on every call and spread
/// evenly across keys.
pub(crate) fn share(key: &(impl Hash + ?Sized)) -> f32 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    (hasher.finish() % STEPS) as f32 / STEPS as f32
}

/// `interval` made a little longer or shorter for `key`, by up to a quarter,
/// keeping the average: hosts timed together once soon fall apart.
pub fn period(key: &(impl Hash + ?Sized), interval: Duration) -> Duration {
    interval.mul_f32(0.75 + share(key) / 2.)
}
