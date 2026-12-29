//! Regatta: a fleet racing upwind over a broken sea toward a rising star, seen
//! from high astern, with one great foiling yacht leading it round the mark.
//!
//! The course runs away from the viewer, so the sea, the marks laid on it and
//! every wake stream down the gap toward them. The yacht rises onto its foils,
//! closes with the buoy, throws its sails across and heels the other way out of
//! the turn. Every counted agent sails a boat of its own with its mark on the
//! mainsail. A working one races and tacks as the shift reaches it, an idle one
//! lies to with its sails loose, a finished one has dropped them and
//! dressed itself in flags, and a blocked one has capsized.

mod yacht;

use super::depth::{badge, glow, mix};
use crate::ambient::{
    bench::{Bench, show, status_ink},
    draw::{G, Ink, Part},
    space::{Cover, EYE, Finish, Pose, Space, V3},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;
use yacht::Yacht;

/// How far the fleet sails in one loop, and the rows of swell it crosses.
const RUN: f32 = 960.;
const SWELLS: f32 = 16.;
/// How far off the wind a boat points.
const POINT: f32 = 1.16;
/// How far outside the yacht's turn the mark is laid, for a yacht of size 1.
const BERTH: f32 = 54.;
/// The share of the fleet's rows that sail ahead of the yacht, not astern of it.
const AHEAD: f32 = 0.74;
/// When the yacht rounds the mark.
const ROUND: f32 = 0.5;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let marks = bench.marks();
    let n = marks.len();
    let half = (bench.across() as f32, bench.down() as f32);
    let race = Race::at(g.t, half, n);
    let yacht = race.yacht();
    let mut space = Space::behind(yacht.covers());
    race.sky(&mut space);
    space.inside(|space| race.sea(space));
    race.buoy(&mut space);
    race.wake(&mut space);
    yacht.draw(&mut space);
    let beat = 0.5 + 0.5 * (4. * TAU * race.t).sin();
    let r = if n > 24 { 3.4 } else { 4.4 };
    let crews: Vec<(V3, AgentStatus)> = (0..n)
        .map(|j| (race.boat(&mut space, j, marks.get(j)), marks.get(j)))
        .collect();
    for &(at, status) in &crews {
        glow(&mut space, at, r, status, beat);
    }
    show(g, bench, space);
    for (at, status) in crews {
        badge(g, bench, at, r, status);
    }
}

/// Which side the wind is on at `t`, 1 to -1: a boat crosses it at the mark, and
/// once more where the loop closes.
fn tack(t: f32) -> f32 {
    let t = fract(t + 0.25);
    2. * (ramp(0.21, 0.3, t) - ramp(0.71, 0.8, t)) - 1.
}

/// How hard a boat is thrown over just after it has crossed the wind.
fn thrown(t: f32) -> f32 {
    let since = fract(2. * t) / 2.;
    ramp(0.02, 0.07, since) * (1. - ramp(0.08, 0.2, since))
}

/// The race at one instant.
struct Race {
    t: f32,
    half: (f32, f32),
    n: usize,
    /// The view down onto the sea from high astern.
    view: Pose,
    /// How far down the camera looks, and how high over the sea it flies.
    pitch: f32,
    height: f32,
    /// How far ahead of the camera the yacht sails, and its size.
    lead: f32,
    k: f32,
}

impl Race {
    fn at(t: f32, half: (f32, f32), n: usize) -> Self {
        let pitch = (0.5 * half.1 / EYE).atan();
        let (sin, cos) = pitch.sin_cos();
        // The yacht's waterline, on the plane through the middle of the stage.
        let low = 0.4 * half.1;
        Self {
            t,
            half,
            n,
            view: Pose::FRONT
                .standing_at([0., 0., EYE])
                .turned([0., 0., 1.], 0.025 * tack(t))
                .turned([1., 0., 0.], -pitch),
            pitch,
            height: low * cos + EYE * sin,
            lead: EYE * cos - low * sin,
            k: (half.1 / 215.).clamp(0.55, 1.4),
        }
    }

    /// The swell `ahead` of the camera, in a sea that closes over the loop.
    fn swell(&self, x: f32, ahead: f32) -> f32 {
        let way = TAU * (ahead / RUN + self.t);
        3.4 * (SWELLS / 2. * way + 0.011 * x).sin()
            + 2.2 * (SWELLS * way - 0.023 * x + TAU * self.t).sin()
            + 1.4 * (5. * way + 0.05 * x).sin()
    }

    /// The point `up` over still water, `x` across and `ahead` of the camera.
    fn place(&self, x: f32, up: f32, ahead: f32) -> V3 {
        self.view.place([x, self.height - up, -ahead])
    }

    /// A point on the sea's surface.
    fn afloat(&self, x: f32, ahead: f32) -> V3 {
        self.place(x, self.swell(x, ahead), ahead)
    }

    /// How far ahead the water is that shows `y` below the middle of the gap,
    /// and how much nearer than life it is drawn.
    fn ahead(&self, y: f32) -> (f32, f32) {
        let (sin, cos) = self.pitch.sin_cos();
        let slope = (y / EYE).max(-0.96 * self.pitch.tan());
        let ahead = self.height * (cos - slope * sin) / (slope * cos + sin).max(0.01);
        (ahead, EYE / (ahead * cos + self.height * sin))
    }

    /// How far a boat has wandered across its course at `t`.
    fn course(t: f32) -> f32 {
        -(TAU * t).cos()
    }

    /// Where the yacht was at `t`, across the gap.
    fn across(&self, t: f32) -> f32 {
        (0.3 * self.half.0).min(64.) * Self::course(t)
    }

    fn yacht(&self) -> Yacht {
        let (x, side) = (self.across(self.t), tack(self.t));
        let thrown = thrown(self.t);
        let pace = clamp(side.abs() - 0.9 * thrown);
        let bob = 0.4 * self.swell(x, self.lead);
        let up = bob + self.k * (3. + 11. * pace);
        let stand = self.view.standing_at(self.place(x, up, self.lead));
        let q = TAU * self.t;
        Yacht {
            stand: stand
                .turned([0., 1., 0.], -POINT * side)
                .turned(
                    [0., 0., 1.],
                    side * (0.2 + 0.16 * thrown + 0.02 * (6. * q).sin()),
                )
                .turned([1., 0., 0.], 0.05 * thrown + 0.02 * (8. * q).sin()),
            k: self.k,
            side,
            up,
            q,
        }
    }

    /// The star the course is laid on, the light it throws down the water and
    /// the wind that blows from it.
    fn sky(&self, space: &mut Space) {
        const DEEP: f32 = 2_600.;
        let q = TAU * self.t;
        let r = 0.42 * self.half.0.min(150.).min(0.75 * self.half.1) * DEEP / EYE;
        let rise = 0.62 * r;
        let disc = |out: f32, f: f32| {
            let (sin, cos) = (TAU * f).sin_cos();
            self.place(out * cos, (rise + out * sin).max(0.), DEEP)
        };
        for (out, a) in [(1., 0.34), (0.8, 0.3)] {
            let rim: Vec<V3> = (0..36).map(|n| disc(out * r, n as f32 / 36.)).collect();
            space.sheet(&rim, a, Ink::Primary);
        }
        space.curve((40, 10), |f| disc(r, f), 1.4, 1.4, Ink::Primary);
        let far = 3.2 * self.half.0 * DEEP / EYE;
        space.line(
            &[self.place(-far, 0., DEEP), self.place(far, 0., DEEP)],
            1.2,
            1.1,
            Ink::Primary,
        );
        space.part(Part::Atmosphere, |space| {
            space.lamp(
                self.place(0., rise, DEEP),
                0.62 * self.half.0,
                0.2,
                Ink::Primary,
            );
            for n in 0..15 {
                let own = |salt| hash(n, salt);
                let out = PI * (0.06 + 0.88 * (n as f32 + own(3)) / 15.);
                let since = fract(self.t * (1. + (n % 2) as f32) + own(5));
                // Each streak starts at the star and passes over the camera.
                let at = |f: f32| {
                    let ahead = 1_500. * (1. - f).powi(2) + 90.;
                    let wide = mix(130., 280., own(7));
                    self.place(
                        wide * out.cos(),
                        self.height + wide * out.sin() * 0.8,
                        ahead,
                    )
                };
                let a = 0.75 * (PI * since).sin();
                let (from, to) = (since, (since + 0.09).min(1.));
                space.line(
                    &[at(from), at(mix(from, to, 0.5)), at(to)],
                    a,
                    1.1,
                    Ink::Muted,
                );
            }
            for n in 0..14 {
                let (ahead, near) = self.ahead(-0.5 * self.half.1 + 7. * n as f32 + 5.);
                let shimmer = (3. * q + 2.4 * n as f32).sin();
                let wide = (0.17 + 0.05 * shimmer) * self.half.0.min(160.) / near;
                let drift = 0.05 * self.half.0.min(160.) * (2. * q + 1.9 * n as f32).sin() / near;
                space.line(
                    &[
                        self.afloat(drift - wide, ahead),
                        self.afloat(drift + wide, ahead),
                    ],
                    1.1 - 0.05 * n as f32,
                    1.5,
                    Ink::Primary,
                );
            }
        });
    }

    /// The sea: a sheet of lit facets fixed to the water, so it slides under the
    /// fleet, with a crest along every row.
    fn sea(&self, space: &mut Space) {
        const STEP: f32 = 60.;
        const ROWS: usize = 19;
        let slid = STEP * fract(self.t * RUN / STEP);
        // The nearest row lies below the gap's lower edge, however steep the view.
        let edge = (self.ahead(1.1 * self.half.1).0 - STEP).min(40.);
        let wide = self.half.0.max(120.);
        let cols = ((wide / 13.) as usize).clamp(9, 22);
        let at = |i: usize, row: usize| {
            let ahead = STEP * (row as f32 + 1.) - slid + edge;
            let near = EYE / (ahead * self.pitch.cos() + self.height * self.pitch.sin());

            let u = i as f32 / cols as f32 * 2. - 1.;
            self.afloat(1.12 * wide * u / near, ahead)
        };
        for row in 0..ROWS {
            // The farthest rows come out of the haze under the star.
            let far = (row as f32 + 1. - slid / STEP) / ROWS as f32;
            let a = 0.4 * (1. - far).powf(0.6);
            for i in 0..cols {
                let cell = [
                    at(i, row),
                    at(i + 1, row),
                    at(i + 1, row + 1),
                    at(i, row + 1),
                ];
                space.sheet(&cell, a, Ink::Primary);
            }
            let crest: Vec<V3> = (0..=cols).map(|i| at(i, row)).collect();
            for run in crest.windows(4).step_by(3) {
                space.line(run, 0.9 * a, 1., Ink::Primary);
            }
        }
    }

    /// How far ahead the mark is at `t`: it drops back past the yacht as the
    /// yacht rounds it.
    fn laid(&self) -> f32 {
        self.lead + RUN * (fract(ROUND - self.t + 0.3) - 0.3)
    }

    /// The mark: a tall inflated cone on a float, ringed by its own ripples.
    fn buoy(&self, space: &mut Space) {
        let ahead = self.laid();
        let shown = 1. - ramp(0.6 * RUN, 0.69 * RUN, ahead - self.lead);
        if ahead < 40. || shown <= 0. {
            return;
        }
        let q = TAU * self.t;
        let x = self.across(ROUND) + BERTH * self.k;
        let pose = self
            .view
            .standing_at(self.afloat(x, ahead))
            .turned([1., 0., 0.], PI / 2. + 0.09 * (5. * q).sin())
            .turned([0., 1., 0.], 0.09 * (4. * q).cos());
        let k = self.k;
        let skin = Finish {
            ink: Ink::Primary,
            face: 0.6 * shown,
            edge: 0.75 * shown,
            width: 1.2,
        };
        let cone = [
            (15., -2.),
            (15., 7.),
            (10., 9.),
            (7.5, 26.),
            (4., 42.),
            (0.5, 46.),
        ];
        space.lathe(&pose, &cone.map(|(r, z)| (k * r, k * z)), 9, skin);
        space.lamp(
            pose.place([0., 0., 52. * k]),
            9. * k,
            0.8 * shown,
            Ink::Primary,
        );
        for n in 0..3 {
            let f = fract(3. * self.t + n as f32 / 3.);
            let r = k * (17. + 30. * f);
            let ring = |f: f32| {
                let (sin, cos) = (TAU * f).sin_cos();
                self.afloat(x + r * cos, ahead + r * sin)
            };
            space.curve(
                (24, 6),
                ring,
                0.8 * shown * (PI * f).sin(),
                1.1,
                Ink::Primary,
            );
        }
    }

    /// The water the yacht has cut: two lines of foam that keep to the track it
    /// sailed, so the turn it made is still written on the sea.
    fn wake(&self, space: &mut Space) {
        const CUTS: usize = 14;
        let at = |n: usize, side: f32| {
            let ago = 0.27 * n as f32 / CUTS as f32;
            let ahead = self.lead - 14. * self.k - RUN * ago;
            let spread = self.k * (2. + 34. * (ago / 0.27).powf(0.7));
            self.afloat(self.across(self.t - ago) + side * spread, ahead)
        };
        for n in 0..CUTS {
            let a = 1. - n as f32 / CUTS as f32;
            let foam = [at(n, -1.), at(n, 1.), at(n + 1, 1.), at(n + 1, -1.)];
            space.sheet(&foam, 0.34 * a, Ink::Primary);
            for side in [-1., 1.] {
                space.line(&[at(n, side), at(n + 1, side)], 0.66 * a, 1.5, Ink::Primary);
            }
        }
        for n in 0..26 {
            let f = fract(3. * self.t + hash(n, 11));
            let ago = 0.05 * f;
            let out = self.k * (28. * f + 4.) * (2. * hash(n, 12) - 1.);
            let up = self.k * 60. * f * (1. - f) * hash(n, 13) * (0.5 + thrown(self.t));
            let ahead = self.lead - 10. * self.k - RUN * ago;
            let at = self.place(self.across(self.t - ago) + out, up, ahead);
            space.dot(at, 2.2 * (1. - 0.5 * f), 0.8 * (1. - f), Ink::Primary);
        }
    }

    /// The water agent `j`'s boat keeps, as the gap shows it: rows from the star
    /// down to the near edge, in the fleet's own order.
    fn berth(&self, j: usize) -> (f32, f32, f32) {
        let (wide, high) = self.half;
        let share = (self.n as f32 * wide / high * 0.8).sqrt().ceil();
        let columns = (share as usize).clamp(1, self.n.max(1));
        let rows = self.n.div_ceil(columns).max(1);
        let (row, column) = (j / columns, j % columns);
        let filled = columns.min(self.n - row * columns) as f32;
        let step = 2. * (0.92 * wide - 20.) / filled.max(2.);
        let stagger = if row.is_multiple_of(2) { -0.2 } else { 0.2 };
        let x = (column as f32 - (filled - 1.) / 2. + stagger) * step;
        let down =
            (row as f32 + 0.6) / rows as f32 + 0.16 * (hash(j as i32, 17) - 0.5) / rows as f32;
        // The water about the yacht's hull is left clear.
        let y = high
            * if down < AHEAD {
                mix(-0.42, 0.16, down / AHEAD)
            } else {
                mix(0.66, 0.95, (down - AHEAD) / (1. - AHEAD))
            };
        (x, y, step.min(1.35 * high / rows as f32))
    }

    /// Draws agent `j`'s boat and answers where its mark is carried.
    fn boat(&self, space: &mut Space, j: usize, status: AgentStatus) -> V3 {
        let (x, y, room) = self.berth(j);
        let (ahead, near) = self.ahead(y);
        // The shift comes down the course, so the far boats answer it first.
        let late = 0.07 * (0.5 + 0.5 * y / self.half.1) + 0.03 * hash(j as i32, 19);
        let t = self.t - late;
        // A far boat is drawn larger than life, or its mark would hide it.
        let k = (room * 0.95).clamp(24., 62.) * mix(0.8, 1.15, clamp(0.5 + 0.5 * y / self.half.1))
            / near;
        let own = TAU * hash(j as i32, 23);
        let q = TAU * self.t;
        let racing = status == AgentStatus::Working;
        let wander = if racing {
            0.1 * room * Self::course(t)
        } else {
            0.
        };
        let side = if racing { tack(t) } else { 0. };
        let x = (x + wander) / near;
        let stand = self.view.standing_at(self.afloat(x, ahead));
        let boat = Boat {
            k,
            side,
            q: q + own,
            ink: status_ink(status),
        };
        match status {
            AgentStatus::Blocked => boat.capsized(space, stand),
            AgentStatus::Working => {
                self.track(space, (x, ahead), k, near);
                boat.racing(space, stand, thrown(t))
            }
            AgentStatus::Done => boat.dressed(space, stand),
            _ => boat.luffing(space, stand),
        }
    }

    /// The short wake a racing boat leaves.
    fn track(&self, space: &mut Space, (x, ahead): (f32, f32), k: f32, near: f32) {
        let at = |f: f32, side: f32| {
            self.afloat(x + side * k * (0.06 + 0.3 * f), ahead - (0.2 + 0.9 * f) * k)
        };
        let a = 0.6 / near.clamp(0.5, 1.);
        for side in [-1., 1.] {
            space.line(
                &[at(0., side), at(0.5, side), at(1., side)],
                a,
                1.,
                Ink::Primary,
            );
        }
    }
}

/// One of the fleet's boats, `k` tall from its waterline to its masthead.
struct Boat {
    k: f32,
    side: f32,
    q: f32,
    ink: Ink,
}

impl Boat {
    /// The point `fore` of the mast, `side` of the keel and `up` from the
    /// waterline, as shares of the mast.
    fn at(&self, pose: &Pose, fore: f32, side: f32, up: f32) -> V3 {
        pose.place([self.k * side, -self.k * up, -self.k * fore])
    }

    fn hull(&self, space: &mut Space, pose: &Pose) {
        let at = |fore, side, up| self.at(pose, fore, side, up);
        let (bow, stern) = (at(0.5, 0., 0.15), at(-0.4, 0., 0.02));
        for side in [-1., 1.] {
            let (waist, quarter) = (at(0.02, 0.13 * side, 0.12), at(-0.4, 0.1 * side, 0.12));
            space.sheet(
                &[bow, waist, quarter, stern, at(0.05, 0., -0.03)],
                0.5,
                Ink::Primary,
            );
            space.line(&[bow, waist, quarter], 0.8, 1.1, Ink::Primary);
        }
    }

    /// The mainsail and the jib, swung `swing` off the keel and `full` of wind.
    fn sails(&self, space: &mut Space, pose: &Pose, swing: f32, full: f32) -> V3 {
        let (sin, cos) = swing.sin_cos();
        let main = |out: f32, up: f32| {
            let belly = full * 0.09 * (PI * out).sin() * (1. - 0.4 * up);
            let long = 0.44 * out * (1. - up).powf(0.75);
            self.at(
                pose,
                -long * cos - belly * sin,
                long * sin + belly * cos,
                0.2 + 0.8 * up,
            )
        };
        let leech = |n: usize| main(1., n as f32 / 4.);
        let foot = [main(0., 0.), main(0.5, 0.), main(1., 0.)];
        let outline: Vec<V3> = foot.into_iter().chain((1..=4).map(leech)).collect();
        space.sheet(&outline, 0.62, Ink::Primary);
        space.line(
            &[&outline[..], &foot[..1]].concat(),
            0.95,
            1.2,
            Ink::Primary,
        );
        space.line(
            &[main(0., 0.55), main(0.5, 0.52), main(1., 0.5)],
            0.5,
            1.,
            Ink::Primary,
        );
        let jib = [
            self.at(pose, 0.48, 0., 0.17),
            self.at(pose, 0.05, 0.12 * full + 0.3 * sin, 0.2),
            self.at(pose, 0.03, 0., 0.84),
        ];
        space.sheet(&jib, 0.45, Ink::Muted);
        space.line(&[jib[0], jib[1], jib[2], jib[0]], 0.75, 1., Ink::Muted);
        main(0.42, 0.3)
    }

    fn racing(&self, space: &mut Space, stand: Pose, thrown: f32) -> V3 {
        let pose = stand
            .turned([0., 1., 0.], -POINT * self.side)
            .turned([0., 0., 1.], self.side * (0.26 + 0.2 * thrown));
        self.hull(space, &pose);
        self.sails(space, &pose, 0.4 * self.side, self.side)
    }

    /// Lying to: the boat sits still and its sails shake.
    fn luffing(&self, space: &mut Space, stand: Pose) -> V3 {
        let pose = stand
            .turned([0., 1., 0.], 0.95 + 0.12 * self.q.sin())
            .turned([0., 0., 1.], 0.06 * (2. * self.q).sin());
        self.hull(space, &pose);
        self.sails(
            space,
            &pose,
            0.16 * (3. * self.q).sin(),
            0.5 * (6. * self.q).sin(),
        )
    }

    /// Finished: sails down, and a line of flags from bow to stern.
    fn dressed(&self, space: &mut Space, stand: Pose) -> V3 {
        let pose = stand
            .turned([0., 1., 0.], -1.1 + 0.1 * self.q.sin())
            .turned([0., 0., 1.], 0.05 * (2. * self.q).sin());
        self.hull(space, &pose);
        let at = |fore, up| self.at(&pose, fore, 0., up);
        space.line(&[at(0., 0.1), at(0., 0.9)], 0.9, 1.4, Ink::Primary);
        for (end, from) in [(0.5, 0.15), (-0.4, 0.12)] {
            space.line(&[at(end, from), at(0., 0.9)], 0.6, 1., Ink::Muted);
            for n in 0..4 {
                let f = (n as f32 + 0.5) / 4.;
                let (fore, up) = (mix(end, 0., f), mix(from, 0.9, f));
                let flap = 0.03 * (4. * self.q + n as f32).sin();
                let flag = [
                    at(fore, up),
                    at(fore * 0.86, up + 0.1 * (0.9 - from)),
                    self.at(&pose, fore * 0.93, flap, up - 0.12),
                ];
                space.sheet(&flag, 0.7, Ink::Primary);
            }
        }
        at(0., 0.5)
    }

    /// Capsized: the mast lies along the water. The boat lifts it twice a loop
    /// and is laid flat again.
    fn capsized(&self, space: &mut Space, stand: Pose) -> V3 {
        let heave = 0.5 - 0.5 * (2. * self.q).cos();
        let pose = stand
            .turned([0., 1., 0.], -0.35)
            .turned([0., 0., 1.], 1.5 - 0.5 * heave.powi(3));
        self.hull(space, &pose);
        self.sails(space, &pose, 0.1, 0.3);
        // The daggerboard stands out of the upturned hull with the mark on it.
        let at = |fore, up| self.at(&pose, fore, 0., up);
        space.sheet(
            &[
                at(0.1, 0.),
                at(-0.08, 0.),
                at(-0.06, -0.34),
                at(0.06, -0.34),
            ],
            0.7,
            Ink::Primary,
        );
        for n in 0..2 {
            let f = fract(self.q / TAU * 3. + 0.5 * n as f32);
            let r = self.k * (0.4 + 0.5 * f);
            let ring = |f: f32| {
                let (sin, cos) = (TAU * f).sin_cos();
                stand.place([r * cos, 0., r * sin])
            };
            space.curve((20, 10), ring, 0.55 * (PI * f).sin(), 1.1, self.ink);
        }
        let up = self.at(&pose, 0., 0., 0.05);
        [up[0], up[1] - 0.16 * self.k, up[2]]
    }
}

#[cfg(test)]
mod tests;
