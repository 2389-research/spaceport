//! The fleet weather's figure: a tilted country with the fleet's weather over
//! it, seen from the air.
//!
//! Every counted agent is one weather system standing on its slot of the
//! lattice. A working agent is a cyclone with its foot on the ground. A blocked
//! one is a thunderhead that strikes the ground under it. An idle one is a fair
//! cloud adrift, a done one a small sun gone down to the grass, and one whose
//! state the daemon has not named a bank of fog. Each is drawn in its state's
//! own ink, which distance never dims. The system of an agent that has just changed
//! state rings.
//!
//! The country answers the fleet too: a storm presses a hollow into the ground
//! and a cyclone draws it up, so the relief is the count read as pressure. The
//! ground, the wind over it and the rain are in the study's own inks, and only
//! they pass behind anything. The machines' load is the wind: more streams of it, and
//! leaves on them. It brings no lightning, since a bolt means a blocked agent.

use super::{COLUMNS, Node, ORDER, RIPPLE_FLARE, RIPPLE_REACH, ROWS, Ripple, SPIN};
use crate::ambient::{
    census::Unit,
    draw::{G, Ink, Part},
    fleet::Mood,
    herald,
    space::{Finish, Pose, Space, V3, add, near, project, round, scale, sub},
    stage::{Stage, TAU, fract, hash, ramp},
    strain,
};
use spaceport_client::protocol::AgentStatus;

/// The cells the ground is drawn in, across and away.
const CELLS: (usize, usize) = (14, 13);
/// The heights the ground's isobars are drawn at, from the lowest hollow up, and
/// the step between them.
const LOWEST: f32 = -26.;
const STEP: f32 = 4.6;
const LEVELS: usize = 14;
/// How deep the block of ground is cut.
const DEEP: f32 = 24.;
/// The streams of wind over the country.
const STREAMS: usize = 22;
/// The streams, and the leaves, that the machines' load adds to them.
const GALE: usize = 20;
const LEAVES: usize = 44;
/// How far in from the ground's edge the outermost system stands.
const VERGE: f32 = 28.;

/// One agent's weather, where it stands.
struct System {
    status: AgentStatus,
    /// The share of the ambient ceiling it rests at.
    light: f32,
    /// Its foot on the level ground: across, and toward the viewer.
    at: (f32, f32),
    /// How much larger than life it is drawn.
    size: f32,
    /// Its own share of the loop.
    spin: f32,
}

/// The country at one instant.
pub(super) struct Weather {
    /// The ground's own frame: X across, Y down through it, Z to the viewer.
    pose: Pose,
    /// Half the ground's width and half its depth.
    half: (f32, f32),
    /// What the agents and the machines have been doing.
    mood: Mood,
    systems: Vec<System>,
    t: f32,
}

impl Weather {
    /// The fleet's `nodes`, each with the lattice cell it holds, over a country
    /// that fills a gap reaching `across` and `down` from its middle.
    pub(super) fn at(
        t: f32,
        (across, down): (f32, f32),
        nodes: &[(usize, Node)],
        mood: Mood,
    ) -> Self {
        // A tall gap is looked into from higher up, so the country fills it.
        let tall = ramp(60., 190., down);
        let lean = 0.5 + 0.27 * tall;
        let half = (0.86 * across, 84. + 78. * tall);
        let pose = Pose::FRONT
            .moved([0., 2. + 20. * tall, -34. * tall])
            .turned([1., 0., 0.], -lean)
            .turned([0., 1., 0.], 0.06 * (TAU * t).sin());
        // A crowded sky holds smaller weather than an open one.
        let crowd = nodes.len() as f32 / (COLUMNS * ROWS) as f32;
        let size = (1. + 0.65 * tall) * (1.15 - 0.42 * crowd);
        let systems = nodes
            .iter()
            .map(|&(cell, node)| {
                let (column, row) = (cell % COLUMNS, cell / COLUMNS);
                let share = |n: usize, of: usize| (n as f32 + 0.5) / of as f32 * 2. - 1.;
                let z = (0.7 + 0.18 * tall) * share(row, ROWS) * half.1;
                // Even across what the viewer sees, so a near row keeps clear of
                // the gap's edge and a far one still fills it.
                let nearer = near(pose.place([0., 0., z])[2]).max(1.);
                System {
                    status: node.status,
                    light: node.light,
                    at: (share(column, COLUMNS) * (across - VERGE) / nearer, z),
                    size: size / nearer.sqrt(),
                    spin: hash(cell as i32, SPIN),
                }
            })
            .collect();
        Self {
            pose,
            half,
            mood,
            systems,
            t,
        }
    }

    /// Where the `n`th system stands on the ground.
    #[cfg(test)]
    pub(super) fn stands(&self, n: usize) -> (f32, f32) {
        self.systems[n].at
    }

    /// How high the ground stands over a place on it, negative in a hollow.
    pub(super) fn relief(&self, (x, z): (f32, f32)) -> f32 {
        let q = TAU * self.t;
        let swell = 6. * (0.036 * x + 0.024 * z + q).sin()
            + 5. * (0.041 * z - 0.031 * x - q).cos()
            // High ground stands along the far side.
            + 13. * ramp(0.1, -1., z / self.half.1) * (0.5 + 0.5 * (0.07 * x + 1.).sin());
        let swell = swell * (1. + 0.5 * self.mood.load);
        self.systems.iter().fold(swell, |height, system| {
            let (dx, dz) = (x - system.at.0, z - system.at.1);
            let near = (-(dx * dx + dz * dz) / 520.).exp();
            let press = match system.status {
                AgentStatus::Blocked => -17.,
                AgentStatus::Working => 8.,
                _ => 2.,
            };
            height + press * near
        })
    }

    /// The stage's point `up` over the ground at a place on it.
    fn over(&self, at: (f32, f32), up: f32) -> V3 {
        self.pose.place([at.0, -self.relief(at) - up, at.1])
    }

    /// Flares the systems the press at `place` — a point in the panel's own
    /// pixels — is near, by `left`, the share of the ripple still to show: each
    /// node's light is lifted by [`RIPPLE_FLARE`] at the press itself and eases
    /// to none by [`RIPPLE_REACH`] away from it, capped at the ceiling every
    /// other light already sits under. A node stands where the frame draws it:
    /// its ground point under the relief, projected to the panel as the draw
    /// projects it, so a press on the body of a tall cloud or cyclone flares at
    /// partial strength.
    fn flare(&mut self, place: (f32, f32), left: f32, stage: Stage, unit: Unit) {
        let flares: Vec<f32> = self
            .systems
            .iter()
            .map(|system| {
                let (x, y) = project(self.over(system.at, 0.));
                let panel = (
                    stage.x + stage.scale_x * unit.x(x),
                    stage.y + stage.scale_y * unit.y(y),
                );
                let away = ((panel.0 - place.0).powi(2) + (panel.1 - place.1).powi(2)).sqrt();
                ripple_gain(away, left)
            })
            .collect();
        for (system, flare) in self.systems.iter_mut().zip(flares) {
            system.light = (system.light + flare).min(1.);
        }
    }

    /// The solids of this instant.
    pub(super) fn space(&self) -> Space {
        let mut space = Space::behind(Vec::new());
        self.ground(&mut space);
        space.part(Part::Atmosphere, |space| {
            self.wind(space);
            self.leaves(space);
        });
        for system in &self.systems {
            match system.status {
                AgentStatus::Working => self.cyclone(&mut space, system),
                AgentStatus::Blocked => self.storm(&mut space, system),
                AgentStatus::Idle => self.fair(&mut space, system),
                AgentStatus::Done => self.sundown(&mut space, system),
                AgentStatus::Unknown => self.fog(&mut space, system),
            }
        }
        self.news(&mut space);
        space
    }

    /// The block of country: its relief, drawn with its isobars, and the cut side
    /// the viewer sees.
    fn ground(&self, space: &mut Space) {
        let place = |u: f32, v: f32| ((2. * u - 1.) * self.half.0, (2. * v - 1.) * self.half.1);
        space.drape(
            CELLS,
            |u, v| self.over(place(u, v), 0.),
            Finish {
                ink: Ink::Primary,
                face: 0.2,
                edge: 0.,
                width: 0.,
            },
        );
        self.isobars(space, place);
        let base = |at: (f32, f32)| self.pose.place([at.0, DEEP, at.1]);
        for n in 0..CELLS.0 {
            let (a, b) = (
                place(n as f32 / CELLS.0 as f32, 1.),
                place((n + 1) as f32 / CELLS.0 as f32, 1.),
            );
            let wall = [self.over(a, 0.), self.over(b, 0.), base(b), base(a)];
            space.sheet(&wall, 0.2, Ink::Muted);
            space.line(&wall[..2], 0.5, 1.2, Ink::Primary);
            space.line(&[base(a), base(b)], 0.35, 0.9, Ink::Muted);
            space.line(&[wall[0], wall[3]], 0.2, 0.7, Ink::Muted);
        }
    }

    /// The lines of equal height over the ground: each cell's own crossings of
    /// each level, so a storm sits in closed rings as it does on a weather map.
    fn isobars(&self, space: &mut Space, place: impl Fn(f32, f32) -> (f32, f32)) {
        let (wide, deep) = (22, 20);
        let knot = |i: usize, j: usize| {
            let at = place(i as f32 / wide as f32, j as f32 / deep as f32);
            let height = self.relief(at);
            (self.pose.place([at.0, -height, at.1]), height)
        };
        let knots: Vec<(V3, f32)> = (0..=deep)
            .flat_map(|j| (0..=wide).map(move |i| (i, j)))
            .map(|(i, j)| knot(i, j))
            .collect();
        let at = |i: usize, j: usize| knots[j * (wide + 1) + i];
        for level in 0..LEVELS {
            let height = LOWEST + STEP * level as f32;
            let bold = level % 3 == 0;
            for j in 0..deep {
                for i in 0..wide {
                    let ring = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                    let mut cut = ring.iter().zip(ring.iter().cycle().skip(1)).filter_map(
                        |(&(from, low), &(to, high))| {
                            let crosses = (low < height) != (high < height);
                            crosses.then(|| {
                                add(from, scale(sub(to, from), (height - low) / (high - low)))
                            })
                        },
                    );
                    if let (Some(from), Some(to)) = (cut.next(), cut.next()) {
                        let (a, width) = if bold { (0.5, 1.2) } else { (0.3, 0.8) };
                        space.line(&[from, to], a, width, Ink::Primary);
                    }
                }
            }
        }
    }

    /// Wind over the country: streams that bend round the systems they pass, and
    /// fade in and out at its edges.
    fn wind(&self, space: &mut Space) {
        let load = self.mood.load;
        for n in 0..STREAMS + GALE {
            // A gale raises its own streams one after another.
            let raised = if n < STREAMS {
                1.
            } else {
                (load * GALE as f32 - (n - STREAMS) as f32).clamp(0., 1.)
            };
            if raised <= 0. {
                break;
            }
            let seed = |salt: i32| hash(n as i32, 40 + salt);
            let turns = 1. + (n % 2) as f32;
            let head = fract(turns * self.t + seed(0));
            let lane = (2. * seed(1) - 1.) * 0.94 * self.half.1;
            let height = 10. + 26. * seed(2);
            let points: Vec<V3> = (0..=7)
                .map(|step| {
                    let along = head - (0.02 + 0.012 * load) * step as f32;
                    let at = (
                        (2.3 * along - 1.1) * self.half.0,
                        lane + 9. * (TAU * (along + seed(3))).sin(),
                    );
                    let level = self.pose.place([at.0, -height, at.1]);
                    add(level, [0., -0.5 * self.relief(at), 0.])
                })
                .collect();
            let shown = raised * ramp(0., 0.2, head) * (1. - ramp(0.75, 1., head));
            space.line(
                &points,
                0.42 * (1. + 0.6 * load) * shown,
                1.1 + 0.4 * load,
                Ink::Muted,
            );
            space.dot(points[0], 1.7, 0.6 * shown, Ink::Primary);
        }
    }

    /// Leaves the wind carries over the country, tumbling as they go.
    fn leaves(&self, space: &mut Space) {
        strain::flung(space, self.t, self.mood.load, LEAVES, |leaf, gone| {
            let lane = 0.94 * (2. * leaf.seed(1) - 1.) * self.half.1;
            let x = (leaf.seed(2) - 1.1 + 1.2 * gone) * self.half.0;
            let up = 9. + 20. * leaf.seed(3) + 5. * (TAU * (2. * gone + leaf.seed(4))).sin();
            self.over((x, lane), up)
        });
    }

    /// The systems of the agents that just changed state, ringing. A system stands
    /// for a count, so they are the last of their state, which the changes added.
    fn news(&self, space: &mut Space) {
        for status in ORDER {
            let systems = self.systems.iter().rev();
            let systems = systems.filter(|system| system.status == status);
            for (system, age) in systems.zip(self.mood.news.of(status)) {
                self.ring(space, system, age);
            }
        }
    }

    /// The rings and sparks of a system whose agent changed `age` seconds ago.
    fn ring(&self, space: &mut Space, system: &System, age: f32) {
        let middle = self.over(system.at, 12. * system.size);
        for stroke in herald::strokes((0., 0.), 5. * system.size, system.status, age) {
            let points: Vec<V3> = stroke
                .points
                .iter()
                .map(|&(x, y)| add(middle, [x, y, 6.]))
                .collect();
            space.line(&points, stroke.a, stroke.width, stroke.ink);
        }
    }

    /// A working agent's cyclone: a funnel winding up from its foot, turning
    /// fast, with what it has lifted going round.
    fn cyclone(&self, space: &mut Space, system: &System) {
        let turn = TAU * (6. * self.t + system.spin);
        let sway = TAU * (2. * self.t + system.spin);
        let funnel = |up: f32, angle: f32| {
            let r = 1.6 + 9.5 * up * up + 1.8 * up;
            let lean = 3.4 * (1. + 0.8 * self.mood.load) * up * (sway + 2. * up).sin();
            let at = (
                system.at.0 + r * angle.cos() + lean,
                system.at.1 + r * angle.sin(),
            );
            add(
                self.over(system.at, 25. * system.size * up),
                scale(self.level(system.at, at), system.size),
            )
        };
        let light = system.light;
        for arm in [0., 0.5] {
            space.curve(
                (20, 5),
                |up| funnel(up, turn + TAU * (arm + 1.4 * up)),
                0.62 * light,
                1.3,
                Ink::Working,
            );
        }
        space.curve(
            (16, 8),
            |round| funnel(1., TAU * round),
            0.8 * light,
            1.2,
            Ink::Working,
        );
        const SIDES: usize = 8;
        let side = |n: usize| TAU * n as f32 / SIDES as f32;
        for band in [(0.3, 0.7), (0.7, 1.)] {
            for n in 0..SIDES {
                let skin = [
                    funnel(band.0, side(n)),
                    funnel(band.0, side(n + 1)),
                    funnel(band.1, side(n + 1)),
                    funnel(band.1, side(n)),
                ];
                space.sheet(&skin, 0.36 * light, Ink::Working);
            }
        }
        let rise = fract(2. * self.t + system.spin);
        space.dot(
            funnel(rise, turn + 9. * rise),
            2.4,
            light * (1. - rise),
            Ink::Working,
        );
        space.dot(self.over(system.at, 1.), 4., light, Ink::Working);
    }

    /// The stage's step from one place on the level ground to another.
    fn level(&self, from: (f32, f32), to: (f32, f32)) -> V3 {
        self.pose.aim([to.0 - from.0, 0., to.1 - from.1])
    }

    /// One heap of a cloud about the country's own point `at`: a lit ball inside
    /// its outline, which is what a cloud shows at this size.
    fn billow(&self, space: &mut Space, at: V3, r: f32, (face, rim): (f32, f32), ink: Ink) {
        let pose = self.pose.moved(at);
        let finish = Finish {
            ink,
            face,
            edge: 0.,
            width: 0.,
        };
        space.ball(&pose, r, 7, finish);
        let middle = pose.place([0.; 3]);
        let outline: Vec<V3> = (0..=14)
            .map(|n| add(middle, round(r, TAU * n as f32 / 14., 0.)))
            .collect();
        space.line(&outline, rim, 1., ink);
    }

    /// A blocked agent's thunderhead: three heaped clouds, a bolt that holds and
    /// flares on its beat, and the ring its strike sends over the ground.
    fn storm(&self, space: &mut Space, system: &System) {
        let beat = fract(3. * self.t + system.spin);
        let flare = (1. - beat).powi(3);
        let light = system.light;
        let size = system.size;
        for heap in [
            [-6., 27., 0., 6.],
            [5.5, 27.5, 1., 6.6],
            [0., 32., -2., 7.6],
        ] {
            let [x, up, z, r] = heap.map(|n| n * size);
            let billow = r * (1. + 0.05 * (TAU * (2. * self.t + system.spin) + x).sin());
            self.billow(
                space,
                [
                    system.at.0 + x,
                    -self.relief(system.at) - up,
                    system.at.1 + z,
                ],
                billow,
                ((0.24 + 0.16 * flare) * light / 0.62, 0.3 * light),
                Ink::Blocked,
            );
        }
        let bolt = [
            (1., 22.),
            (-3., 15.),
            (1.6, 13.),
            (-1.4, 6.),
            (1., 5.),
            (0., 0.),
        ]
        .map(|(x, up)| self.over((system.at.0 + size * x, system.at.1), size * up));
        space.line(&bolt, light * (0.6 + 0.35 * flare), 1.9, Ink::Blocked);
        let r = size * (3. + 10. * beat);
        space.curve(
            (18, 9),
            |round| {
                let (sin, cos) = (TAU * round).sin_cos();
                self.over((system.at.0 + r * cos, system.at.1 + r * sin), 0.5)
            },
            light * (0.3 + 0.6 * (1. - beat)),
            1.5,
            Ink::Blocked,
        );
        space.dot(bolt[5], 4.4, light, Ink::Blocked);
        space.part(Part::Atmosphere, |space| {
            for drop in 0..7 {
                let seed = hash(drop, 60);
                let fall = fract(4. * self.t + seed + system.spin);
                let at = (
                    system.at.0 + 18. * size * (hash(drop, 61) - 0.5),
                    system.at.1 + 9. * size * (hash(drop, 62) - 0.5),
                );
                let top = self.over(at, 21. * size * (1. - fall));
                space.line(&[top, add(top, [0., 3.4, 0.])], 0.4, 0.9, Ink::Primary);
            }
        });
    }

    /// An idle agent's fair cloud, drifting on a slow circle and throwing its
    /// shadow on the ground.
    fn fair(&self, space: &mut Space, system: &System) {
        let q = TAU * (self.t + system.spin);
        let at = (system.at.0 + 3. * q.sin(), system.at.1 + 2. * q.cos());
        let light = system.light * (0.86 + 0.14 * q.cos());
        for heap in [[-4.6, 13., 3.9], [4.4, 13.4, 3.5], [0., 15.4, 5.2]] {
            let [x, up, r] = heap.map(|n| n * system.size);
            self.billow(
                space,
                [at.0 + x, -self.relief(system.at) - up, at.1],
                r,
                (0.8 * light, 0.72 * light),
                Ink::Idle,
            );
        }
        let shadow: Vec<V3> = (0..10)
            .map(|n| {
                let (sin, cos) = (TAU * n as f32 / 10.).sin_cos();
                self.over(
                    (
                        at.0 + 8. * system.size * cos,
                        at.1 + 3.6 * system.size * sin,
                    ),
                    0.3,
                )
            })
            .collect();
        space.sheet(&shadow, 0.4 * light, Ink::Idle);
        space.dot(self.over(at, 14.5 * system.size), 3.4, light, Ink::Idle);
    }

    /// A done agent's sun, down on the grass and nearly out: a half disc and the
    /// light it still lays on the ground.
    fn sundown(&self, space: &mut Space, system: &System) {
        let fade = 0.5 - 0.5 * (TAU * (self.t + system.spin)).cos();
        let light = system.light * (0.6 + 0.4 * fade);
        let foot = self.over(system.at, 0.);
        let rim = |r: f32, n: usize| {
            let (sin, cos) = (TAU / 2. * n as f32 / 8.).sin_cos();
            let r = r * system.size;
            add(foot, [r * cos, -r * sin, 0.])
        };
        let disc: Vec<V3> = (0..=8).map(|n| rim(6.4, n)).collect();
        space.sheet(&disc, light, Ink::Done);
        space.line(&disc, light, 1.3, Ink::Done);
        for n in [1, 3, 5, 7] {
            space.line(&[rim(8.2, n), rim(10.6, n)], 0.8 * light, 1., Ink::Done);
        }
        let glow = [(-9., 1.5), (9., 1.5)]
            .map(|(x, z)| self.over((system.at.0 + system.size * x, system.at.1 + z), 0.4));
        space.line(&glow, light, 1.2, Ink::Done);
    }

    /// Fog, for an agent whose state the daemon has not named: three banks
    /// lying over one another, sliding.
    fn fog(&self, space: &mut Space, system: &System) {
        for bank in 0..3 {
            let slide = 3. * (TAU * (self.t + system.spin) + 2. * bank as f32).sin();
            let ends = [-8., -3., 3., 8.].map(|x: f32| {
                let up = 3. + 3.6 * bank as f32 + 0.8 * (x + slide).sin();
                self.over(
                    (system.at.0 + system.size * (0.9 * x + slide), system.at.1),
                    system.size * up,
                )
            });
            space.line(&ends, system.light, 1.5, Ink::Unknown);
        }
    }
}

/// How much a node `away` panel pixels from the press gains at `left`: the
/// full [`RIPPLE_FLARE`] at the press itself, easing to none exactly at
/// [`RIPPLE_REACH`] and staying there for every place past it.
pub(super) fn ripple_gain(away: f32, left: f32) -> f32 {
    (1. - away / RIPPLE_REACH).clamp(0., 1.) * RIPPLE_FLARE * left
}

/// Draws the weather of `nodes` into the gap `g` is staged in, with `ripple` —
/// a press on the panel still settling and the share of it left — flaring the
/// nodes near where it landed.
pub(super) fn plot(g: &mut G, unit: Unit, nodes: &[(usize, Node)], ripple: Option<(Ripple, f32)>) {
    let half = (g.stage.x / unit.u, g.stage.room / (2. * unit.u));
    let mut weather = Weather::at(g.t, half, nodes, g.mood);
    if let Some((ripple, left)) = ripple {
        weather.flare(ripple.place, left, g.stage, unit);
    }
    weather
        .space()
        .draw_through(g, |(x, y)| (unit.x(x), unit.y(y)), unit.width(1.));
}
