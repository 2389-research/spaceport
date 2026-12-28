//! Pennon: a sky dragon that winds through the gap after a burning pearl, with
//! the fleet's pennons flying from its back.
//!
//! The dragon flies one closed course, from deep in the sky to close by, so its
//! body follows where its head has been and passes in front of itself. It gains
//! on the pearl, opens its jaws and takes it. The light runs down the whole body
//! to the tail, and then the dragon lets the pearl go and the chase begins again.
//! Every counted agent is a pennon on a staff. A working one streams, an idle
//! one hangs slack, a finished one flies with its streamer, and a blocked one has
//! torn loose and drags on a cord.

mod beast;

use super::depth::{badge, glow, mix};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink, Part},
    space::{Cover, Space, V3, add, cross, round, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The share of its course the dragon's body covers.
const LONG: f32 = 0.51;
/// When the jaws open, when they close on the pearl, and when they let it go.
const GAPE: f32 = 0.4;
const CAUGHT: f32 = 0.5;
const LOOSED: f32 = 0.82;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let marks = bench.marks();
    let n = marks.len();
    let half = (bench.across() as f32, bench.down() as f32);
    let dragon = Dragon::at(g.t, bench.load() as f32, half);
    let mut space = Space::behind(dragon.covers());
    dragon.sky(&mut space);
    dragon.pearl(&mut space);
    dragon.body(&mut space);
    dragon.head(&mut space);
    dragon.tail(&mut space);
    let beat = 0.5 + 0.5 * (4. * TAU * dragon.t).sin();
    let r = if n > 20 { 3.3 } else { 4.5 };
    let tags: Vec<(V3, AgentStatus)> = (0..n)
        .map(|j| {
            let status = marks.get(j);
            (dragon.tag(&mut space, (j, n), status), status)
        })
        .collect();
    for &(at, status) in &tags {
        glow(&mut space, at, r, status, beat);
    }
    show(g, bench, space);
    for (at, status) in tags {
        badge(g, bench, at, r, status);
    }
}

/// The dragon at one instant.
struct Dragon {
    t: f32,
    load: f32,
    half: (f32, f32),
    /// Its size, 1 in a gap 232 across.
    k: f32,
}

/// One place on the dragon: where it is, the way it flies there, out of its
/// flank, and out of its back.
#[derive(Clone, Copy)]
struct Joint {
    at: V3,
    way: V3,
    flank: V3,
    back: V3,
}

impl Joint {
    /// The point `on` ahead, `out` of the flank and `up` out of the back.
    fn place(&self, on: f32, out: f32, up: f32) -> V3 {
        let p = add(scale(self.way, on), scale(self.flank, out));
        add(self.at, add(p, scale(self.back, up)))
    }
}

impl Dragon {
    fn at(t: f32, load: f32, half: (f32, f32)) -> Self {
        Self {
            t,
            load,
            half,
            k: (half.0.min(half.1) / 116.).clamp(0.6, 1.25),
        }
    }

    /// The course, `u` of the way round: one bend each way along the gap's longer
    /// side for every turn, far off through one half and close through the other.
    fn course(&self, u: f32) -> V3 {
        let a = TAU * u;
        let (wide, high) = self.half;
        let (long, short) = (wide.max(high), wide.min(high));
        let along = 0.74 * long * a.sin();
        let across = 0.45 * short * (2. * a + 0.5).sin();
        let z = -22. - 68. * a.cos();
        if high >= wide {
            [across, along, z]
        } else {
            [along, across, z]
        }
    }

    /// The dragon `down` its length, 0 at the head and 1 at the root of the tail.
    fn joint(&self, down: f32) -> Joint {
        self.on_course(self.t - LONG * down, down)
    }

    fn on_course(&self, u: f32, down: f32) -> Joint {
        let way = unit(sub(self.course(u + 0.004), self.course(u - 0.004)));
        let side = unit(cross(way, [0., 0., 1.]));
        let front = cross(side, way);
        // It rolls as it flies, so it shows its back and then a flank.
        let (sin, cos) = (0.75 * (TAU * (2. * u + 0.1)).sin()).sin_cos();
        let flank = add(scale(side, cos), scale(front, sin));
        let back = add(scale(front, cos), scale(side, -sin));
        // A ripple runs down the body, faster than the dragon flies.
        let ripple = 5. * self.k * ramp(0.03, 0.4, down) * (TAU * (3. * down - 3. * self.t)).sin();
        Joint {
            at: add(self.course(u), scale(side, ripple)),
            way,
            flank,
            back,
        }
    }

    /// How thick the body is `down` its length.
    fn thick(&self, down: f32) -> f32 {
        let neck = 0.72 + 0.28 * ramp(0., 0.12, down);
        self.k * (3.5 + 15.5 * (1. - down).max(0.).powf(0.75)) * neck
    }

    /// How far down the body the swallowed light has gone.
    fn swallowed(&self) -> f32 {
        mix(-0.15, 1.2, (self.t - CAUGHT) / (LOOSED - CAUGHT))
    }

    /// How brightly the swallowed light shows `down` the body.
    fn lit(&self, down: f32) -> f32 {
        (1. - ((down - self.swallowed()) / 0.13).powi(2)).max(0.)
    }

    /// How far ahead of the dragon the pearl flies, as a share of the course.
    fn lead(&self) -> f32 {
        const FREE: f32 = 0.13;
        // The chase takes from its release, through the loop's close, to the bite.
        let since = fract(self.t - LOOSED);
        let chase = 1. - LOOSED + CAUGHT;
        let gained = ramp(0.28 * chase, chase, since);
        FREE * ramp(0., 0.1, since) * (1. - gained)
    }

    /// How far the jaws are open, 0 to 1.
    fn gape(&self) -> f32 {
        let bite = ramp(GAPE, CAUGHT - 0.03, self.t) * (1. - ramp(CAUGHT, CAUGHT + 0.025, self.t));
        let spit =
            ramp(LOOSED - 0.05, LOOSED, self.t) * (1. - ramp(LOOSED + 0.03, LOOSED + 0.1, self.t));
        let breath = 0.12 + 0.08 * (3. * TAU * self.t).sin();
        breath + (1. - breath) * bite.max(0.8 * spit)
    }

    /// The body hides what passes behind it.
    fn covers(&self) -> Vec<Cover> {
        const BALLS: usize = 22;
        (0..BALLS)
            .map(|n| {
                let down = n as f32 / BALLS as f32;
                Cover::Ball {
                    at: self.joint(down).at,
                    r: 0.62 * self.thick(down),
                }
            })
            .collect()
    }

    /// The share of its length a staff at `root` stands to: less on the inside of a
    /// bend, where its neighbours close in, and less beside the gap's edge.
    fn reach(&self, down: f32, root: V3, staff: V3) -> f32 {
        let turn = sub(self.joint(down - 0.04).way, self.joint(down + 0.04).way);
        let inside = clamp(turn[0] * staff[0] + turn[1] * staff[1]);
        let near = 340. / (340. - root[2]);
        let room = |at: f32, half: f32| clamp((half - 20. - (at * near).abs()) / 26.);
        let edge = room(root[0], self.half.0).min(room(root[1], self.half.1));
        (1. - 0.6 * inside) * mix(0.15, 1., edge)
    }

    /// Flies agent `j`'s pennon and answers where its mark is.
    fn tag(&self, space: &mut Space, (j, n): (usize, usize), status: AgentStatus) -> V3 {
        let own = hash(j as i32, 3);
        let down = 0.07 + 0.9 * (j as f32 + 0.5) / n as f32;
        let joint = self.joint(down);
        let side = if j.is_multiple_of(2) { -1. } else { 1. };
        let crowd = n > 20;
        let k = self.k * if crowd { 0.8 } else { 1. };
        // In a crowd every other pair stands taller, clear of its neighbours.
        let tall = if crowd && (j / 2) % 2 == 1 { 1.75 } else { 1. };
        let root = joint.place(0., 0.8 * side * self.thick(down), 0.4 * self.thick(down));
        let staff = unit(add(scale(joint.flank, side), scale(joint.back, 0.45)));
        let tip = add(
            root,
            scale(staff, 17. * k * tall * self.reach(down, root, staff)),
        );
        space.line(&[root, tip], 0.75, 1.5, Ink::Primary);
        // The cloth streams back along the way the dragon has come.
        let (stream, long, flap, beats) = match status {
            AgentStatus::Working => (1., 27., 2.6, 6.),
            AgentStatus::Done => (0.85, 27., 3.4, 3.),
            AgentStatus::Blocked => (0.75, 19., 3.2, 4.),
            _ => (0.28, 20., 1.6, 2.),
        };
        let fall = unit(add(scale(joint.way, -stream), [0., 1. - stream, 0.]));
        let from = if status == AgentStatus::Blocked {
            // Torn off its staff, it swings on what is left of the cord.
            let swing = 7. * (TAU * (2. * self.t + own)).sin();
            let end = add(tip, scale(fall, 12. * k));
            let end = add(end, scale(staff, k * 0.6 * swing));
            let cord = |f: f32| {
                let sag = 4. * k * (PI * f).sin();
                add(add(scale(tip, 1. - f), scale(end, f)), [0., sag, 0.])
            };
            space.curve((6, 3), cord, 0.8, 1.3, Ink::Muted);
            end
        } else {
            tip
        };
        let deep = 5.6 * k;
        let cloth = |f: f32, half: f32| {
            let wave = k * flap * f * (TAU * (beats * self.t + own - 0.7 * f)).sin();
            let p = add(from, scale(fall, k * long * f));
            let lift = add(scale(staff, half * deep), scale(joint.back, wave));
            add(p, add(lift, scale(staff, -0.4 * deep)))
        };
        let steps = if crowd { 2 } else { 4 };
        for n in 0..steps {
            let (f, g) = (n as f32 / steps as f32, (n + 1) as f32 / steps as f32);
            let cell = [cloth(f, -1.), cloth(f, 1.), cloth(g, 1.), cloth(g, -1.)];
            space.sheet(&cell, 0.75, Ink::Primary);
        }
        // Its fly is cut in a swallow's tail.
        let notch = [
            cloth(1., 1.),
            cloth(1.4, 1.1),
            cloth(1.12, 0.),
            cloth(1.4, -1.1),
            cloth(1., -1.),
        ];
        space.sheet(
            &[notch[0], notch[1], notch[2], notch[3], notch[4]],
            0.7,
            Ink::Primary,
        );
        let hem = [
            &[cloth(0., -1.), cloth(0., 1.), cloth(0.5, 1.)][..],
            &notch[..],
            &[cloth(0.5, -1.), cloth(0., -1.)][..],
        ]
        .concat();
        space.line(&hem, 0.8, 1.2, Ink::Primary);
        if status == AgentStatus::Done {
            space.curve(
                (9, 3),
                |f| cloth(1.1 + 1.1 * f, 0.5 * f),
                0.7,
                1.3,
                Ink::Muted,
            );
        }
        add(cloth(0.52, 0.), [0., 0., 1.5])
    }
}

#[cfg(test)]
mod tests;
