//! The residue a committed switch carries into the next drawing: the batch it
//! takes, the handful of batches an open keeps, and the fade that retires them.
//!
//! A batch is immutable once it is taken. It holds points of the *last frame's*
//! geometry — normalized x/y, the tangent the geometry runs at, the channel and
//! the stable feature id — thinned to [`POINTS`] evenly spaced through the
//! source and kept in the order the scene presented them, so the same switch
//! always carries the same points. It is never a screenshot, a caption, a
//! pointer log or anything a terminal printed, and the model never feeds one
//! back in as a fresh frame's geometry: the receiving drawing maps them into its
//! own picture and draws its own shapes over them.
//!
//! Ages are visible seconds, so a quick switch neither takes a batch nor resets
//! the age of one already fading, and the sixth second retires it whether the
//! song restarted or not.

use super::Sample;
use crate::about::catalog::Scene;

/// The most points one batch carries.
pub(in crate::about) const POINTS: usize = 64;

/// The most batches one open keeps.
pub(in crate::about) const BATCHES: usize = 3;

/// The peak opacity of the newest batch and of the two behind it.
pub(in crate::about) const PEAK: [f32; 3] = [0.24, 0.12, 0.06];

/// How long a batch lives, in visible seconds.
pub(in crate::about) const LIFE: f64 = 6.;

/// The 4 × 4 ordered dither Pixel places residue with. Its thresholds are the
/// tile's own, so the pattern is stable for a point — a residue does not crawl
/// while the picture moves — and the share of the tile it fills is the mean
/// opacity the Vector treatment draws the batch at.
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/// One immutable batch of residue: the points a committed switch took from the
/// last frame's geometry, and the visible second it took them at.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Batch {
    /// The visible second the switch happened at: the age is measured from it.
    born: f64,
    /// The scene the points were taken from: the one that left the stage.
    from: Scene,
    /// The points, in the order the scene presented them.
    points: Vec<Sample>,
}

impl Batch {
    /// How old the batch is at `visual` visible seconds.
    pub(crate) fn age(&self, visual: f64) -> f64 {
        visual - self.born
    }

    /// The scene the points were taken from, which the receiving drawing needs:
    /// it maps a batch by what drew it, not by what it looks like.
    pub(crate) fn from(&self) -> Scene {
        self.from
    }

    /// The points it carries, evenly spaced through the source and in its own
    /// order.
    pub(crate) fn points(&self) -> &[Sample] {
        &self.points
    }
}

/// The opacity the batch of `rank` — newest first — is drawn at `age` visible
/// seconds old: that rank's peak, faded by the square of the six seconds it
/// lives, and gone at the last of them.
pub(in crate::about) fn fade(rank: usize, age: f64) -> f32 {
    let peak = PEAK.get(rank).copied().unwrap_or(0.);
    let left = (1. - age / LIFE).max(0.) as f32;
    peak * left * left
}

/// Whether the point at `x`, `y` of Pixel's own raster is drawn at `peak`
/// opacity: a stable ordered dither over a 4 × 4 tile, so a batch shows the same
/// mean opacity in both treatments and its pattern never moves.
pub(in crate::about) fn dithered(peak: f32, x: i32, y: i32) -> bool {
    let cell = (y & 3) * 4 + (x & 3);
    let threshold = (f32::from(BAYER[cell as usize]) + 0.5) / 16.;
    peak > threshold
}

/// The batches one open carries, newest first.
#[derive(Clone, Debug, Default)]
pub(in crate::about) struct Batches(Vec<Batch>);

impl Batches {
    /// Takes the batch `visual` seconds in from `presented`, which `from` drew:
    /// up to [`POINTS`] of its points, evenly spaced through it and kept in the
    /// order the scene presented them. The oldest batch makes room, so an open
    /// never carries more than [`BATCHES`].
    pub(in crate::about) fn take(&mut self, presented: &[Sample], visual: f64, from: Scene) {
        let count = presented.len().min(POINTS);
        if count == 0 {
            return;
        }
        let points = (0..count)
            .map(|index| presented[index * presented.len() / count])
            .collect();
        self.0.insert(
            0,
            Batch {
                born: visual,
                from,
                points,
            },
        );
        self.0.truncate(BATCHES);
    }

    /// Retires the batches that have lived their [`LIFE`].
    pub(in crate::about) fn advance(&mut self, visual: f64) {
        self.0.retain(|batch| batch.age(visual) < LIFE);
    }

    /// The batches, newest first.
    pub(in crate::about) fn iter(&self) -> impl Iterator<Item = &Batch> {
        self.0.iter()
    }

    /// Drops every batch, which is what a switch under a still and the host's
    /// reduced motion coming on both ask for.
    pub(in crate::about) fn clear(&mut self) {
        self.0.clear();
    }
}
