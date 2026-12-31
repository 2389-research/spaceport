//! The garden's figure: a planted bed seen from over its front edge, with the
//! fleet's creatures living in it.
//!
//! A creature's spot is a place on the panel, since the pointer has to find it
//! there, so the bed is laid out from the panel back: every spot is carried to
//! the depth that draws it exactly where the lattice put it. The lower a spot
//! is, the nearer it stands, so a near creature is larger and stands in front of
//! what is planted behind it.
//!
//! The creatures are in the status inks and nothing dims them. The ground, the
//! path and the plants are in the theme's two, on the lattice's corners, where no
//! creature lives. A breeze crosses the bed once a loop, bends what it passes
//! and opens the flowers.

use super::{
    Clip, Creature, HOVER, PITCH, RING, SPIN, at_cell, cells_of, hash_of,
    moods::{self, Gust},
};
use crate::ambient::{
    draw::{G, Ink, Part},
    fleet::Turn,
    momentum::Air,
    space::{EYE, Finish, Pose, Space, V3, add, near, round, scale},
    stage::{TAU, fract, hash, ramp},
};
use spaceport_client::protocol::AgentStatus;
use std::rc::Rc;

/// How far the camera looks down on the middle of the bed, in radians from
/// level.
const LEAN: f32 = 0.62;
/// How much deeper a spot stands for each pixel it is higher up the panel, and
/// the furthest from the middle any spot stands.
const RECEDE: f32 = 0.85;
const REACH: f32 = 128.;
/// The most corners that are planted, whatever the panel's size.
const PLANTED: f32 = 64.;
/// The thickness of the cut edge the bed shows at its front, in panel pixels.
const SOIL: f32 = 9.;
/// The gap between the bed and the ends of the room the rows leave.
const MARGIN: f32 = 7.;

/// One creature as a frame draws it.
pub(super) struct Resident<'a> {
    pub creature: &'a Creature,
    /// How it came to its state, if that was reported.
    pub turn: Option<Turn>,
    /// Where it is drawn, in panel pixels: its spot, and any step a click gave it.
    pub at: (f32, f32),
    pub hovered: bool,
}

/// An oval a creature's body or head is drawn as, in panel pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Oval {
    pub at: (f32, f32),
    /// How far it reaches across and down from its middle.
    pub reach: (f32, f32),
}

impl Oval {
    pub(super) fn holds(self, point: (f32, f32)) -> bool {
        let across = (point.0 - self.at.0) / self.reach.0;
        let down = (point.1 - self.at.1) / self.reach.1;
        across * across + down * down <= 1.
    }
}

/// How a creature holds itself: the size of its body and its head, and how much
/// of them shows.
struct Bearing {
    wide: f32,
    tall: f32,
    head: f32,
    light: f32,
    ink: Ink,
}

impl Bearing {
    /// Where the head is, for a body standing in `pose`.
    fn skull(&self, pose: &Pose) -> Pose {
        pose.moved([0., -self.tall - 0.35 * self.head, 0.4 * self.wide])
    }

    /// The middle of the body and of the head, and how far each reaches across and
    /// down: the outlines the creature is drawn in. An egg or a sleeper has no
    /// head of its own.
    fn outlines(&self, pose: &Pose) -> impl Iterator<Item = (V3, (f32, f32))> {
        let high = 0.5 * self.tall * LEAN.cos() + 0.35 * self.wide * LEAN.sin();
        let body = (pose.place([0., -0.5 * self.tall, 0.]), (self.wide, high));
        let head = (self.skull(pose).place([0.; 3]), (self.head, self.head));
        core::iter::once(body).chain((self.head > 0.).then_some(head))
    }
}

/// The bed at one instant, in panel pixels about the middle of the gap.
pub(super) struct Bed {
    /// The gap's middle on the panel.
    pub(super) middle: (f32, f32),
    /// Half the gap's size.
    pub(super) half: (f32, f32),
    pub(super) t: f32,
    /// How hard the machines are working, from 0 to 1.
    pub(super) load: f32,
    pub(super) gusts: Vec<Gust>,
    /// What a hand has done to the air, or `None` where none can.
    air: Option<Rc<Air>>,
}

impl Bed {
    /// The bed in the gap `clip`, `t` of the way through the loop, with no wind and
    /// nobody new in it.
    fn still(clip: Clip, t: f32, air: Option<Rc<Air>>) -> Self {
        Self {
            middle: (clip.x + clip.w / 2., clip.y + clip.h / 2.),
            half: (clip.w / 2., clip.h / 2.),
            t,
            load: 0.,
            gusts: Vec::new(),
            air,
        }
    }

    /// The stage's point that is drawn at a place on the panel, on the ground.
    pub(super) fn ground(&self, (x, y): (f32, f32)) -> V3 {
        let (x, y) = (x - self.middle.0, y - self.middle.1);
        let z = y * RECEDE.min(REACH / self.half.1.max(1.));
        let size = near(z);
        [x / size, y / size, z]
    }

    /// The stage's point `up` pixels over a stage point.
    pub(super) fn over(at: V3, up: f32) -> V3 {
        let (sin, cos) = Self::lean(at).sin_cos();
        add(at, [0., -up * cos, up * sin])
    }

    /// How far something standing at `at` is seen from above. The bed turns
    /// toward the viewer as it nears, so a near creature stands up as straight as
    /// a far one instead of showing the top of its head.
    fn lean(at: V3) -> f32 {
        LEAN - (at[1] / (EYE - at[2])).atan()
    }

    /// The stage's point `across` and `ahead` along the ground from another.
    pub(super) fn along(at: V3, across: f32, ahead: f32) -> V3 {
        let (sin, cos) = Self::lean(at).sin_cos();
        add(at, [across, ahead * sin, ahead * cos])
    }

    /// The pose of something standing at `at` and turned to `yaw`: X to its
    /// side, Y down and Z the way it looks.
    fn stand(at: V3, yaw: f32) -> Pose {
        Pose::FRONT
            .moved(at)
            .turned([1., 0., 0.], -Self::lean(at))
            .turned([0., 1., 0.], yaw)
    }

    /// How hard the breeze blows over a place, from 0 to 1. It crosses the bed
    /// from its near left to its far right once a loop.
    fn breeze(&self, at: V3) -> f32 {
        let along = (at[0] - at[1]) / (self.half.0 + self.half.1).max(1.);
        let off = fract(self.t - 0.28 * along) - 0.5;
        (-off * off * 60.).exp()
    }

    /// The bed itself: a lawn mown in stripes that run away to the fence, the cut
    /// edge along its front, and a path of set stones.
    fn plot(&self, space: &mut Space) {
        const ROWS: usize = 9;
        let (back, front) = (
            self.middle.1 - self.half.1 + 2. * MARGIN,
            self.middle.1 + self.half.1 - SOIL - 2.,
        );
        let row = |n: usize| {
            let share = n as f32 / ROWS as f32;
            self.ground((self.middle.0, back + share * (front - back)))
        };
        // A stripe keeps its width along the ground, so the far end needs more.
        let wide = 1.1 * self.half.0 / near(row(0)[2]);
        let stripes = 2 * (wide / 19.).ceil() as usize;
        let edge = |n: usize| (2. * n as f32 / stripes as f32 - 1.) * wide;
        for n in 0..ROWS {
            let (far, close) = (row(n), row(n + 1));
            for stripe in 0..stripes {
                let (left, right) = (edge(stripe), edge(stripe + 1));
                let patch = [
                    add(far, [left, 0., 0.]),
                    add(far, [right, 0., 0.]),
                    add(close, [right, 0., 0.]),
                    add(close, [left, 0., 0.]),
                ];
                let shade = if stripe % 2 == 0 { 0.25 } else { 0.12 };
                space.sheet(&patch, shade, Ink::Primary);
                space.line(&[patch[0], patch[3]], 0.2, 0.7, Ink::Primary);
            }
        }
        let (left, right) = (
            add(row(ROWS), [-wide, 0., 0.]),
            add(row(ROWS), [wide, 0., 0.]),
        );
        let deep = |at: V3| Self::over(at, -SOIL);
        space.sheet(&[left, right, deep(right), deep(left)], 0.34, Ink::Muted);
        space.line(&[left, right], 0.6, 1.5, Ink::Primary);
        space.line(&[deep(left), deep(right)], 0.4, 1., Ink::Muted);
        self.fence(
            space,
            add(row(0), [-wide, 0., 0.]),
            add(row(0), [wide, 0., 0.]),
        );
        self.path(space, back, front);
    }

    /// Pickets along the far edge.
    fn fence(&self, space: &mut Space, from: V3, to: V3) {
        let posts = (self.half.0 / 6.).clamp(8., 44.) as usize;
        let at = |n: usize| {
            let share = n as f32 / posts as f32;
            add(scale(from, 1. - share), scale(to, share))
        };
        for n in 0..=posts {
            let foot = at(n);
            let picket = [(-2.6, 0.), (-2.6, 12.), (0., 15.5), (2.6, 12.), (2.6, 0.)]
                .map(|(x, up)| Self::over(add(foot, [x, 0., 0.]), up));
            space.sheet(&picket, 0.42, Ink::Muted);
            space.line(&picket, 0.75, 0.9, Ink::Muted);
        }
        for up in [4.5, 9.5] {
            let rail = [Self::over(from, up), Self::over(to, up)];
            space.line(&rail, 0.6, 1.1, Ink::Muted);
        }
    }

    /// A path of flat stones winding from the front edge to the fence.
    fn path(&self, space: &mut Space, back: f32, front: f32) {
        let stones = ((front - back) / 15.).clamp(6., 30.) as usize;
        for n in 0..stones {
            let v = (n as f32 + 0.5) / stones as f32 * 2. - 1.;
            let bend = 0.4 * self.half.0.min(110.) * (2.3 * v + 0.6).sin();
            let step = if n % 2 == 0 { -5.4 } else { 5.4 };
            let foot = self.ground((
                self.middle.0 + bend + step,
                back + (0.5 + 0.48 * v) * (front - back),
            ));
            let r = 6.4 + 2. * hash(n as i32, 81);
            let slab: Vec<V3> = (0..7)
                .map(|side| {
                    let angle = TAU * (side as f32 + hash(n as i32, 82)) / 7.;
                    let r = r * (0.86 + 0.28 * hash(n as i32, 83 + side));
                    Self::along(
                        Self::over(foot, 0.8),
                        r * angle.cos(),
                        0.75 * r * angle.sin(),
                    )
                })
                .collect();
            space.sheet(&slab, 0.3, Ink::Muted);
            let mut rim = slab;
            rim.push(rim[0]);
            space.line(&rim, 0.3, 0.8, Ink::Muted);
        }
    }

    /// What grows on the lattice's corners: grass for the most part, and here
    /// and there a mushroom or a flower.
    fn planting(&self, space: &mut Space, clip: Clip) {
        let (across, down) = cells_of(clip);
        let corners = across.saturating_sub(1) * down.saturating_sub(1);
        let share = (PLANTED / corners.max(1) as f32).min(0.8);
        for corner in 0..corners {
            let (column, row) = (corner % (across - 1), corner / (across - 1));
            let id = (row * 97 + column) as i32;
            if hash(id, 70) > share {
                continue;
            }
            let cell = at_cell(clip, row * across + column, across);
            let shift = |salt: i32| 11. * (hash(id, salt) - 0.5);
            let at = (
                cell.0 + PITCH / 2. + shift(71),
                cell.1 + PITCH / 2. + shift(72),
            );
            let foot = self.ground(at);
            match hash(id, 73) {
                kind if kind < 0.68 => self.tuft(space, foot, id),
                kind if kind < 0.8 => self.mushroom(space, foot, id),
                _ => self.flower(space, foot, id),
            }
        }
    }

    /// How far something planted at `foot` leans at its top.
    fn bend(&self, foot: V3, id: i32) -> f32 {
        let idle = 0.9 * (TAU * (3. * self.t + hash(id, 74))).sin();
        (idle + 6. * self.breeze(foot)) * (1. + 1.3 * self.load) + 9. * self.gusts(foot)
    }

    /// How far the hand's wind leans the grass at `foot`: across, and toward the
    /// viewer.
    fn blown(&self, foot: V3) -> (f32, f32) {
        let size = near(foot[2]);
        let lean = self
            .air
            .as_ref()
            .map_or([0.; 2], |air| air.lean((foot[0] * size, foot[1] * size)));
        (lean[0], 0.8 * lean[1])
    }

    /// Blades of grass, bent over by the breeze.
    fn tuft(&self, space: &mut Space, foot: V3, id: i32) {
        let bend = self.bend(foot, id);
        let tall = 11. + 7. * hash(id, 75);
        let (across, ahead) = self.blown(foot);
        let bend = bend + across;
        let flat = stoop((across, ahead), 27.);
        for blade in -2..=2_i32 {
            let side = blade as f32;
            let points: [V3; 4] = core::array::from_fn(|n| {
                let up = n as f32 / 3.;
                let lean = side * (1.2 + 2.3 * up) + bend * up * up;
                let tall = tall * (1. - 0.12 * side.abs());
                Self::over(Self::along(foot, lean, ahead * up * up), tall * up * flat)
            });
            space.line(&points, 0.44, 1.1, Ink::Primary);
        }
    }

    /// Fallen leaves, which the hand's wind picks up and drops.
    fn litter(&self, space: &mut Space) {
        for leaf in self.air.iter().flat_map(|air| &air.leaves) {
            let place = (self.middle.0 + leaf.at[0], self.middle.1 + leaf.at[1]);
            let at = Self::over(self.ground(place), leaf.at[2] + 1.);
            let (sin, cos) = leaf.angle.sin_cos();
            let edge = 1.2 + 0.8 * (2.3 * leaf.angle).sin();
            let [tip, left, stem, right] = [(4.4, 0.), (0., edge), (-4.4, 0.), (0., -edge)]
                .map(|(x, y)| add(at, [x * cos - y * sin, x * sin + y * cos, 0.]));
            space.sheet(&[tip, left, stem, right], 0.7, Ink::Primary);
            space.line(&[tip, left, stem, right, tip], 0.5, 0.8, Ink::Primary);
        }
    }

    /// A toadstool: a stem under a domed cap.
    fn mushroom(&self, space: &mut Space, foot: V3, id: i32) {
        let size = 0.95 + 0.45 * hash(id, 75);
        let up = Self::stand(foot, 0.).turned([1., 0., 0.], TAU / 4.);
        let part = |face: f32, edge: f32| Finish {
            ink: Ink::Primary,
            face,
            edge,
            width: 0.9,
        };
        let stem = [(2., 0.), (1.4, 8.6)].map(|(r, z)| (size * r, size * z));
        space.lathe(&up, &stem, 5, part(0.4, 0.));
        let cap =
            [(6.6, 8.), (5.6, 11.4), (3., 13.8), (0., 14.6)].map(|(r, z)| (size * r, size * z));
        space.lathe(&up, &cap, 8, part(0.62, 0.));
        space.arc(&up, cap[0], (0., TAU), 0.5, 1., Ink::Primary);
    }

    /// A flower on a stalk, which opens as the breeze goes by.
    fn flower(&self, space: &mut Space, foot: V3, id: i32) {
        let bend = self.bend(foot, id);
        let tall = 14. + 8. * hash(id, 75);
        let (across, ahead) = self.blown(foot);
        let bend = bend + across;
        let flat = stoop((across, ahead), 30.);
        let stalk: [V3; 4] = core::array::from_fn(|n| {
            let up = n as f32 / 3.;
            Self::over(
                Self::along(foot, bend * up * up, ahead * up * up),
                tall * up * flat,
            )
        });
        space.line(&stalk, 0.42, 1., Ink::Muted);
        let wind = (across.hypot(ahead) / 14.).min(1.);
        let open = 0.35 + 0.65 * self.breeze(foot).max(self.gusts(foot).abs()).max(wind);
        let head = Self::stand(stalk[3], 0.).turned([1., 0., 0.], TAU / 4.);
        for petal in 0..6 {
            let angle = TAU * petal as f32 / 6.;
            let (r, lift) = (8. * open, 6.4 * (1. - open));
            let leaf = [
                head.place([0.; 3]),
                head.place(round(0.7 * r, angle - 0.4, 0.6 * lift)),
                head.place(round(r, angle, lift + 0.8)),
                head.place(round(0.7 * r, angle + 0.4, 0.6 * lift)),
            ];
            space.sheet(&leaf, 0.6, Ink::Primary);
            space.line(&leaf[1..], 0.5, 0.8, Ink::Primary);
        }
        space.dot(Self::over(stalk[3], 1.), 1.8, 0.7, Ink::Primary);
    }

    /// Fireflies over the bed, each on a round of its own above its shadow.
    fn fireflies(&self, space: &mut Space) {
        for n in 0..9 {
            let turn = TAU * (self.t + hash(n, 90));
            let at = (
                self.middle.0 + self.half.0 * (1.5 * hash(n, 91) - 0.75 + 0.14 * (2. * turn).sin()),
                self.middle.1 + self.half.1 * (1.4 * hash(n, 92) - 0.7 + 0.1 * turn.cos()),
            );
            let foot = self.ground(at);
            let up = 15. + 5. * (3. * turn).sin();
            let glow = 0.3 + 0.7 * (0.5 + 0.5 * (4. * turn).sin()).powi(2);
            space.lamp(Self::over(foot, up), 3.6, 0.5 * glow, Ink::Primary);
        }
    }

    /// One creature, doing what its state does.
    fn resident(&self, space: &mut Space, resident: &Resident) {
        let turn = self.turn(resident);
        let (ground, foot) = self.footing(resident);
        let turn_of = resident.turn;
        self.moment(space, ground, resident.creature.status, turn_of);
        if resident.hovered {
            Self::hoop(space, foot, HOVER, (0.6, 1.4), Ink::Primary);
        }
        let (pose, bearing) = self.posture(resident);
        Self::body(space, &pose, &bearing);
        let light = bearing.light;
        match resident.creature.status {
            AgentStatus::Working => Self::scurry(space, foot, turn, light),
            AgentStatus::Idle => {
                let deep = moods::drowse(turn_of);
                Self::doze(space, foot, turn, light, deep);
                self.overgrow(space, ground, deep);
            }
            AgentStatus::Blocked => Self::wave(space, foot, &pose, turn, light),
            AgentStatus::Done => {
                let sprout = (moods::grown(turn_of), moods::bloom(turn_of));
                Self::settle(space, foot, turn, light, sprout);
            }
            AgentStatus::Unknown => {}
        }
    }

    /// Where a creature is through a loop of its own, as an angle.
    fn turn(&self, resident: &Resident) -> f32 {
        TAU * (self.t + hash_of(&resident.creature.pane, SPIN))
    }

    /// The ground a creature stands on, and where its feet are: off the ground
    /// while it jumps.
    fn footing(&self, resident: &Resident) -> (V3, V3) {
        // The spot is the creature's middle, so its feet are a little below it.
        let ground = self.ground((resident.at.0, resident.at.1 + 6.));
        (ground, Self::over(ground, moods::bounce(resident.turn)))
    }

    /// How a creature stands and holds itself, doing what its state does.
    fn posture(&self, resident: &Resident) -> (Pose, Bearing) {
        let turn = self.turn(resident);
        let (_, foot) = self.footing(resident);
        let (pose, mut bearing) = match resident.creature.status {
            AgentStatus::Working => {
                let run = 3. * turn;
                let hop = 2. * (0.5 - 0.5 * (4. * run).cos());
                let bearing = Bearing {
                    wide: 4.9,
                    tall: 8.,
                    head: 4.,
                    light: 0.52,
                    ink: Ink::Working,
                };
                let at = Self::over(Self::round_about(foot, run), hop);
                (Self::stand(at, -run), bearing)
            }
            AgentStatus::Idle => {
                let breath = (2. * turn).sin();
                let deep = moods::drowse(resident.turn);
                let bearing = Bearing {
                    wide: 6.8 + 0.3 * breath + 0.9 * deep,
                    tall: (6.6 + 0.6 * breath) * (1. - 0.28 * deep),
                    head: 0.,
                    light: 0.36 * (0.86 + 0.14 * turn.cos()) * (1. - 0.2 * deep),
                    ink: Ink::Idle,
                };
                (Self::stand(foot, 0.9), bearing)
            }
            AgentStatus::Blocked => {
                let bearing = Bearing {
                    wide: 4.8,
                    tall: 11.5,
                    head: 4.4,
                    light: 0.56,
                    ink: Ink::Blocked,
                };
                (Self::stand(foot, 0.22 * (2. * turn).cos()), bearing)
            }
            AgentStatus::Done => {
                let bearing = Bearing {
                    wide: 5.4,
                    tall: 8.,
                    head: 3.9,
                    // At its dimmest at the loop's start, which is the frame a
                    // reduced-motion hold keeps, so finished work rests below idle.
                    light: 0.2 + 0.08 * (0.5 - 0.5 * (TAU * self.t).cos()),
                    ink: Ink::Done,
                };
                (Self::stand(foot, -0.35), bearing)
            }
            AgentStatus::Unknown => {
                let egg = Bearing {
                    wide: 5.4,
                    tall: 11.5,
                    head: 0.,
                    light: 0.3,
                    ink: Ink::Unknown,
                };
                (Self::stand(foot, 0.), egg)
            }
        };
        if resident.hovered {
            bearing.light = 0.6;
        }
        // It braces against the wind here, so the pointer finds it as it is drawn.
        let brace = (0.02 * self.blown(foot).0).clamp(-0.4, 0.4);
        (pose.turned([0., 0., 1.], brace), bearing)
    }

    /// The point of the small round a working creature runs about its spot.
    fn round_about(foot: V3, angle: f32) -> V3 {
        let (sin, cos) = angle.sin_cos();
        Self::along(foot, 2.4 * cos, 2.4 * sin)
    }

    /// A flat ring on the ground about `foot`.
    pub(super) fn hoop(space: &mut Space, foot: V3, r: f32, (a, width): (f32, f32), ink: Ink) {
        let points: Vec<V3> = (0..=18)
            .map(|n| {
                let (sin, cos) = (TAU * n as f32 / 18.).sin_cos();
                Self::along(foot, r * cos, r * sin)
            })
            .collect();
        space.line(&points, a, width, ink);
    }

    /// A creature's body and head: an egg with its outline, and a round head
    /// with ears and eyes on the side it looks to.
    fn body(space: &mut Space, pose: &Pose, bearing: &Bearing) {
        let Bearing {
            wide,
            tall,
            head,
            light,
            ink,
        } = *bearing;
        let skin = Finish {
            ink,
            face: 0.62 * light,
            edge: 0.,
            width: 0.,
        };
        let up = pose.turned([1., 0., 0.], TAU / 4.);
        let egg =
            [(0.55, 0.), (1., 0.28), (0.86, 0.66), (0.3, 1.)].map(|(r, z)| (wide * r, tall * z));
        space.lathe(&up, &egg, 7, skin);
        let outline = |space: &mut Space, middle: V3, (across, high): (f32, f32)| {
            let points: Vec<V3> = (0..=14)
                .map(|n| {
                    let (sin, cos) = (TAU * n as f32 / 14.).sin_cos();
                    add(middle, [across * cos, high * sin, 0.])
                })
                .collect();
            space.line(&points, light, 1.1, ink);
        };
        for (middle, reach) in bearing.outlines(pose) {
            outline(space, middle, reach);
        }
        if head <= 0. {
            return;
        }
        let skull = bearing.skull(pose);
        space.ball(&skull, head, 7, skin);
        for side in [-1., 1.] {
            let ear = [(0.35, -0.8), (0.75, -1.9), (0.95, -0.55)]
                .map(|(x, y)| skull.place([side * head * x, head * y, 0.]));
            space.line(&ear, light, 1.1, ink);
            let eye = skull.place([0.42 * side * head, -0.1 * head, head]);
            if skull.facing()[2] > 0. {
                space.dot(eye, 1.3, 1.1 * light, ink);
            }
        }
    }

    /// Working: running a small round about its spot, looking where it goes and
    /// kicking up dust.
    fn scurry(space: &mut Space, foot: V3, turn: f32, light: f32) {
        let run = 3. * turn;
        for puff in 1..=3 {
            let back = puff as f32;
            let at = Self::over(Self::round_about(foot, run - 0.55 * back), 0.8 * back);
            space.dot(
                at,
                1. + 0.5 * back,
                light * (0.9 - 0.2 * back),
                Ink::Working,
            );
        }
    }

    /// Idle: curled up low and breathing, with a z drifting off it. The deeper it
    /// sleeps, from 0 to 1, the flatter it lies and the larger the z.
    fn doze(space: &mut Space, foot: V3, turn: f32, light: f32, deep: f32) {
        let tail = [(6.5, 0.8), (8.4, 3.1), (6., 5.5), (3.4, 4.4)]
            .map(|(x, up)| Self::over(add(foot, [x, 0., 1.]), up));
        space.line(&tail, light, 1.2, Ink::Idle);
        for ear in [-4.6, -1.4] {
            let tip = [(ear - 1.3, 5.8), (ear - 0.6, 9.8), (ear + 1.4, 6.6)]
                .map(|(x, up)| Self::over(add(foot, [x, 0., 1.]), up));
            space.line(&tip, light, 1.1, Ink::Idle);
        }
        for n in 0..2 {
            let rise = fract(2. * (turn / TAU) + 0.5 * n as f32);
            let size = (1.4 + 1.3 * rise) * (1. + 0.6 * deep);
            let at = add(Self::over(foot, 10. + 8. * rise), [4. + 2. * rise, 0., 0.]);
            let zee = [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)]
                .map(|(x, y)| add(at, [size * x, size * y, 0.]));
            let shown = ramp(0., 0.15, rise) * (1. - ramp(0.7, 1., rise));
            // One of the two always shows, so a held frame has its z.
            space.line(&zee, light * (0.25 + 0.95 * shown), 1.1, Ink::Idle);
        }
    }

    /// Blocked: up on its hind legs over a ring that swells, waving a paw.
    fn wave(space: &mut Space, foot: V3, pose: &Pose, turn: f32, light: f32) {
        let beat = 0.5 + 0.5 * (2. * turn).sin();
        Self::hoop(
            space,
            foot,
            RING * (0.86 + 0.24 * beat),
            (light * (0.6 + 0.4 * beat), 1.5),
            Ink::Blocked,
        );
        let swing = 0.5 * (6. * turn).sin();
        let shoulder = [3.4, -9., 2.];
        let elbow = add(shoulder, [3.4, -3.4, 1.3]);
        let paw = add(elbow, [2.8 * swing, -6.4, 0.8]);
        let arm = [shoulder, elbow, paw].map(|p| pose.place(p));
        space.line(&arm, light, 1.7, Ink::Blocked);
        space.dot(arm[2], 2.6, light, Ink::Blocked);
        let resting = [[-3.6, -8.4, 2.], [-5.4, -4.6, 3.1]].map(|p| pose.place(p));
        space.line(&resting, light, 1.5, Ink::Blocked);
    }

    /// Done: sitting quietly, dim, beside a sprout it has grown. The sprout is up
    /// as far as `up` says, from 0 to 1, and as far into bloom as `bloom` does.
    fn settle(space: &mut Space, foot: V3, turn: f32, light: f32, (up, bloom): (f32, f32)) {
        let sway = 0.6 * turn.sin();
        let root = add(foot, [8.6, 0., 0.]);
        let top = Self::over(add(root, [sway, 0., 0.]), (9. + 4. * bloom) * up);
        space.line(&[root, top], light, 1.1, Ink::Done);
        for side in [-1., 1.] {
            let leaf = [
                top,
                add(top, [up * side * 1.8, up * -2.4, 0.]),
                add(top, [up * side * 4., up * -2., 0.]),
                add(top, [up * side * 2.2, up * 0.2, 0.]),
            ];
            space.sheet(&leaf, light, Ink::Done);
            space.line(&leaf[1..], light, 0.9, Ink::Done);
        }
        Self::blossom(space, Self::over(top, 1.5), bloom, light.max(0.3 * bloom));
    }
}

/// The body and the head each of `residents` is drawn with in the gap `clip`, `t`
/// of the way through the loop.
pub(super) fn outlines(
    clip: Clip,
    t: f32,
    residents: &[Resident],
    air: Option<&Rc<Air>>,
) -> Vec<Vec<Oval>> {
    let bed = Bed::still(clip, t, air.cloned());
    let oval = |(at, reach): (V3, (f32, f32))| {
        let size = near(at[2]);
        Oval {
            at: (bed.middle.0 + at[0] * size, bed.middle.1 + at[1] * size),
            reach: (reach.0 * size, reach.1 * size),
        }
    };
    residents
        .iter()
        .map(|resident| {
            let (pose, bearing) = bed.posture(resident);
            bearing.outlines(&pose).map(oval).collect()
        })
        .collect()
}

/// How much of its height a blade keeps once the wind leans it by `lean` pixels: it
/// keeps its length, so it comes down as it goes over. `most` lays it flat.
fn stoop(lean: (f32, f32), most: f32) -> f32 {
    (1. - (lean.0.hypot(lean.1) / most).powi(2)).max(0.1).sqrt()
}

/// Draws the bed and its `residents` into the gap `clip` of the panel.
pub(super) fn plot(g: &mut G, clip: Clip, residents: &[Resident], air: Option<Rc<Air>>) {
    let mut bed = Bed::still(clip, g.t, air);
    bed.load = g.mood.load;
    bed.gusts = residents
        .iter()
        .filter_map(|one| Some((bed.ground((one.at.0, one.at.1 + 6.)), one.turn?.news()?)))
        .collect();
    let mut space = Space::behind(Vec::new());
    bed.plot(&mut space);
    bed.planting(&mut space, clip);
    space.part(Part::Atmosphere, |space| {
        bed.fireflies(space);
        bed.leaves(space);
        bed.litter(space);
    });
    for resident in residents {
        bed.resident(&mut space, resident);
    }
    // The bed is laid out in panel pixels, so the stage's own scales come off.
    let (wide, high) = (g.stage.scale_x, g.stage.scale_y);
    space.draw_through(g, |(x, y)| (x / wide, y / high), 1. / high);
}
