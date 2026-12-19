//! Parallax: successive frames of a rotating corridor converge on a distant
//! vanishing point, and depth marks travel toward the observer.
//!
//! The corridor's depth is not linear in its parameter, so the far frames crowd
//! together and the near ones open out: the control steers the far end of the
//! corridor aside, and the near frames stay almost stationary as it does.

use super::super::{
    draw::{G, Ink, Part, polar},
    stage::{TAU, fract, ramp, sample},
};
use core::f32::consts::PI;

/// How far the corridor's far end is drawn from its middle, in local pixels.
const DEPTH: f32 = 109.;
/// The corridor's rails, one per eighth of a turn: each is drawn with the next
/// one's rail just behind it.
const FRAMES: usize = 8;
/// The depth marks that travel the corridor, and the steps along each ring.
const MARKS: usize = 22;
const RING: usize = 8;
/// The rays that read the depth the marks pass through.
const RAYS: usize = 8;

pub(super) fn plot(g: &mut G) {
    let corridor = Corridor { q: g.q, m: g.m };
    rails(g, &corridor);
    marks(g, &corridor);
    rays(g, &corridor);
    g.light(corridor.at(0., 0.), 8., 0.6, Ink::Primary);
}

/// The corridor as this frame turns it: the loop's phase about its axis and the
/// control's deflection of its far end.
struct Corridor {
    q: f32,
    m: f32,
}

impl Corridor {
    /// The point `f` of the way down the corridor, on the ring at `a` radians:
    /// depth is quadratic in `f`, so the far half of the corridor is drawn much
    /// closer together than the near half.
    fn at(&self, f: f32, a: f32) -> (f32, f32) {
        let depth = 0.035 + 0.965 * f * f;
        let angle = a + 0.42 * (3. * f + self.q).sin() + 0.54 * self.m * f;
        let (x, y) = polar(0., 0., DEPTH * depth, angle);
        let vanish = 1. - depth;
        (
            x + vanish * (34. * self.m + 21. * self.q.sin()),
            y + vanish * 19. * self.q.cos() + 0.13 * y,
        )
    }
}

/// The corridor's eight rails: each the outline of one frame, and behind it the
/// shadow the next one casts a twentieth of a turn on, which is what gives the
/// tunnel its depth.
fn rails(g: &mut G, corridor: &Corridor) {
    for k in 0..FRAMES {
        let a = TAU * (k as f32 + 0.5) / FRAMES as f32;
        let rail = sample(28, |f, _| corridor.at(f, a));
        let c = if k % 2 == 0 { Ink::Primary } else { Ink::Muted };
        g.path(&rail, 0.42, 1., c);
        let shadow = sample(28, |f, _| corridor.at(f, a + 0.05));
        g.path(&shadow, 0.27, 0.76, Ink::Primary);
    }
}

/// The depth marks: rings of the corridor that travel from the far end toward
/// the observer, each fading in as it arrives and out as it passes, with the
/// studs that read how far down the corridor it has come.
fn marks(g: &mut G, corridor: &Corridor) {
    for i in 0..MARKS {
        let f = fract((i as f32 + g.t * 2.) / MARKS as f32);
        let fade = ramp(0., 0.21, f) * ramp(1., 0.92, f);
        let ring = sample(RING, |step, _| corridor.at(f, TAU * (step + 0.0625)));
        let c = if i % 2 == 0 { Ink::Primary } else { Ink::Muted };
        g.path(&ring, 0.5 * fade, 1.24, c);
        for j in (0..RING).step_by(2) {
            g.dot(ring[j], 4. * f + 0.8, 0.58 * fade, Ink::Muted);
        }
    }
}

/// The rays that read the corridor's depth: one per eighth of a turn, sampled
/// at the place down the corridor the loop has reached and drawn as a shaft
/// rather than a line, so each narrows as it recedes.
fn rays(g: &mut G, corridor: &Corridor) {
    g.part(Part::Hud, |g| {
        for i in 0..RAYS {
            let f = fract(g.t + i as f32 / RAYS as f32);
            let a = TAU * (i as f32 + 0.5) / RAYS as f32;
            let ray = sample(7, |v, _| corridor.at(f * (1. - v * 0.088), a));
            g.ray(&ray, 0.59 * (f * PI).sin(), 1.48, Ink::Muted);
        }
    });
}

#[cfg(test)]
mod tests;
