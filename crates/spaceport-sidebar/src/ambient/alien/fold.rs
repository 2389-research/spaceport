//! Fold Engine: a navigation computer that crosses a star chart by folding it.
//! The chart is one flat sheet of twelve cells. A probe waits at one end of the
//! route drawn over it, and the engine folds the sheet a crease at a time until
//! it closes into a solid. The last seam to shut brings the two ends of the
//! route together, the probe steps across, and the sheet opens out again with
//! the probe at the far end.
//!
//! Every cell hangs from the one before it by the edge they share, so the sheet
//! is the same twelve cells whether it is flat or shut. It is laid out the same
//! from either end, and the engine turns it half round more than whole turns
//! while it is shut, so the far end stands where the near one did and the loop
//! has no seam. The camera and the light are [`space`](super::super::space)'s.

use super::super::strain;
use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, round, scale, sub},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
};

/// The sides of a cell, and the cells in each half of the sheet.
const SIDES: usize = 5;
const CELLS: usize = 6;
const STEP: f32 = TAU / SIDES as f32;
/// How long a cell's side is, and how far its sides and its corners stand from
/// its middle.
const SIDE: f32 = 24.;
const APOTHEM: f32 = 0.688_19 * SIDE;
const CORNER: f32 = 0.850_65 * SIDE;
/// How far a crease turns to close the solid, in radians, and how far the
/// solid's middle then stands from the crease both halves share.
const CREASE: f32 = 1.107_149;
const DEEP: f32 = 1.309_02 * SIDE;
/// The cell of a half that carries the end of the route, and the side of it the
/// end lies on.
const END_CELL: usize = 4;
const END_SIDE: usize = 2;

/// When each crease starts to fold, how long it takes, and when it starts to
/// open and how long that takes: the four outer cells, the cell they hang from,
/// and the crease between the halves.
const FOLDS: [(f32, f32, f32, f32); 6] = [
    (0.06, 0.1, 0.88, 0.1),
    (0.1, 0.1, 0.855, 0.1),
    (0.14, 0.1, 0.83, 0.1),
    (0.18, 0.1, 0.805, 0.1),
    (0.25, 0.12, 0.76, 0.12),
    (0.34, 0.12, 0.7, 0.13),
];
/// The last two of those: the crease above each half's outer cells, then the
/// one between the halves.
const NECK: usize = 4;
const HINGE: usize = 5;
/// When the last seam shuts, and how long the probe takes to step over it.
const SHUTS: f32 = 0.46;
const CROSSING: f32 = 0.045;

/// The rings of the well under the sheet, its spokes, and its widest ring.
const RINGS: usize = 7;
const SPOKES: usize = 24;
const WELL: f32 = 102.;
const STARS: usize = 60;

pub(super) fn plot(g: &mut G) {
    let engine = Engine::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(engine.covers());
    engine.well(&mut space);
    engine.sheet(&mut space);
    engine.route(&mut space);
    engine.probe(&mut space);
    engine.shock(&mut space);
    engine.stars(&mut space);
    engine.strain(&mut space);
    space.draw(g);
}

/// The engine at one instant.
struct Engine {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    q: f32,
    /// How near shut the sheet is, from flat to closed.
    shut: f32,
    /// How deep the well under the sheet is, which the review control sets.
    pull: f32,
    /// The well's rim, and the middle of the sheet.
    table: Pose,
    middle: V3,
    /// The cells of each half: the one on the shared crease, the one hung from
    /// it, then the four round that.
    cells: [[Pose; CELLS]; 2],
}

impl Engine {
    /// `t` of the way through the loop, with the review control at `m` and the
    /// machines under `load`.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let shut = 0.4 * fold(t, NECK) + 0.6 * fold(t, HINGE);
        let lean = 0.86 + 0.07 * (q + 0.6).sin();
        let table = Pose::FRONT
            .moved([0., 46., -10.])
            .turned([1., 0., 0.], lean);
        // The sheet lifts off the well and comes forward as it closes.
        let lifted = ramp(0.2, 0.44, t) * (1. - ramp(0.68, 0.92, t));
        let bob = 3. * (2. * q).sin();
        let turn = 0.32 + TAU * 1.5 * turned(t) + 0.12 * (2. * q).sin();
        let sheet = Pose::FRONT
            .moved([0., 28. - 50. * lifted + bob, 2. + 112. * lifted])
            .turned([1., 0., 0.], lean)
            .turned([0., 0., 1.], turn)
            .turned([1., 0., 0.], 0.05 * load * (9. * q).sin())
            .turned([0., 1., 0.], 0.05 * load * (11. * q).cos());
        let hinge = sheet.moved([0., 0., -DEEP * shut]);
        Self {
            t,
            load,
            q,
            shut,
            pull: 52. + 16. * m + 22. * load,
            table,
            middle: sheet.place([0.; 3]),
            cells: [0., TAU / 2.].map(|way| half(&hinge.turned([0., 0., 1.], way), t)),
        }
    }

    /// Every cell hides what is behind it.
    fn covers(&self) -> Vec<Cover> {
        let cells = self.cells.iter().flatten();
        cells
            .map(|&pose| Cover::Ring {
                pose,
                inner: 0.,
                outer: 0.9 * CORNER,
            })
            .collect()
    }

    /// How brightly the seam burns as it shuts.
    fn flash(&self) -> f32 {
        ramp(SHUTS - 0.012, SHUTS, self.t) * (1. - ramp(SHUTS, 0.62, self.t))
    }

    /// How far down the well's side is, `r` out from its middle.
    fn sunk(&self, r: f32) -> f32 {
        let deep = self.pull * (0.45 + 1.1 * self.shut) + 10. * self.flash();
        let share = r / WELL;
        // Under load waves run down it, all of them gone at the rim.
        let wave = 7. * self.load * (1. - share) * (0.16 * r + 6. * self.q).sin();
        wave - deep * (1. / (1. + 9. * share * share) - 0.1)
    }

    /// Driven hard, the well draws light down its side in spirals and strikes up
    /// at the sheet over it.
    fn strain(&self, space: &mut Space) {
        const FALLING: usize = 22;
        for n in 0..FALLING {
            let seed = |k: i32| hash(n as i32, k + 230);
            let f = fract(3. * self.t + seed(1));
            let at = |f: f32| {
                let r = WELL * (1. - 0.93 * f);
                let p = TAU * (n as f32 / FALLING as f32 + 0.6 * f * f);
                self.table.place(round(r, p, self.sunk(r) + 1.5))
            };
            let a = 0.6 * self.load * (TAU / 2. * f).sin();
            let trail = [at((f - 0.1).max(0.)), at((f - 0.05).max(0.)), at(f)];
            space.line(&trail, a, 2., Ink::Muted);
        }
        let pit = self.table.place([0., 0., self.sunk(0.)]);
        space.lamp(pit, 26., 0.5 * self.load, Ink::Muted);
        strain::arcs(space, self.t, self.load, |strike| {
            let cell = &self.cells[strike.pick(1, 2)][strike.pick(2, CELLS)];
            let r = 0.35 * WELL * strike.seed(3);
            let p = TAU * strike.seed(4);
            let from = self.table.place(round(r, p, self.sunk(r)));
            (from, cell.place([0.; 3]))
        });
    }

    /// The well the sheet's weight pulls in the space under it: deeper as the
    /// sheet closes and all its weight stands in one place.
    fn well(&self, space: &mut Space) {
        let sunk = |r: f32| self.sunk(r);
        space.part(Part::Plate, |space| {
            for ring in 1..=RINGS {
                let r = WELL * ring as f32 / RINGS as f32;
                let rim = ring == RINGS;
                let a = if rim { 0.42 } else { 0.26 };
                let ink = if rim { Ink::Muted } else { Ink::Primary };
                space.arc(&self.table, (r, sunk(r)), (0., TAU), a, 1., ink);
            }
            for ring in 1..RINGS {
                for wedge in 0..SPOKES / 2 {
                    let at = |ring: usize, wedge: usize| {
                        let r = WELL * ring as f32 / RINGS as f32;
                        let p = TAU * wedge as f32 / (SPOKES / 2) as f32;
                        self.table.place(round(r, p, sunk(r)))
                    };
                    let slope = [
                        at(ring, wedge),
                        at(ring, wedge + 1),
                        at(ring + 1, wedge + 1),
                        at(ring + 1, wedge),
                    ];
                    space.sheet(&slope, 0.12, Ink::Primary);
                }
            }
            for spoke in 0..SPOKES {
                let p = TAU * spoke as f32 / SPOKES as f32;
                let at = |f: f32| {
                    let r = WELL * (0.1 + 0.9 * f);
                    self.table.place(round(r, p, sunk(r)))
                };
                space.curve((8, 2), at, 0.17, 0.8, Ink::Primary);
                let long = spoke % 6 == 0;
                let out = if long { 1.09 } else { 1.04 };
                let tick = [at(1.), self.table.place(round(out * WELL, p, sunk(WELL)))];
                let ink = if long { Ink::Muted } else { Ink::Primary };
                space.line(&tick, 0.45, 1.1, ink);
            }
        });
    }

    /// The twelve cells, in one ink on the side that ends up inside the solid
    /// and in the other on the side that ends up out.
    fn sheet(&self, space: &mut Space) {
        for cells in &self.cells {
            for (n, pose) in cells.iter().enumerate() {
                self.cell(space, pose, n);
            }
        }
    }

    fn cell(&self, space: &mut Space, pose: &Pose, n: usize) {
        let inner = space.sees(pose.place([0.; 3]), pose.facing());
        let (ink, side) = if inner {
            (Ink::Muted, 1.)
        } else {
            (Ink::Primary, -1.)
        };
        // The rules sit clear of the sheet, on the side they are read from.
        let corner = |k: usize, share: f32| {
            let angle = STEP * (k as f32 + 0.5);
            pose.place(round(share * CORNER, angle, 0.3 * side))
        };
        let ring = |share: f32| -> [V3; SIDES + 1] { core::array::from_fn(|k| corner(k, share)) };
        let rim = ring(1.);
        let normal = scale(pose.facing(), side);
        space.face(&rim[..SIDES], normal, 0.22, ink);
        for k in 0..SIDES {
            space.line(&rim[k..k + 2], 0.58, 1.5, ink);
            space.line(&[corner(k, 0.34), corner(k, 0.92)], 0.26, 0.8, ink);
            space.dot(rim[k], 2.2, 0.5, ink);
        }
        for (share, a) in [(0.8, 0.2), (0.58, 0.32), (0.34, 0.5)] {
            space.line(&ring(share), a, 0.9, ink);
        }
        let burn = self.flash();
        if burn > 0. {
            space.face(&rim[..SIDES], normal, 0.2 * burn, Ink::Muted);
        }
        space.part(Part::Hud, |space| {
            let at = [0., 0., 0.4 * side];
            space.rune(pose, at, (4.6, 0.), 2 * n + 1, 0.55, ink);
        });
    }

    /// The end of the route on `half`, held `out` of the sheet's edge.
    fn end(&self, half: usize, out: f32) -> V3 {
        let angle = STEP * END_SIDE as f32;
        self.cells[half][END_CELL].place(round(APOTHEM + out, angle, 0.))
    }

    /// The way across the sheet, from the probe's end to the other, cell by
    /// cell, with light running along it.
    fn route(&self, space: &mut Space) {
        let way = self.way();
        for pair in way.windows(2) {
            space.line(pair, 0.6, 1.8, Ink::Primary);
            space.line(pair, 0.12, 6., Ink::Primary);
        }
        let from_near = self.t < SHUTS;
        for n in 0..4 {
            let f = fract(4. * self.t + n as f32 / 4.);
            let f = if from_near { f } else { 1. - f };
            let along = f * (way.len() - 1) as f32;
            let leg = (along as usize).min(way.len() - 2);
            let at = add(
                way[leg],
                scale(sub(way[leg + 1], way[leg]), along - leg as f32),
            );
            space.lamp(at, 6., 0.5 * (TAU / 2. * f).sin(), Ink::Primary);
        }
        for half in 0..2 {
            space.lamp(self.end(half, 0.), 7., 0.45, Ink::Muted);
        }
    }

    /// The middles of the cells the route crosses, between its two ends.
    fn way(&self) -> [V3; 9] {
        let middle = |half: usize, cell: usize| self.cells[half][cell].place([0., 0., 0.5]);
        let shared = self.cells[0][0].place([APOTHEM, 0., 0.5]);
        [
            self.end(0, 0.),
            middle(0, END_CELL),
            middle(0, 1),
            middle(0, 0),
            shared,
            middle(1, 0),
            middle(1, 1),
            middle(1, END_CELL),
            self.end(1, 0.),
        ]
    }

    /// Where the probe is: off the sheet's near end until the seam shuts, and
    /// off its far end from then on.
    fn berth(&self) -> V3 {
        let over = ramp(SHUTS, SHUTS + CROSSING, self.t);
        let (near, far) = (self.end(0, 9.), self.end(1, 9.));
        let hop = scale(sub(near, self.middle), 0.25 * (TAU / 2. * over).sin());
        add(add(near, scale(sub(far, near), over)), hop)
    }

    /// The probe: a cut stone turning in a ring of its own.
    fn probe(&self, space: &mut Space) {
        let at = self.berth();
        let flash = self.flash();
        let stand = Pose::FRONT.moved(at);
        let stone = stand
            .turned([0., 1., 0.], 3. * self.q)
            .turned([1., 0., 0.], 0.5);
        space.inside(|space| {
            space.gem(
                &stone,
                6.5,
                Finish {
                    ink: Ink::Muted,
                    face: 0.22,
                    edge: 0.6,
                    width: 1.1,
                },
            );
            let ring = stand
                .turned([1., 0., 0.], 1.1)
                .turned([0., 1., 0.], 0.5 * (2. * self.q).sin());
            space.arc(
                &ring,
                (11., 0.),
                (3. * self.q, 4.6),
                0.55,
                1.2,
                Ink::Primary,
            );
            space.lamp(at, 13. + 12. * flash, 0.4 + 0.2 * flash, Ink::Muted);
        });
    }

    /// The seam's shock: rings thrown off the solid as the two ends meet.
    fn shock(&self, space: &mut Space) {
        for n in 0..3 {
            let gone = (self.t - SHUTS - 0.02 * n as f32) / 0.17;
            if !(0. ..1.).contains(&gone) {
                continue;
            }
            let out = 1. - (1. - gone).powi(3);
            let ring = self.table.moved([0., 0., 38. + 24. * n as f32 * out]);
            let fade = 0.6 * (1. - gone);
            let ink = if n == 1 { Ink::Muted } else { Ink::Primary };
            space.arc(&ring, (30. + 78. * out, 0.), (0., TAU), fade, 2., ink);
        }
    }

    /// Stars drifting round over the well, drawn in toward the solid as it
    /// closes and let go as it opens.
    fn stars(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..STARS {
                let seed = |k: i32| hash(n as i32, k + 40);
                let turns = if n % 3 == 0 { 2. } else { 1. };
                let drawn = 1. - 0.3 * self.shut * seed(1);
                let r = (42. + 64. * seed(2)) * drawn;
                let up = 8. + 104. * seed(3) * drawn;
                let at = |back: f32| {
                    let p = TAU * seed(4) + turns * (self.q - back);
                    self.table.place(round(r, p, up))
                };
                let a = 0.2 + 0.34 * seed(5);
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                let trail = 0.05 + 0.1 * self.shut;
                space.line(&[at(2. * trail), at(trail), at(0.)], 0.45 * a, 0.8, ink);
                space.dot(at(0.), 1.1 + 1.2 * seed(6), a, ink);
            }
        });
    }
}

/// The cells of one half of the sheet, which runs out along the X axis of
/// `hinge` from the crease the halves share.
fn half(hinge: &Pose, t: f32) -> [Pose; CELLS] {
    let first = hung(hinge, 0.5 * CREASE * fold(t, HINGE));
    // The neck is two sides round from the shared crease.
    let neck = beside(&first, 2, CREASE * fold(t, NECK));
    core::array::from_fn(|n| match n {
        0 => first,
        1 => neck,
        _ => beside(&neck, n - 1, CREASE * fold(t, n - 2)),
    })
}

/// The cell on side `side` of `cell`, folded up by `angle` about that side.
fn beside(cell: &Pose, side: usize, angle: f32) -> Pose {
    let edge = cell
        .turned([0., 0., 1.], STEP * side as f32)
        .moved([APOTHEM, 0., 0.]);
    hung(&edge, angle)
}

/// A cell hung by its first side from `edge`, whose X axis runs out from it.
fn hung(edge: &Pose, angle: f32) -> Pose {
    edge.turned([0., 1., 0.], -angle)
        .moved([APOTHEM, 0., 0.])
        .turned([0., 0., 1.], TAU / 2.)
}

/// How far crease `crease` has folded, `t` of the way through the loop. It
/// closes slowly and shuts hard, and springs a little past flat as it opens.
fn fold(t: f32, crease: usize) -> f32 {
    let (folds, took, opens, opening) = FOLDS[crease];
    if t < opens {
        let gone = clamp((t - folds) / took);
        return gone * gone * (1.6 - 0.6 * gone);
    }
    let gone = clamp((t - opens) / opening);
    let left = 1. - gone;
    // Reaches flat, passes it by a tenth, and is still by the end.
    left * left * (1. - 2.2 * gone * pulse(1.6 * left))
}

/// How much of its turn the sheet has made: none until it is off the well, and
/// all of it before it is back.
fn turned(t: f32) -> f32 {
    let gone = clamp((t - 0.24) / 0.7);
    gone * gone * gone * (gone * (6. * gone - 15.) + 10.)
}

#[cfg(test)]
mod tests;
