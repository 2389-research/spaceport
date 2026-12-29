//! Cleavage: a crystal turns on its table while a plane of light reads it from
//! end to end, and settles where the stone will part. A strike runs across the
//! plane, and the crystal opens there on a hinge like a geode: both cut faces
//! come round to the viewer, their growth rings light from the middle out, and
//! the seed the stone grew from rises between them. Then it sinks back, the
//! crystal shuts on it, and the seam heals.
//!
//! The crystal is one convex solid, and the pieces are that solid clipped by the
//! plane, [`Crystal::piece`]. The line of light the plane draws on the surface
//! and the outline of each cut face are the same section, [`Crystal::section`],
//! so the halves cannot fail to fit. The camera, the light and what hides what
//! are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, cross, dot, round, scale, sub, unit},
    stage::{TAU, hash, pulse, ramp},
    strain,
};

/// The crystal's layers from its top to its foot: each one's height on the stage,
/// where up is less, and its reach out from the axis. The reach bends one way
/// only, so the solid has no hollow in it.
const LAYERS: [(f32, f32); 6] = [
    (-104., 0.),
    (-64., 42.),
    (-22., 60.),
    (38., 63.),
    (74., 40.),
    (104., 0.),
];
/// Where the corners stand round each layer, as shares of a turn. They are not
/// even: a grown stone is not.
const CORNERS: [f32; 7] = [0., 0.13, 0.29, 0.41, 0.56, 0.73, 0.86];
/// The way the plane looks: up, and toward the viewer when the crystal is open.
const LOOKS: V3 = [0.26, -0.74, 0.62];
/// How far the review control moves the plane up and down the crystal.
const THROW: f32 = 17.;
/// How far behind the middle of the cut the hinge is, how wide it opens, and how
/// far the lid is lifted clear.
const HINGE: f32 = 64.;
const OPENS: f32 = 1.3;
const LIFT: f32 = 7.;
/// When the plane has read the crystal and settled, when it strikes, and when
/// the crystal is open.
const SETTLES: f32 = 0.31;
const STRIKES: f32 = 0.35;
const OPEN: f32 = 0.5;
/// When it starts to shut, and when it has.
const SHUTS: f32 = 0.7;
const SHUT: f32 = 0.81;
/// The growth rings on a cut face, the chips the strike throws, and the motes.
const RINGS: usize = 6;
const CHIPS: usize = 16;
const MOTES: usize = 32;

pub(super) fn plot(g: &mut G) {
    let crystal = Crystal::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(crystal.covers());
    crystal.table(&mut space);
    crystal.seed(&mut space);
    if crystal.whole() {
        crystal.stone(&mut space, &crystal.foot, faces().collect());
    } else {
        for half in [Half::Lid, Half::Foot] {
            crystal.stone(&mut space, crystal.pose(half), crystal.piece(half));
            crystal.cut_face(&mut space, half);
        }
    }
    crystal.scan(&mut space);
    crystal.strike(&mut space);
    crystal.heal(&mut space);
    crystal.motes(&mut space);
    crystal.strain(&mut space);
    space.draw(g);
}

/// The two pieces the crystal parts into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Half {
    /// The piece the plane looks toward, which swings open.
    Lid,
    Foot,
}

/// The crystal at one instant.
struct Crystal {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The table it turns on, which the foot is fixed to.
    foot: Pose,
    lid: Pose,
    /// The way the plane looks, and the middle of the cut on the crystal's axis.
    normal: V3,
    middle: V3,
    /// How far open it is.
    open: f32,
}

impl Crystal {
    /// `t` of the way through the loop. The review control at `m` sets how high
    /// the crystal is cut.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let since = t - OPEN;
        let settle = if since > 0. {
            0.05 * (-22. * since).exp() * (60. * since).sin()
        } else {
            0.
        };
        let open = (ramp(STRIKES + 0.015, OPEN, t) + settle) * (1. - ramp(SHUTS, SHUT, t));
        // It turns once in the loop, and almost stops while it is open.
        let yaw = q + 0.9 * q.sin() + TAU / 2.;
        let normal = unit(LOOKS);
        let middle = [0., -THROW * m, 0.];
        let jolt = 1.4 * pulse((t - STRIKES - 0.01) / 0.012) * (400. * t).sin()
            + 1.5 * load * (19. * q).sin();
        let foot = Pose::FRONT
            .standing_at([jolt - 8. * open, 2. + 21. * open, -4.])
            .turned([1., 0., 0.], 0.16 + 0.05 * q.cos())
            .turned([0., 1., 0.], yaw);
        let front = in_front(normal);
        let hinge = add(middle, scale(front, -HINGE));
        let lid = foot
            .moved(hinge)
            .turned(cross(front, normal), OPENS * open)
            .moved(sub(scale(normal, LIFT * ramp(0., 0.2, open)), hinge));
        Self {
            t,
            load,
            foot,
            lid,
            normal,
            middle,
            open,
        }
    }

    fn pose(&self, half: Half) -> &Pose {
        match half {
            Half::Lid => &self.lid,
            Half::Foot => &self.foot,
        }
    }

    /// Each half hides what is behind it.
    fn covers(&self) -> Vec<Cover> {
        vec![
            Cover::Ball {
                at: self.lid.place([0., -44., 0.]),
                r: 36.,
            },
            Cover::Ball {
                at: self.foot.place([0., 44., 0.]),
                r: 38.,
            },
        ]
    }

    /// How far `p` is from the cut, on the side the plane looks to.
    fn height(&self, p: V3) -> f32 {
        dot(sub(p, self.middle), self.normal)
    }

    /// The faces of `half`, without the cut itself: the whole crystal's faces,
    /// each clipped by the plane.
    fn piece(&self, half: Half) -> Vec<Vec<V3>> {
        let side = match half {
            Half::Lid => 1.,
            Half::Foot => -1.,
        };
        let keep = |face: Vec<V3>| {
            let mut kept = Vec::with_capacity(face.len() + 1);
            for (n, &from) in face.iter().enumerate() {
                let to = face[(n + 1) % face.len()];
                let (a, b) = (side * self.height(from), side * self.height(to));
                if a >= 0. {
                    kept.push(from);
                }
                if a * b < 0. {
                    kept.push(add(from, scale(sub(to, from), a / (a - b))));
                }
            }
            kept
        };
        faces().map(keep).filter(|face| face.len() > 2).collect()
    }

    /// The outline of the crystal where a plane `off` above the cut crosses it,
    /// in order round it. It is empty where the plane misses.
    fn section(&self, off: f32) -> Vec<V3> {
        let mut points = Vec::new();
        for face in faces() {
            for (n, &from) in face.iter().enumerate() {
                let to = face[(n + 1) % face.len()];
                let (a, b) = (self.height(from) - off, self.height(to) - off);
                // Two faces share each edge, one each way: take it once.
                if a >= 0. && b < 0. {
                    points.push(add(from, scale(sub(to, from), a / (a - b))));
                }
            }
        }
        let core = centre(&points);
        let front = in_front(self.normal);
        let across = cross(front, self.normal);
        let bearing = |p: &V3| {
            let from = sub(*p, core);
            dot(from, across).atan2(dot(from, front))
        };
        points.sort_by(|a, b| bearing(a).total_cmp(&bearing(b)));
        points
    }

    /// Whether the crystal is in one piece, with no seam to show in it.
    fn whole(&self) -> bool {
        !(STRIKES..SHUT).contains(&self.t)
    }

    /// The stone within `faces`: lit faces with a step cut into each, and the edges
    /// behind showing faintly through.
    fn stone(&self, space: &mut Space, pose: &Pose, faces: Vec<Vec<V3>>) {
        for (n, face) in faces.into_iter().enumerate() {
            let middle = centre(&face);
            // The solid stands round its axis, so out is away from that.
            let normal = unit(cross(sub(face[1], face[0]), sub(face[2], face[0])));
            let out = if dot(normal, middle) < 0. {
                scale(normal, -1.)
            } else {
                normal
            };
            let set: Vec<V3> = face.iter().map(|&p| pose.place(p)).collect();
            let looks = pose.aim(out);
            if !space.sees(set[0], looks) {
                space.line(&closed(set), 0.15, 0.8, Ink::Primary);
                continue;
            }
            space.face(&set, looks, 0.44, Ink::Primary);
            // A glint crosses each face at its own moment.
            let glint = pulse((hash(n as i32, 3) - (3. * self.t).fract()) / 0.05);
            if glint > 0.05 {
                space.face(&set, looks, 0.3 * glint, Ink::Muted);
            }
            space.line(&closed(set), 0.52, 1.3, Ink::Primary);
            self.cracks(space, pose, (n, &face));
            for (share, a) in [(0.8, 0.26), (0.56, 0.18)] {
                let step = face
                    .iter()
                    .map(|&p| pose.place(add(middle, scale(sub(p, middle), share))))
                    .collect();
                space.line(&closed(step), a, 0.9, Ink::Primary);
            }
        }
    }

    /// The cut face of one half: a lit flat with the stone's growth rings on it,
    /// which light from the middle out as it opens.
    fn cut_face(&self, space: &mut Space, half: Half) {
        if self.open <= 0.01 {
            return;
        }
        let pose = self.pose(half);
        let way = if half == Half::Lid { -1. } else { 1. };
        let looks = pose.aim(scale(self.normal, way));
        let rim = self.section(0.);
        let core = centre(&rim);
        if !space.sees(pose.place(core), looks) {
            return;
        }
        let show = ramp(0., 0.25, self.open);
        let ring = |share: f32| -> Vec<V3> {
            rim.iter()
                .map(|&p| {
                    // Laid just proud of the flat, so it is drawn over it.
                    let on = add(core, scale(sub(p, core), share));
                    pose.place(add(on, scale(self.normal, 0.5 * way)))
                })
                .collect()
        };
        space.face(&ring(1.), looks, 0.5 * show, Ink::Muted);
        space.line(&closed(ring(1.)), 0.6 * show, 1.8, Ink::Muted);
        for n in 1..RINGS {
            let share = n as f32 / RINGS as f32;
            // Light runs out through the rings again and again while it is open.
            let run = (6. * self.t - share).fract();
            let lit = 0.24 + 0.34 * pulse((run - 0.5) / 0.16);
            let ink = if n % 2 == 0 { Ink::Muted } else { Ink::Primary };
            space.line(&closed(ring(share)), lit * show, 1.2, ink);
        }
        let (inner, outer) = (ring(0.2), ring(1.));
        for (from, to) in inner.into_iter().zip(outer) {
            space.line(&[from, to], 0.22 * show, 0.9, Ink::Muted);
        }
    }

    /// The seed in the heart of the stone. It shows dimly while the crystal is
    /// shut, and rises between the halves when it is open.
    fn seed(&self, space: &mut Space) {
        let q = TAU * self.t;
        let core = centre(&self.section(0.));
        let front = in_front(self.normal);
        let rise = add(
            scale(self.normal, 25. * self.open),
            scale(front, 4. * self.open),
        );
        let pose = self
            .foot
            .moved(add(core, rise))
            .turned([0., 1., 0.], 3. * q)
            .turned([1., 0., 0.], 2. * q);
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.26 + 0.28 * self.open,
            edge: 0.3 + 0.3 * self.open,
            width: 1.2,
        };
        space.inside(|space| {
            space.gem(&pose, 9. + 5. * self.open, finish);
            space.lamp(pose.at, 26., 0.16 + 0.3 * self.open, Ink::Muted);
        });
        // A ring of light stands round it while it is out.
        if self.open > 0.3 {
            let halo = self
                .foot
                .moved(add(core, rise))
                .turned([1., 0., 0.], 1.2)
                .turned([0., 1., 0.], 0.4 * q.sin());
            let a = 0.5 * ramp(0.3, 1., self.open);
            for n in 0..3 {
                let start = TAU * (n as f32 / 3. + 2. * self.t);
                space.arc(&halo, (21., 0.), (start, 1.4), a, 1.4, Ink::Muted);
            }
        }
    }

    /// Where the plane of light is, measured from the cut: down through the whole
    /// crystal, then back up to where it will part.
    fn reading(&self) -> f32 {
        let down = ramp(0.05, 0.19, self.t);
        let back = ramp(0.2, SETTLES, self.t);
        108. - 206. * down + 98. * back
    }

    /// The plane of light, in its frame, and the line it draws on the stone.
    fn scan(&self, space: &mut Space) {
        let live = ramp(0.04, 0.08, self.t) * ramp(STRIKES + 0.05, STRIKES + 0.01, self.t);
        if live <= 0.01 {
            return;
        }
        let off = self.reading();
        let held = ramp(SETTLES - 0.03, SETTLES, self.t);
        let outline: Vec<V3> = self
            .section(off)
            .iter()
            .map(|&p| self.foot.place(p))
            .collect();
        if outline.len() > 2 {
            space.sheet(&outline, 0.3 * live, Ink::Muted);
            let line = closed(outline);
            space.line(&line, 0.14 * live, 6., Ink::Muted);
            space.line(&line, (0.5 + 0.1 * held) * live, 2., Ink::Muted);
        }
        space.part(Part::Hud, |space| {
            // Its four corners draw in as it settles.
            let reach = 74. - 6. * held;
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let corner = [(x, y - 0.3 * y), (x, y), (x - 0.3 * x, y)]
                    .map(|(x, y)| self.on_plane(reach * x, reach * y, off));
                space.line(&corner, 0.5 * live, 1.4, Ink::Muted);
            }
        });
    }

    /// The stage's point on a plane `off` above the cut, `x` across it and `y`
    /// toward its front.
    fn on_plane(&self, x: f32, y: f32, off: f32) -> V3 {
        let front = in_front(self.normal);
        let across = cross(front, self.normal);
        let flat = add(scale(across, x), scale(front, y));
        self.foot
            .place(add(self.middle, add(flat, scale(self.normal, off))))
    }

    /// The strike: a blade of light that crosses the plane, and the chips that
    /// fly from the rim behind it.
    fn strike(&self, space: &mut Space) {
        let across = (self.t - STRIKES + 0.025) / 0.04;
        if (0. ..1.).contains(&across) {
            let x = -92. + 184. * across;
            let a = (6. * across * (1. - across)).min(1.);
            let blade = [self.on_plane(x, -84., 0.), self.on_plane(x, 84., 0.)];
            space.line(&blade, 0.2 * a, 9., Ink::Muted);
            space.line(&blade, 0.6 * a, 2.4, Ink::Muted);
        }
        let gone = (self.t - STRIKES) / 0.16;
        if !(0. ..1.).contains(&gone) {
            return;
        }
        let out = 1. - (1. - gone).powi(2);
        for n in 0..CHIPS {
            let seed = |k: i32| hash(n as i32, 40 + k);
            let p = TAU * (n as f32 + seed(1)) / CHIPS as f32;
            let r = 56. + (20. + 34. * seed(2)) * out;
            let fall = 30. * (seed(3) - 0.5) * out;
            let at = self.on_plane(r * p.cos(), r * p.sin(), fall);
            let chip = Pose::FRONT
                .standing_at(add(at, [0., 22. * gone * gone, 0.]))
                .turned([0.6, 0.8, 0.], TAU * (seed(4) + 1.5 * gone));
            let size = 2.6 + 3.4 * seed(5);
            let flat = [0., 2.3, 4.].map(|p| chip.place(round(size, p, 0.)));
            let ink = if n % 3 == 0 { Ink::Primary } else { Ink::Muted };
            space.sheet(&flat, 0.6 * (1. - gone), ink);
            space.line(&closed(flat.to_vec()), 0.6 * (1. - gone), 1., ink);
        }
    }

    /// The seam as it heals: bright as the halves meet, then a ring goes out
    /// from it and it is gone.
    fn heal(&self, space: &mut Space) {
        let since = self.t - SHUT + 0.012;
        let warm = ramp(0., 0.012, since) * ramp(0.13, 0.03, since);
        if warm <= 0.01 {
            return;
        }
        let rim = self.section(0.);
        let core = centre(&rim);
        let grown = |share: f32| {
            let out = |&p: &V3| {
                let on = add(core, scale(sub(p, core), share));
                self.foot.place(on)
            };
            closed(rim.iter().map(out).collect())
        };
        space.line(&grown(1.), 0.16 * warm, 7., Ink::Muted);
        space.line(&grown(1.), 0.6 * warm, 2.2, Ink::Muted);
        let out = 1. - (1. - (since / 0.13).clamp(0., 1.)).powi(2);
        space.line(&grown(1. + 0.5 * out), 0.5 * warm, 1.6, Ink::Muted);
    }

    /// The table under the crystal: rings that lie flat beneath its foot, with
    /// marks that turn as it does.
    fn table(&self, space: &mut Space) {
        let flat = self
            .foot
            .moved([0., 116., 0.])
            .turned([1., 0., 0.], TAU / 4.);
        space.part(Part::Plate, |space| {
            for (r, a) in [(26., 0.5), (58., 0.4), (66., 0.3)] {
                space.arc(&flat, (r, 0.), (0., TAU), a, 1.2, Ink::Primary);
            }
            for n in 0..36 {
                let p = TAU * n as f32 / 36.;
                let long = n % 6 == 0;
                let from = if long { 48. } else { 53. };
                let ends = [from, 58.].map(|r| flat.place(round(r, p, 0.)));
                let ink = if long { Ink::Muted } else { Ink::Primary };
                space.line(&ends, 0.42, 1.1, ink);
            }
        });
    }

    /// Motes that go round the crystal, and are pushed out as it opens.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..MOTES {
                let seed = |k: i32| hash(n as i32, 60 + k);
                let p = TAU * (seed(1) + self.t);
                let r = 68. + 26. * seed(2) + 8. * self.open;
                let bob = 6. * (TAU * (seed(3) + self.t)).sin();
                let at = [r * p.sin(), 250. * (seed(4) - 0.5) + bob, r * p.cos()];
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(at, 1.1 + 1.1 * seed(5), 0.26 + 0.28 * seed(6), ink);
            }
        });
    }

    /// The cracks of light across face `n` under load: one from its middle out to
    /// each corner, with the light running out along it.
    fn cracks(&self, space: &mut Space, pose: &Pose, (n, face): (usize, &[V3])) {
        if self.load <= 0. {
            return;
        }
        const KINKS: usize = 4;
        let middle = centre(face);
        for (c, &corner) in face.iter().enumerate() {
            let seed = |k: i32| hash((n * 8 + c) as i32, k + 370);
            let next = face[(c + 1) % face.len()];
            let at = |k: usize| {
                let f = k as f32 / KINKS as f32;
                // It wanders toward the next corner and back, so it stays on the face.
                let off = 0.36 * (4. * f * (1. - f)) * seed(1 + k as i32);
                let on = add(
                    scale(sub(corner, middle), f),
                    scale(sub(next, middle), off * f),
                );
                pose.place(add(middle, scale(on, 0.92)))
            };
            for k in 0..KINKS {
                let run = strain::beats(0.2 * k as f32 - 4. * self.t + seed(0), 2);
                let a = self.load * (0.2 + 0.4 * run);
                space.line(&[at(k), at(k + 1)], a, 1.2 + run, Ink::Muted);
            }
        }
    }

    /// Driven hard, the stone is breaking up: splinters fly off it, and light
    /// strikes up at it from the table.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 40, |chip, gone| {
            let p = TAU * chip.seed(1);
            let y = 170. * (chip.seed(2) - 0.5);
            let r = 62. * (1. - (y / 104.).powi(2)).sqrt() + (16. + 30. * chip.seed(3)) * gone;
            let fall = 40. * gone * gone - 14. * gone;
            self.foot.place([r * p.cos(), y + fall, r * p.sin()])
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let p = TAU * strike.seed(1);
            let q = p + 0.8 * (strike.seed(2) - 0.5);
            let y = 60. - 50. * strike.seed(3);
            (
                self.foot.place([58. * p.cos(), 116., 58. * p.sin()]),
                self.foot.place([60. * q.cos(), y, 60. * q.sin()]),
            )
        });
    }
}

/// The whole crystal's faces, each a flat ring of corners.
fn faces() -> impl Iterator<Item = Vec<V3>> {
    let at = |(y, r): (f32, f32), n: usize| {
        let p = TAU * CORNERS[n % CORNERS.len()];
        [r * p.cos(), y, r * p.sin()]
    };
    LAYERS.windows(2).flat_map(move |pair| {
        let (over, under) = (pair[0], pair[1]);
        (0..CORNERS.len()).map(move |n| {
            let mut face = vec![at(over, n), at(over, n + 1), at(under, n + 1), at(under, n)];
            // The top and the foot are points, so the faces there have three.
            if over.1 == 0. {
                face.remove(0);
            } else if under.1 == 0. {
                face.pop();
            }
            face
        })
    })
}

/// The way down the plane that looks along `normal`, toward the viewer.
fn in_front(normal: V3) -> V3 {
    unit(sub([0., 0., 1.], scale(normal, normal[2])))
}

/// The middle of `points`, or the origin where there are none.
fn centre(points: &[V3]) -> V3 {
    let sum = points.iter().fold([0.; 3], |sum, &p| add(sum, p));
    scale(sum, 1. / points.len().max(1) as f32)
}

/// `points` with the first one again at the end.
fn closed(mut points: Vec<V3>) -> Vec<V3> {
    points.extend(points.first().copied());
    points
}

#[cfg(test)]
mod tests;
