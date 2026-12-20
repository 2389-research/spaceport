//! Where residue lies on Outer Track's rings: the one receiving geometry B1 has
//! so far, and the one the kit's goldens measure directly.
//!
//! A point a switch saved is placed by its own coordinates: the art's height
//! chooses a ring band, the art's width starts the orbit round that band and the
//! channel shifts how fast it turns. The band is `round(22y)` — halves rounded
//! up — with the three rows the ring plane leaves out folded into the band on
//! the point's own side of the gap, so a residue never falls into a gap the
//! scene draws and two points either side of it stay apart. The orbit itself is
//! the scene's own: [`outer::ring_point`] flattened onto the ring plane and
//! turned onto its incline, which is why the target the kit's analytic geometry
//! gives is reproduced here to a fraction of a logical unit.
//!
//! Over the first [`ARRIVAL`] seconds the point travels from where it was saved
//! to its orbit along `u²(3 − 2u)`, so it leaves and arrives at rest, and after
//! that it keeps turning with the ring it belongs to. Both ends of the travel
//! are in Vector's logical units: a residue that arrived in normalized
//! coordinates would have to be multiplied by the box it is drawn in, and the
//! kit's goldens are measured in the scene's own space.

use super::Point;
use crate::about::render::vector::{self, Pos};
use crate::about::render::{math, outer};

/// How many bands the art's height is divided into: the rings' plane reads
/// `round(22y)`, so band 0 is the art's top edge and band 22 its bottom.
const BANDS: f32 = 22.;

/// The three rows the ring plane leaves out, and the two it folds them into: the
/// kit omits the 181 + 5.2i radii at 15, 16 and 17.
const OMITTED: (i32, i32) = (15, 17);
const UPPER: i32 = 14;
const LOWER: i32 = 18;

/// Where the fold splits the art: the rows below it take the band under the gap
/// and the rows above it take the one over.
const SPLIT: f32 = 16. / 22.;

/// The first ring radius and the pitch between the rings: `181 + 5.2 band`.
const FIRST: f32 = 181.;
const PITCH: f32 = 5.2;

/// How fast a point's orbit turns: a full turn along the art's width, and a
/// further `.22 + .035 channel` radians a second of visible motion.
const RATE: f32 = 0.22;
const CHANNEL_RATE: f32 = 0.035;

/// How long a point takes to travel from where it was saved to its orbit.
const ARRIVAL: f32 = 0.8;

/// Where one point of residue lies on Outer Track's rings `age` visible seconds
/// into the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Orbit {
    /// The angle round its ring it has reached at this age, in radians.
    pub(crate) angle: f32,
    /// The ring band it orbits in, after the rows the plane leaves out fold into
    /// their neighbours.
    pub(crate) band: i32,
    /// The radius of its ring, which is also the plane's own radius before the
    /// incline turns it: what the occlusion test and the orbital tangent read.
    pub(crate) major: f32,
    /// Where it is at this age, in Vector's logical units.
    pub(crate) position: Pos,
    /// Where its orbit is, in Vector's logical units.
    pub(crate) target: Pos,
}

/// The band the art's height `y` orbits in, with the omitted rows folded into
/// the band on the point's own side of the gap.
pub(in crate::about) fn band(y: f32) -> i32 {
    let band = (y * BANDS + 0.5).floor() as i32;
    if (OMITTED.0..=OMITTED.1).contains(&band) {
        if y < SPLIT { UPPER } else { LOWER }
    } else {
        band
    }
}

/// Where the point `at`, saved from `channel`'s branch, lies `age` visible
/// seconds into the drawing: its band's ring, reached from where it was saved
/// over [`ARRIVAL`] and turned by `.22 + .035 channel` radians a second since.
pub(in crate::about) fn orbit(at: Point, channel: u8, age: f64) -> Orbit {
    let band = band(at.y);
    let major = FIRST + PITCH * band as f32;
    let angle = math::TAU * at.x + (RATE + CHANNEL_RATE * f32::from(channel)) * age as f32;
    let target = outer::ring_point(outer::CENTRE, major, angle);
    let saved = Pos {
        x: vector::UNITS_WIDTH * at.x,
        y: vector::UNITS_HEIGHT * at.y,
    };
    let mix = progress(age);
    Orbit {
        angle,
        band,
        major,
        position: Pos {
            x: math::lerp(saved.x, target.x, mix),
            y: math::lerp(saved.y, target.y, mix),
        },
        target,
    }
}

/// The share of the way a point has travelled `age` visible seconds in, eased:
/// `u²(3 − 2u)` at `u = age / [`ARRIVAL`]` held to 0..1, so it leaves where it was
/// saved and arrives on its orbit at rest.
pub(in crate::about) fn progress(age: f64) -> f32 {
    let u = math::clamp(age as f32 / ARRIVAL);
    u * u * (3. - 2. * u)
}
