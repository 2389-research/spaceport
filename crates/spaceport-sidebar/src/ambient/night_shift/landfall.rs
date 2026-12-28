//! Landfall: a watch tower on its rock, sweeping two beams round an anchorage at
//! night, with one tender on the swell for each agent the fleet lists.
//!
//! The viewer rides just above the water, so the near tenders loom and the far
//! ones ride up toward the horizon. The beams come round in a full circle: one
//! crosses the fleet, lighting each sail as it goes, and then looks the viewer in
//! the eye. A working tender throws a wake, a blocked one sends up a flare, and
//! once a loop a sea breaks over the rock.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Pose, Space, V3, add, scale},
    stage::{TAU, clamp, fract, hash, ramp},
};
use super::{
    bench::Bench,
    stand::{Lot, deck, finish, hoop, lots, token, wall},
    support::{SIDES, ink, stars},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The room one anchorage is composed for, and the most a gap earns.
const LOT: (f32, f32) = (420., 600.);
const MOST: f32 = 3.;
/// How far the viewer looks down on the water, and how far away the eye is.
const TILT: f32 = 0.5;
const EYE: f32 = 340.;
/// How far off the tower's rock stands.
const ROCK: f32 = -78.;
/// How far a beam carries, and the pieces it fades out in.
const CARRIES: f32 = 270.;
const PIECES: usize = 6;
/// The size under which a tender is drawn plainly.
const PLAIN: f32 = 12.5;
/// When the sea breaks on the rock, and how long the spray hangs.
const BREAKS: f32 = 0.6;
const HANGS: f32 = 0.15;

pub(super) fn plot(b: &Bench, g: &mut G) {
    let few = 1. + (b.x * b.y / 28_000.).min(2.);
    stars(b, g, (30. * few) as usize, -b.y, -0.1 * b.y);
    for lot in lots(b, LOT, MOST) {
        let bay = Anchorage::at(g.t, b.load, &lot);
        let mut space = Space::behind(bay.covers());
        bay.sky(&mut space);
        // The surface is one sheet: the tower does not cut its shadow out of it.
        space.inside(|space| bay.sea(space));
        bay.rock(&mut space);
        bay.tower(&mut space);
        bay.beams(&mut space);
        bay.tenders(&mut space, &lot);
        bay.spray(&mut space);
        b.within(lot.at, 1.).show(g, space);
    }
}

/// The anchorage at one instant.
struct Anchorage {
    t: f32,
    load: f32,
    sea: Pose,
    /// Half the gap's height, and how far below its middle the water's own middle
    /// sits.
    high: f32,
    foot: f32,
    /// Half the gap's width.
    wide: f32,
    /// The height of the tower's lantern over the water.
    lantern: f32,
}

impl Anchorage {
    fn at(t: f32, load: f32, lot: &Lot) -> Self {
        let t = fract(t + 0.25 * lot.i as f32);
        let high = lot.half.1.min(330.);
        let foot = 0.25 * high;
        Self {
            t,
            load,
            sea: deck([0., foot, 0.], TILT + 0.02 * (TAU * t).sin(), 0.),
            high,
            foot,
            wide: lot.half.0,
            lantern: 0.8 * high,
        }
    }

    /// Where the tower's rock stands across the water.
    fn rock_x(&self) -> f32 {
        -0.47 * self.wide
    }

    fn covers(&self) -> Vec<Cover> {
        let half = self.lantern / 2.;
        vec![Cover::Panel {
            pose: wall(&self.sea, [self.rock_x(), ROCK, half], 0.),
            half: (9., half),
        }]
    }

    /// How far toward the viewer the water is that shows `y` below the middle.
    fn reach(&self, y: f32) -> f32 {
        EYE * (y - self.foot) / (EYE * TILT.sin() + TILT.cos() * y)
    }

    /// How high the swell stands at a point of the water: two trains crossing.
    fn swell(&self, u: f32, v: f32) -> f32 {
        let q = TAU * self.t;
        2.6 * (0.045 * u + 0.06 * v - 2. * q).sin() + 1.7 * (0.07 * u - 0.035 * v + 3. * q).sin()
    }

    fn afloat(&self, u: f32, v: f32) -> V3 {
        self.sea.place([u, v, self.swell(u, v)])
    }

    /// Which way beam `n` points round the tower.
    fn bearing(&self, n: usize) -> f32 {
        TAU * self.t + PI * n as f32 - 0.6
    }

    /// How brightly the beams light a point of the water, in 0..1.
    fn lit(&self, u: f32, v: f32) -> f32 {
        let toward = (v - ROCK).atan2(u - self.rock_x());
        (0..2)
            .map(|n| (self.bearing(n) - toward).cos().max(0.).powi(40))
            .fold(0., f32::max)
    }

    /// The moon, and the coast along the horizon.
    fn sky(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            let moon = Pose::FRONT.moved([0.67 * self.wide, -0.98 * self.high, -120.]);
            let r = 27.;
            let disc: [V3; 24] = core::array::from_fn(|n| {
                let (sin, cos) = (TAU * n as f32 / 24.).sin_cos();
                moon.place([r * cos, r * sin, 0.])
            });
            space.face(&disc, moon.facing(), 0.5, Ink::Muted);
            space.arc(&moon, (r, 0.), (0., TAU), 0.9, 1.4, Ink::Muted);
            for (x, y, r) in [
                (-8., -6., 6.),
                (9., 4., 4.),
                (-3., 12., 3.4),
                (7., -13., 3.),
            ] {
                hoop(
                    space,
                    &moon.moved([x, y, 0.]),
                    (r, 0.),
                    0.7,
                    0.9,
                    Ink::Muted,
                );
            }
            for (row, back) in [(0, -420.), (1, -350.)] {
                let ridge: Vec<V3> = (0..=20)
                    .map(|n| {
                        let u = 0.31 * self.wide * (n as f32 - 10.);
                        let peak = hash(n, 61 + row) * 30. + 14. * (0.02 * u + row as f32).cos();
                        self.sea.place([u, back, peak.max(2.)])
                    })
                    .collect();
                space.line(&ridge, 0.8, 1.2, Ink::Primary);
            }
        });
    }

    /// The water: its surface, the crests that run across it, and the glitter the
    /// moon and the beams pick out.
    fn sea(&self, space: &mut Space) {
        let near = self.reach(self.high + 30.);
        let far = -330.;
        let at = |across: f32, down: f32| {
            let v = far + (near - far) * down;
            let wide = 1.25 * self.wide * (EYE - TILT.cos() * v) / EYE;
            self.afloat(wide * (2. * across - 1.), v)
        };
        space.part(Part::Plate, |space| {
            space.drape((7, 9), at, finish(Ink::Primary, 0.3, 0., 1.));
            for row in 0..14 {
                let down = (row as f32 + 0.5) / 14.;
                space.curve((12, 4), |x| at(x, down), 0.3, 0.9, Ink::Primary);
            }
        });
        space.part(Part::Atmosphere, |space| {
            for n in 0..66 {
                let v = far + (near - far) * hash(n, 63);
                let path = n % 3 == 0;
                let wide = self.wide * (EYE - TILT.cos() * v) / EYE;
                let u = if path {
                    0.66 * wide + 26. * (hash(n, 64) - 0.5)
                } else {
                    wide * (2. * hash(n, 64) - 1.)
                };
                let beat = (0.5 + 0.5 * (2. * TAU * self.t + TAU * hash(n, 65)).sin()).powi(2);
                let a = beat * (if path { 0.5 } else { 0.16 } + 0.5 * self.lit(u, v));
                let half = 2. + 4. * hash(n, 66);
                let dash = [u - half, u + half].map(|u| add(self.afloat(u, v), [0., -0.5, 0.]));
                space.line(&dash, a, 1.1, Ink::Muted);
            }
        });
    }

    /// The rock the tower stands on, with the surf round its foot.
    fn rock(&self, space: &mut Space) {
        let foot = self.sea.moved([self.rock_x(), ROCK, 0.]);
        let stone = finish(Ink::Primary, 0.42, 0.8, 1.2);
        let profile = [(45., -3.), (38., 8.), (27., 15.), (19., 24.), (0., 26.)];
        space.lathe(&foot.turned([0., 0., 1.], 0.4), &profile, 9, stone);
        let house = foot.moved([22., 11., 21.]);
        space.block(&house, [8., 6., 6.], stone);
        let ridge = [[-8., 0., 11.], [8., 0., 11.]];
        for side in SIDES {
            let eave = [[8., 6.5 * side, 6.], [-8., 6.5 * side, 6.]];
            let roof = [ridge[0], ridge[1], eave[0], eave[1]].map(|p| house.place(p));
            space.sheet(&roof, 0.24, Ink::Primary);
            space.line(
                &[roof[0], roof[1], roof[2], roof[3], roof[0]],
                0.5,
                1.,
                Ink::Primary,
            );
        }
        space.lamp(house.place([0., 6.4, 0.]), 4., 0.5, Ink::Muted);
        for ring in 0..3 {
            let age = fract(2. * self.t + ring as f32 / 3.);
            let surf = foot.moved([0., 0., -1.]);
            hoop(
                space,
                &surf,
                (46. + 15. * age, 0.),
                0.46 * (1. - age) * ramp(0., 0.1, age),
                1.1,
                Ink::Muted,
            );
        }
    }

    /// The watch tower: a banded shaft, its gallery, and the lantern under its cap.
    fn tower(&self, space: &mut Space) {
        let foot = self.sea.moved([self.rock_x(), ROCK, 0.]);
        let top = self.lantern - 9.;
        let width = |up: f32| 13. - 5.4 * up;
        const BANDS: usize = 6;
        for band in 0..BANDS {
            let share = |n: usize| n as f32 / BANDS as f32;
            let level = |up: f32| 24. + (top - 24.) * up;
            let (low, high) = (share(band), share(band + 1));
            let ink = if band % 2 == 1 {
                Ink::Muted
            } else {
                Ink::Primary
            };
            let profile = [(width(low), level(low)), (width(high), level(high))];
            space.lathe(&foot, &profile, 12, finish(ink, 0.5, 0.8, 1.2));
        }
        // The shaft's two sides, which a turned shape has no line of its own for.
        for side in SIDES {
            let wall =
                [0., 0.5, 1.].map(|up| foot.place([side * width(up), 0., 24. + (top - 24.) * up]));
            space.line(&wall, 0.95, 1.4, Ink::Primary);
        }
        let steel = finish(Ink::Primary, 0.4, 0.9, 1.3);
        let gallery = [(7.6, top), (13., top + 1.), (13., top + 3.), (6., top + 3.)];
        space.lathe(&foot, &gallery, 12, steel);
        for n in 0..8 {
            let angle = TAU * n as f32 / 8.;
            let post = [(6., 3.), (6., 15.)]
                .map(|(r, z)| foot.place([r * angle.cos(), r * angle.sin(), top + z]));
            space.line(&post, 0.46, 0.9, Ink::Primary);
        }
        let cap = [(8.6, top + 15.), (5., top + 20.), (0.4, top + 27.)];
        space.lathe(&foot, &cap, 10, steel);
        let at = foot.place([0., 0., self.lantern]);
        // A beam that looks straight at the viewer dazzles.
        let dazzle = self.bearing(0).sin().max(self.bearing(1).sin()).powi(24);
        space.lamp(at, 11. + 15. * dazzle, 0.6, Ink::Muted);
    }

    /// The two beams: long cones out of the lantern, a little weaker at each piece.
    fn beams(&self, space: &mut Space) {
        let from = [self.rock_x(), ROCK, self.lantern];
        for n in 0..2 {
            let bearing = self.bearing(n);
            let (way, side) = (
                [bearing.cos(), bearing.sin(), -0.17],
                [-bearing.sin(), bearing.cos(), 0.],
            );
            let corner = |out: f32, (across, up): (f32, f32)| {
                let wide = 2.6 + 0.15 * out;
                let middle = add(from, scale(way, out));
                let off = add(scale(side, wide * across), [0., 0., 0.7 * wide * up]);
                self.sea.place(add(middle, off))
            };
            let edges = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
            for piece in 0..PIECES {
                let out = |n: usize| CARRIES * (n as f32 / PIECES as f32).powf(1.2);
                let (near, far) = (out(piece), out(piece + 1));
                let left = (1. - piece as f32 / PIECES as f32) * (0.85 + 0.3 * self.load);
                for k in 0..4 {
                    let (a, b) = (edges[k], edges[(k + 1) % 4]);
                    let wall = [
                        corner(near, a),
                        corner(near, b),
                        corner(far, b),
                        corner(far, a),
                    ];
                    space.sheet(&wall, 0.24 * left, Ink::Muted);
                    space.line(&[wall[0], wall[3]], 0.34 * left, 0.9, Ink::Muted);
                }
            }
        }
    }

    /// The tenders, moored in rows from the viewer out: the first the census lists
    /// are the nearest.
    fn tenders(&self, space: &mut Space, lot: &Lot) {
        let n = lot.c.total();
        for (j, &status) in lot.c.slots().iter().enumerate() {
            let (u, v, size) = self.mooring(j, n);
            let lit = self.lit(u, v);
            self.tender(space, (u, v), size, status, lit);
            if status == AgentStatus::Blocked {
                self.flare(space, (u, v), size, j);
            }
        }
    }

    /// Where tender `j` of `n` lies, and how large it is drawn.
    fn mooring(&self, j: usize, n: usize) -> (f32, f32, f32) {
        let deep = self.high / 242.;
        let rows = ((n as f32 * 0.55 * deep * 116. / self.wide).sqrt().ceil() as usize).clamp(1, 6);
        let across = n.div_ceil(rows);
        let (row, column) = (j / across, j % across);
        let here = across.min(n - row * across) as f32;
        let (near, far) = (0.86 * self.high - 8., self.foot + 4.);
        let back = if rows > 1 {
            row as f32 / (rows - 1) as f32
        } else {
            0.4
        };
        let v = self.reach(near + (far - near) * back);
        let wide = 0.84 * self.wide * (EYE - TILT.cos() * v) / EYE;
        let pitch = 2. * wide / here;
        let stagger = if row % 2 == 1 { 0.12 } else { -0.12 };
        let u = (column as f32 + 0.5 + stagger - here / 2.) * pitch;
        let room = 1.68 * self.wide / across as f32;
        (u, v, (0.41 * room).clamp(8.5, 21.))
    }

    /// One tender on the swell: its hull, two sails in its agent's colour, and the
    /// mark on the larger one.
    fn tender(
        &self,
        space: &mut Space,
        (u, v): (f32, f32),
        size: f32,
        status: AgentStatus,
        lit: f32,
    ) {
        // It leans with the water under its bow and its beam.
        let pitch = (self.swell(u + 8., v) - self.swell(u - 8., v)) / 16.;
        let roll = (self.swell(u, v + 8.) - self.swell(u, v - 8.)) / 16.;
        let hull = self
            .sea
            .moved([u, v, self.swell(u, v)])
            .turned([0., 0., 1.], -0.42 + 0.3 * hash(u as i32, 67))
            .turned([0., 1., 0.], -1.4 * pitch)
            .turned([1., 0., 0.], 1.4 * roll);
        let put = |p: V3| hull.place(scale(p, size));
        // A crowded anchorage draws its tenders plainly, so their marks stay clear.
        let near = size > PLAIN;
        let wood = finish(Ink::Primary, 0.24, if near { 0.56 } else { 0. }, 1.1);
        for side in SIDES {
            let (bow, waist, stern) = (
                [1.05, 0., 0.42],
                [0.2, 0.36 * side, 0.34],
                [-0.9, 0.28 * side, 0.36],
            );
            let (stem, bilge, heel) = (
                [0.78, 0., -0.05],
                [0.1, 0.2 * side, -0.05],
                [-0.8, 0.16 * side, -0.05],
            );
            for strake in [[bow, waist, bilge, stem], [waist, stern, heel, bilge]] {
                let out = hull.aim([0.1, 0.98 * side, -0.16]);
                space.plate(&strake.map(put), out, wood);
            }
        }
        let deck = [
            [1.05, 0., 0.42],
            [0.2, 0.36, 0.34],
            [-0.9, 0.28, 0.36],
            [-0.9, -0.28, 0.36],
            [0.2, -0.36, 0.34],
        ];
        space.plate(&deck.map(put), hull.aim([0., 0., 1.]), wood);
        if near {
            let mast = [[0.12, 0., 0.36], [0.12, 0., 2.06]].map(put);
            space.line(&mast, 0.58, 1.3, Ink::Primary);
        }
        let tint = ink(status);
        let main = [[0.06, 0., 2.], [0.06, 0., 0.56], [-0.92, 0.2, 0.6]].map(put);
        let jib = [[0.18, 0., 1.76], [1., 0., 0.5], [0.2, 0.18, 0.56]].map(put);
        for (sail, ruled) in [(main, true), (jib, near)] {
            space.sheet(&sail, 0.75 + 0.5 * lit, tint);
            if ruled {
                let [a, b, c] = sail;
                let edge = if near { 0.5 } else { 0.26 };
                space.line(
                    &[a, b, c, a],
                    edge + 0.1 * lit,
                    1. + 0.5 * lit,
                    Ink::Primary,
                );
            }
        }
        if !near {
            let sheer = [
                [1.05, 0., 0.42],
                [0.2, 0.36, 0.34],
                [-0.9, 0.28, 0.36],
                [-0.8, 0.16, -0.05],
                [0.78, 0., -0.05],
                [1.05, 0., 0.42],
            ];
            space.line(&sheer.map(put), 0.46, 1., Ink::Primary);
        }
        // Far marks are held up to size, so the last row still reads.
        let at = put([-0.24, 0.12, if near { 0.98 } else { 1.2 }]);
        let r = (if near { 0.36 } else { 0.46 } * size).max(4.3 * (EYE - at[2]) / EYE);
        token(space, &Pose::FRONT.moved(at), r, status, 1.);
        if status == AgentStatus::Working {
            self.wake(space, &hull, size);
        }
    }

    /// The wake a working tender throws either side of its stern.
    fn wake(&self, space: &mut Space, hull: &Pose, size: f32) {
        for side in SIDES {
            for n in 0..2 {
                let gone = fract(3. * self.t + 0.5 * n as f32);
                let at = |back: f32| {
                    let out = 0.24 + 0.34 * back;
                    hull.place([-(0.9 + back) * size, side * out * size, 0.])
                };
                let a = 0.5 * (1. - gone) * ramp(0., 0.15, gone);
                space.line(&[at(1.1 * gone), at(1.1 * gone + 0.5)], a, 1.2, Ink::Muted);
            }
        }
    }

    /// The flare a blocked tender sends up: a red light that climbs, hangs and
    /// falls, over and over.
    fn flare(&self, space: &mut Space, (u, v): (f32, f32), size: f32, j: usize) {
        let gone = fract(2. * self.t + 0.37 * j as f32);
        let height = |gone: f32| 2.2 * size + 62. * (1. - (1. - gone).powi(3)) - 16. * gone * gone;
        let from = self.afloat(u, v);
        let at = |gone: f32| add(from, [9. * gone, -height(gone), 0.]);
        let shown = ramp(0., 0.06, gone) * (1. - ramp(0.7, 1., gone));
        space.lamp(at(gone), 8., 0.6 * shown, Ink::Blocked);
        let trail = if size > PLAIN { 3 } else { 1 };
        for n in 0..trail {
            let back = |n: usize| at(clamp(gone - 0.035 * n as f32));
            let a = 0.44 * shown * (1. - n as f32 / 3.);
            space.line(&[back(n), back(n + 1)], a, 1.2, Ink::Muted);
        }
    }

    /// The sea that breaks over the rock once a loop.
    fn spray(&self, space: &mut Space) {
        let gone = (self.t - BREAKS) / HANGS;
        if !(0. ..1.).contains(&gone) {
            return;
        }
        for n in 0..46 {
            let seed = |j: i32| hash(n, j);
            let angle = 0.1 + 2.3 * seed(71);
            let out = 40. + 24. * seed(72) * gone;
            let climb = 110. + 110. * seed(73);
            let at = |gone: f32| {
                let z = climb * gone - 170. * gone * gone;
                let p = [
                    self.rock_x() + out * angle.cos(),
                    ROCK + out * angle.sin(),
                    z.max(0.),
                ];
                self.sea.place(p)
            };
            let a = 1.3 * (1. - gone) * ramp(0., 0.05, gone);
            space.line(&[at(gone), at(gone + 0.05)], a, 1.8, Ink::Muted);
        }
    }
}

#[cfg(test)]
mod tests;
