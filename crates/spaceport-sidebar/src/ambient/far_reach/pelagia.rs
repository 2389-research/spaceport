//! Pelagia: lantern jellies swim up through a brine tank, and the fleet drives
//! them.
//!
//! A bell is a turned shell. It snaps shut, drives itself along its own axis,
//! leans into the way it is going and falls open again as it glides. Whatever
//! hangs from it is placed by where the bell stood a moment before, later the
//! further down it hangs, so the arms and the tentacles trail a stroke behind.
//! Each stroke leaves a ring of brine turning below. A working shift swims
//! harder, and a still one barely stirs.
//!
//! The rim carries one light for each counted agent. A gap with room for several
//! jellies shares the fleet between them, so the tank counts the room rather
//! than one school of it.

use super::{
    depth::{badge, fitted, glow, mix},
    support::{Bay, bays},
};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, round, scale},
    stage::{TAU, fract, hash, ramp},
};
use core::f32::consts::PI;

/// The bell slack: its radius at the rim and its height.
const RIM: f32 = 68.;
const CROWN: f32 = 52.;
/// The bands of the shell from rim to crown, and the panels round it.
const BANDS: usize = 7;
const PANELS: usize = 24;
/// The lappets the margin is cut into.
const LAPPETS: usize = 16;
/// The tentacles hung from the rim and the ruffled arms hung from the middle.
const TENTACLES: usize = 22;
const ARMS: usize = 4;
/// Strokes in a loop, and how long after a bell moves the far end of what hangs
/// from it follows, as a share of the loop.
const STROKES: f32 = 3.;
const LAG: f32 = 0.13;
/// How long the ring a stroke throws down lasts, as a share of the loop.
const WAKE: f32 = 0.26;
const MOTES: usize = 46;
/// The jellies the longest gap holds: past this each has more room, not company.
const SCHOOL: usize = 4;

pub(super) fn plot(g: &mut G, bench: Bench) {
    brine(g, bench);
    for bay in bays(bench, 242., SCHOOL) {
        let body = bench.inset((bay.x, bay.y), fitted(bench, &bay, (184., 224.)));
        let jelly = Jelly::at(g.t, bench.load() as f32, bay.i);
        jelly.draw(g, body, bay);
    }
}

/// One jelly at one instant.
struct Jelly {
    t: f32,
    load: f32,
    i: usize,
}

impl Jelly {
    fn at(t: f32, load: f32, i: usize) -> Self {
        Self { t, load, i }
    }

    /// The same jelly `ago` of the loop earlier.
    fn earlier(&self, ago: f32) -> Self {
        Self {
            t: fract(self.t - ago),
            ..*self
        }
    }

    /// How far through its stroke the bell is. Each jelly keeps its own time.
    fn stroke(&self) -> f32 {
        fract(STROKES * self.t + 0.37 * self.i as f32)
    }

    /// How tightly the bell is drawn, 0 slack to 1: shut fast, opened slowly.
    fn squeeze(&self) -> f32 {
        let s = self.stroke();
        ramp(0., 0.2, s) * (1. - ramp(0.24, 0.96, s)) * mix(0.42, 1., self.load)
    }

    /// The rim's radius and the crown's height above it.
    fn shell(&self) -> (f32, f32) {
        let squeeze = self.squeeze();
        (RIM - 19. * squeeze, CROWN + 13. * squeeze)
    }

    /// Where the bell stands, its axis up through the crown. It wanders toward
    /// the viewer and away, and each stroke lifts it.
    fn pose(&self) -> Pose {
        let q = TAU * self.t + 2.2 * self.i as f32;
        let s = self.stroke();
        // It climbs through the end of a squeeze and sinks through the glide.
        let lift = ramp(0.08, 0.42, s) * (1. - ramp(0.42, 1., s));
        let reach = mix(0.5, 1., self.load);
        Pose::FRONT
            .moved([
                20. * reach * q.sin(),
                -26. - 15. * reach * lift,
                34. * (q + 0.9).cos() - 14.,
            ])
            .turned([0., 0., 1.], 0.24 * reach * q.cos())
            .turned([1., 0., 0.], PI / 2. - 0.4 - 0.2 * (q + 0.5).sin())
            .turned([0., 0., 1.], 0.5 * (q + 1.).sin())
    }

    /// The shell's radius and height `f` of the way from the rim to the crown.
    fn profile(&self, f: f32) -> (f32, f32) {
        let (rim, crown) = self.shell();
        let (sin, cos) = (f * PI / 2.).sin_cos();
        // Drawn tight, the margin turns in under the shoulder.
        let tuck = 1. - 0.16 * self.squeeze() * (1. - f).powi(3);
        (rim * cos.max(0.).powf(0.8) * tuck, crown * sin)
    }

    /// A point of the margin at `angle`, on the edge of its lappets.
    fn margin(&self, angle: f32) -> V3 {
        let (r, z) = self.profile(0.);
        let lappet = (0.5 * LAPPETS as f32 * angle).sin().abs();
        round(r + 1.5 * lappet, angle, z - 5.5 * lappet)
    }

    /// Where agent `j` of `n` rides the rim.
    fn light(&self, j: usize, n: usize) -> V3 {
        // The census lists blocked agents first, so they ride the near side.
        let angle = PI / 2. + TAU * j as f32 / n.max(1) as f32;
        let (r, z) = self.profile(0.);
        self.pose().place(round(r + 1., angle, z + 1.5))
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: Bay) {
        let pose = self.pose();
        let (rim, crown) = self.shell();
        let mut space = Space::behind(vec![Cover::Ball {
            at: pose.place([0., 0., 0.28 * crown]),
            r: 0.6 * rim,
        }]);
        self.wakes(&mut space);
        self.tentacles(&mut space);
        self.arms(&mut space);
        self.bell(&mut space, &pose);
        let n = bay.marks.len();
        let r = if n > 24 { 2.8 } else { 4.2 };
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        for j in 0..n {
            glow(&mut space, self.light(j, n), r, bay.marks.get(j), beat);
        }
        show(g, bench, space);
        for j in 0..n {
            badge(g, bench, self.light(j, n), r, bay.marks.get(j));
        }
    }

    /// The shell, its ribs, its lappets and the lantern inside it.
    fn bell(&self, space: &mut Space, pose: &Pose) {
        let squeeze = self.squeeze();
        let profile: Vec<(f32, f32)> = (0..=BANDS)
            .map(|n| self.profile(n as f32 / BANDS as f32))
            .collect();
        let skin = Finish {
            ink: Ink::Primary,
            face: 0.2 + 0.02 * squeeze,
            edge: 0.,
            width: 1.,
        };
        space.lathe(pose, &profile, PANELS, skin);
        for rib in 0..PANELS {
            let angle = TAU * rib as f32 / PANELS as f32;
            let strong = rib % 3 == 0;
            let at = |f: f32| {
                let (r, z) = self.profile(f * if strong { 1. } else { 0.72 });
                pose.place(round(r, angle, z))
            };
            let (a, width) = if strong { (0.56, 1.3) } else { (0.3, 0.8) };
            space.curve((9, 3), at, a, width, Ink::Primary);
        }
        for band in [2, 4, 6] {
            space.arc(pose, profile[band], (0., TAU), 0.3, 0.9, Ink::Primary);
        }
        let edge = |f: f32| pose.place(self.margin(TAU * f));
        space.curve((6 * LAPPETS, 3), edge, 0.6, 1.7, Ink::Muted);
        self.lantern(space, pose);
    }

    /// Four looped organs about a lamp, seen through the shell.
    fn lantern(&self, space: &mut Space, pose: &Pose) {
        let (rim, crown) = self.shell();
        let beat = self.squeeze();
        space.inside(|space| {
            for leaf in 0..4 {
                let turn = TAU * (leaf as f32 + 0.5) / 4.;
                let at = |f: f32| {
                    let (sin, cos) = (0.35 + (TAU - 0.7) * f).sin_cos();
                    let out = round(0.29 * rim - 0.15 * rim * cos, turn, 0.52 * crown);
                    pose.place(add(out, round(0.17 * rim * sin, turn + PI / 2., 0.)))
                };
                space.curve((16, 4), at, 0.55, 1.6, Ink::Muted);
            }
            let heart = pose.place([0., 0., 0.55 * crown]);
            space.lamp(heart, 17. + 10. * beat, 0.4 + 0.2 * beat, Ink::Muted);
        });
    }

    /// The tentacles: thin threads that hang from the rim and stream after it.
    fn tentacles(&self, space: &mut Space) {
        for n in 0..TENTACLES {
            let seed = |k: i32| hash((n + 31 * self.i) as i32, k);
            let angle = TAU * n as f32 / TENTACLES as f32;
            let long = 74. + 46. * seed(1);
            let at = |f: f32| {
                let then = self.earlier(LAG * f);
                let (rim, _) = then.profile(0.);
                let curl = 7. * f * (TAU * (1.6 * f - 2. * self.t) + TAU * seed(2)).sin();
                let r = rim * (1. - 0.3 * f) + curl;
                then.pose()
                    .place(round(r, angle + 0.25 * f * (seed(3) - 0.5), -4. - long * f))
            };
            let strong = n % 3 == 0;
            let (a, width, ink) = if strong {
                (0.52, 1.4, Ink::Muted)
            } else {
                (0.36, 0.9, Ink::Primary)
            };
            space.curve((15, 5), at, a, width, ink);
            // A stinging bead runs down each one with the stroke.
            let bead = at(fract(self.stroke() + seed(4)));
            space.dot(bead, 2.2, 0.55, Ink::Muted);
        }
    }

    /// The ruffled arms: ribbons that twist as they hang.
    fn arms(&self, space: &mut Space) {
        for arm in 0..ARMS {
            let turn = TAU * (arm as f32 + 0.25) / ARMS as f32;
            let at = |across: f32, down: f32| {
                let then = self.earlier(1.15 * LAG * down);
                let twist = turn + 2.6 * down + 0.5 * (TAU * (down - self.t)).sin();
                let half = 8.5 * (1. - 0.75 * down) * (across - 0.5) * 2.;
                let ruffle = 3. * (TAU * (4. * down + 0.5 * across - 2. * self.t)).sin();
                let spine = round(11. + 5. * down, turn, 6. - 104. * down);
                then.pose()
                    .place(add(spine, round(half + ruffle * down, twist, 0.)))
            };
            let ribbon = Finish {
                ink: Ink::Muted,
                face: 0.2,
                edge: 0.,
                width: 1.,
            };
            space.drape((2, 13), at, ribbon);
            for side in [0., 1.] {
                space.curve((26, 2), |f| at(side, f), 0.5, 1.1, Ink::Muted);
            }
        }
    }

    /// The rings of brine the last strokes threw down, turning as they widen.
    fn wakes(&self, space: &mut Space) {
        for back in 0..STROKES as usize {
            let gone = (self.stroke() - 0.16 + back as f32) / STROKES / WAKE;
            if !(0. ..1.).contains(&gone) {
                continue;
            }
            // The ring leaves from where the bell stood and no longer follows it.
            let pose = self.earlier(gone * WAKE).pose();
            let fade = ramp(0., 0.12, gone) * (1. - gone) * mix(0.35, 1., self.load);
            let out = 1. - (1. - gone).powi(2);
            let r = mix(0.72 * RIM, 1.05 * RIM, out);
            let z = -10. - 92. * out;
            space.arc(&pose, (r, z), (0., TAU), 0.55 * fade, 1.5, Ink::Primary);
            for n in 0..18 {
                let p = TAU * n as f32 / 18.;
                let roll = |f: f32| {
                    let (sin, cos) = (TAU * (0.6 * f - 2. * gone) + p).sin_cos();
                    pose.place(round(r + 7. * cos, p, z + 7. * sin))
                };
                space.curve((7, 7), roll, 0.4 * fade, 0.9, Ink::Primary);
            }
        }
    }
}

/// The brine itself: motes at every depth that drift down as the jellies rise,
/// and shafts of light from the surface.
fn brine(g: &mut G, bench: Bench) {
    let (across, down) = (bench.across() as f32, bench.down() as f32);
    let (t, load) = (g.t, bench.load() as f32);
    let mut space = Space::behind(Vec::new());
    space.part(Part::Atmosphere, |space| {
        for shaft in 0..3 {
            let sway = 0.12 * (TAU * t + 2. * shaft as f32).sin();
            let x = across * (0.75 * shaft as f32 - 0.9 + sway);
            let lean = 0.5 * across;
            // Each length of it is fainter than the one above, down to nothing.
            const LENGTHS: usize = 9;
            for n in 0..LENGTHS {
                let at = |n: usize, wide: f32| {
                    let f = n as f32 / LENGTHS as f32;
                    let y = mix(-down, 0.7 * down, f);
                    [x + lean * f + wide * (16. + 40. * f), y, -70. + 30. * f]
                };
                let beam = [at(n, 0.), at(n, 1.), at(n + 1, 1.), at(n + 1, 0.)];
                let a = 0.13 * (1. - n as f32 / LENGTHS as f32);
                space.sheet(&beam, a, Ink::Primary);
            }
        }
        for n in 0..MOTES {
            let seed = |k: i32| hash(n as i32, k);
            let fall = fract(seed(1) + if n % 3 == 0 { 2. } else { 1. } * t);
            let z = 170. * seed(2) - 110.;
            let drift = 6. * (TAU * (t + seed(3))).sin();
            let at = [
                (2. * seed(4) - 1.) * 0.95 * across + drift,
                mix(-down, down, fall),
                z,
            ];
            // It fades in at the surface and out at the bed, so none blinks.
            let a = (0.22 + 0.3 * seed(5)) * (PI * fall).sin().max(0.).sqrt();
            let tail = add(at, scale([0., -1., 0.], 3. + 6. * load));
            space.line(&[tail, at], 0.5 * a, 0.8, Ink::Primary);
            space.dot(at, 1.2 + 1.3 * seed(6), a, Ink::Primary);
        }
    });
    show(g, bench, space);
}

#[cfg(test)]
mod tests;
