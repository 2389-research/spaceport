//! Dispatch: a night desk's fanfold manifest, fed off the rollers of its printer
//! and folded down into a tray, with one printed label for each assignment the
//! fleet lists.
//!
//! The paper hangs in deep pleats seen from one side. A stamp rides down it on a
//! beam, one pleat at a time: it slides over, drops, strikes a seal in the margin
//! and lifts off, and the whole sheet kicks under the blow. When the last pleat
//! is sealed it runs back up to the printer.

use super::super::{
    draw::{G, Ink, Part},
    space::{Pose, Space, V3},
    stage::{TAU, clamp, fract, ramp},
};
use super::{
    bench::Bench,
    stand::{Lot, finish, hoop, lots, share, token},
    support::{SIDES, ink},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The room one desk is composed for, and the most a gap earns.
const LOT: (f32, f32) = (252., 640.);
const MOST: f32 = 4.;
/// Half the paper's width, and the part of it labels are printed in: the rest is
/// the margin the seals are struck in.
const WIDE: f32 = 84.;
const PRINTED: (f32, f32) = (-72., 38.);
const MARGIN: f32 = 57.;
/// The height one pleat is folded at, and how far its folds stand out.
const PLEAT: f32 = 62.;
const FOLD: f32 = 16.;
/// The share of the loop the stamp works down the sheet in.
const STAMPS: (f32, f32) = (0.04, 0.84);
/// How far off the paper the stamp rides, and the share of its turn at a pleat
/// at which it strikes.
const RIDES: f32 = 36.;
const STRIKES: f32 = 0.56;

pub(super) fn plot(b: &Bench, g: &mut G) {
    for lot in lots(b, LOT, MOST) {
        let desk = Desk::at(g.t, b.load, &lot);
        let mut space = Space::behind(Vec::new());
        desk.printer(&mut space);
        desk.tray(&mut space);
        for k in 0..desk.pleats {
            desk.pleat(&mut space, k, &lot);
        }
        desk.stamp(&mut space);
        b.within(lot.at, 1.).show(g, space);
    }
}

/// The desk at one instant.
struct Desk {
    t: f32,
    load: f32,
    root: Pose,
    /// Where the paper leaves the rollers and where it reaches the tray.
    top: f32,
    foot: f32,
    pleats: usize,
}

/// One pleat of the paper: its plane, whose X runs across and whose Y runs down
/// the slope, and half its length.
struct Pleat {
    pose: Pose,
    long: f32,
}

impl Desk {
    fn at(t: f32, load: f32, lot: &Lot) -> Self {
        let t = fract(t + 0.4 * lot.i as f32);
        let q = TAU * t;
        let high = lot.half.1.min(330.);
        let (top, foot) = (58. - high, high - 40.);
        Self {
            t,
            load,
            root: Pose::FRONT
                .moved([4., 0., 0.])
                .turned([0., 1., 0.], -0.4 - 0.11 * q.sin())
                .turned([1., 0., 0.], -0.1 + 0.04 * q.cos()),
            top,
            foot,
            pleats: ((foot - top) / PLEAT).round().max(2.) as usize,
        }
    }

    /// When the stamp strikes pleat `k`.
    fn struck(&self, k: usize) -> f32 {
        let slot = (STAMPS.1 - STAMPS.0) / self.pleats as f32;
        STAMPS.0 + slot * (k as f32 + STRIKES)
    }

    /// How hard the blow on pleat `k` still pushes it back, in -1..1: a kick that
    /// rings down.
    fn kick(&self, k: usize) -> f32 {
        let since = self.t - self.struck(k);
        if since < 0. {
            return 0.;
        }
        (-since * 26.).exp() * (since * 95.).cos()
    }

    /// How far crease `n` stands out of the sheet: near and far by turns, with a
    /// slow breath running down the paper and every blow passed on along it.
    fn crease(&self, n: usize) -> f32 {
        let side = if n.is_multiple_of(2) { -1. } else { 1. };
        let breath = 1. + 0.4 * (2. * TAU * self.t - 0.9 * n as f32).sin();
        let blow: f32 = (0..self.pleats)
            .map(|k| {
                let away = (n as f32 - k as f32 - 0.5).abs() - 0.5;
                self.kick(k) * 0.42f32.powf(away)
            })
            .sum();
        side * FOLD * breath - 13. * blow
    }

    /// How far out the paper is, `y` down the desk.
    fn surface(&self, y: f32) -> f32 {
        let down = clamp((y - self.top) / (self.foot - self.top)) * self.pleats as f32;
        let k = (down as usize).min(self.pleats - 1);
        mix(self.crease(k), self.crease(k + 1), down - k as f32)
    }

    fn pleat_at(&self, k: usize) -> Pleat {
        let step = (self.foot - self.top) / self.pleats as f32;
        let y = self.top + step * (k as f32 + 0.5);
        let (from, to) = (self.crease(k), self.crease(k + 1));
        Pleat {
            pose: self
                .root
                .moved([0., y, (from + to) / 2.])
                .turned([1., 0., 0.], ((to - from) / step).atan()),
            long: (to - from).hypot(step) / 2.,
        }
    }

    /// The printer the paper is fed from: its case, and the two rollers that turn
    /// as they let the sheet down.
    fn printer(&self, space: &mut Space) {
        let steel = finish(Ink::Primary, 0.5, 0.9, 1.3);
        let case = self.root.moved([0., self.top - 30., -4.]);
        space.block(&case, [WIDE + 10., 10., 26.], steel);
        let slot = [[-WIDE, 5., 26.4], [WIDE, 5., 26.4]].map(|p| case.place(p));
        space.line(&slot, 0.6, 1.2, Ink::Muted);
        for n in 0..5 {
            let on = (TAU * (3. * self.t - n as f32 / 5.)).sin().max(0.);
            let at = case.place([-WIDE + 9. * n as f32, -2., 26.6]);
            space.dot(at, 3., 0.2 + 0.4 * on * self.load, Ink::Muted);
        }
        for side in SIDES {
            let axle = self
                .root
                .moved([0., self.top - 11., 11. * side])
                .turned([0., 1., 0.], PI / 2.);
            space.lathe(&axle, &[(8., -WIDE - 4.), (8., WIDE + 4.)], 10, steel);
            let spun = axle.turned([0., 0., 1.], side * 3. * TAU * self.t);
            for n in 0..4 {
                let (sin, cos) = (TAU * n as f32 / 4.).sin_cos();
                let rib = [-WIDE - 4., WIDE + 4.].map(|z| spun.place([8. * cos, 8. * sin, z]));
                space.line(&rib, 0.36, 0.9, Ink::Primary);
            }
        }
    }

    /// The tray under the sheet, with the paper already folded away in it.
    fn tray(&self, space: &mut Space) {
        let tray = self.root.moved([0., self.foot + 20., 0.]);
        let steel = finish(Ink::Primary, 0.5, 0.9, 1.3);
        space.block(&tray, [WIDE + 8., 6., FOLD + 12.], steel);
        for n in 0..4 {
            let y = -7. - 3.2 * n as f32;
            let side = if n % 2 == 0 { 1. } else { -1. };
            let sheet = [
                [-WIDE, y, FOLD * side],
                [WIDE, y, FOLD * side],
                [WIDE, y - 3.2, -FOLD * side],
                [-WIDE, y - 3.2, -FOLD * side],
            ];
            let sheet = sheet.map(|p| tray.place(p));
            space.sheet(&sheet, 0.24, Ink::Primary);
            space.line(&[sheet[0], sheet[1], sheet[2]], 0.5, 1., Ink::Primary);
        }
    }

    /// One pleat of the sheet: the paper, its printed bars and sprocket holes, the
    /// labels of its share of the fleet and the seal in its margin.
    fn pleat(&self, space: &mut Space, k: usize, lot: &Lot) {
        let Pleat { pose, long } = self.pleat_at(k);
        let kick = self.kick(k).abs();
        let put = |x: f32, y: f32| pose.place([x, y, 0.4]);
        let paper = [
            put(-WIDE, -long),
            put(WIDE, -long),
            put(WIDE, long),
            put(-WIDE, long),
        ];
        let stock = finish(Ink::Primary, 0.62 + 0.3 * kick, 0.85, 1.3);
        space.plate(&paper, pose.facing(), stock);
        space.part(Part::Hud, |space| {
            for side in SIDES {
                let x = side * (WIDE - 7.);
                space.line(&[put(x, -long), put(x, long)], 0.28, 0.8, Ink::Primary);
                for n in 0..5 {
                    let y = long * (0.4 * n as f32 - 0.8);
                    space.dot(put(side * (WIDE - 3.4), y), 2.4, 0.44, Ink::Primary);
                }
            }
        });
        let slots = lot.c.slots();
        let mine = share(slots.len(), self.pleats, k);
        let form = Form::of(slots.len().div_ceil(self.pleats), long);
        for (n, &status) in slots[mine].iter().enumerate() {
            form.label(space, &pose, n, status);
        }
        self.seal(space, &pose, k);
    }

    /// The seal in a pleat's margin: a faint printed ring until it is struck, then
    /// a bright one that cools for the rest of the loop.
    fn seal(&self, space: &mut Space, pose: &Pose, k: usize) {
        let since = self.t - self.struck(k);
        let hot = if since < 0. { 0. } else { (-since * 5.).exp() };
        let at = pose.moved([MARGIN, 0., 0.6]);
        hoop(
            space,
            &at,
            (15., 0.),
            0.36 + 0.6 * hot,
            1.2 + hot,
            Ink::Muted,
        );
        hoop(space, &at, (10., 0.), 0.3 + 0.6 * hot, 1. + hot, Ink::Muted);
        let star: [V3; 11] = core::array::from_fn(|n| {
            let r = if n % 2 == 0 { 8. } else { 3.6 };
            let (sin, cos) = (TAU * n as f32 / 10. - PI / 2.).sin_cos();
            at.place([r * cos, r * sin, 0.])
        });
        space.face(&star[..10], at.facing(), 0.24 + 0.76 * hot, Ink::Muted);
        space.line(&star, 0.34 + 0.6 * hot, 1. + 0.5 * hot, Ink::Muted);
        // The shock of the blow, which runs out across the paper.
        let gone = since / 0.07;
        if (0. ..1.).contains(&gone) {
            let ring = (15. + 30. * gone, 0.);
            hoop(space, &at, ring, 0.6 * (1. - gone), 1.5, Ink::Muted);
        }
    }

    /// Where the stamp hangs: how far across and down the sheet it is, and how
    /// high it rides over the paper, in 0..1.
    fn riding(&self) -> (f32, f32, f32) {
        let step = (self.foot - self.top) / self.pleats as f32;
        let level = |k: f32| self.top + step * (k + 0.5);
        let round = (self.t - STAMPS.0) / (STAMPS.1 - STAMPS.0) * self.pleats as f32;
        let last = self.pleats as f32 - 1.;
        if !(0. ..self.pleats as f32).contains(&round) {
            // Back up the sheet in one run, swinging wide of the labels.
            let since = fract(self.t - STAMPS.1) / (1. - STAMPS.1 + STAMPS.0);
            let up = ramp(0.05, 0.95, since);
            return (
                MARGIN + 18. * (PI * up).sin(),
                mix(level(last), level(0.), up),
                1.,
            );
        }
        let (k, turn) = (round.floor(), fract(round));
        let slide = ramp(0., 0.36, turn);
        let from = (k - 1.).max(0.);
        let lift = 1. - ramp(0.4, STRIKES, turn).powi(2) * (1. - ramp(0.64, 0.96, turn));
        (MARGIN, mix(level(from), level(k), slide), lift)
    }

    /// The stamp, the beam it hangs from and the two rails the beam runs on.
    fn stamp(&self, space: &mut Space) {
        let (x, y, lift) = self.riding();
        let rail = FOLD + RIDES + 6.;
        let steel = finish(Ink::Muted, 0.6, 0.95, 1.3);
        for side in SIDES {
            let run = [self.top - 34., self.foot + 24.]
                .map(|y| self.root.place([side * (WIDE + 13.), y, rail]));
            space.line(&run, 0.5, 1.6, Ink::Muted);
            let shoe = self.root.moved([side * (WIDE + 13.), y, rail]);
            space.block(&shoe, [4., 7., 4.], steel);
        }
        let beam = [-WIDE - 13., WIDE + 13.].map(|x| self.root.place([x, y - 4., rail]));
        space.line(&beam, 0.6, 2., Ink::Muted);
        let z = mix(self.surface(y) + 2., rail - 6., lift);
        let die = self.root.moved([x, y, z]);
        let body = [
            (16., 0.),
            (16., 7.),
            (6., 12.),
            (6., 24.),
            (10., 27.),
            (10., 32.),
        ];
        space.lathe(&die, &body, 12, steel);
        let glow = 1. - ramp(0., 0.5, lift);
        space.lamp(
            die.place([0., 0., 2.]),
            16. + 12. * glow,
            0.2 + 0.4 * glow,
            Ink::Muted,
        );
    }
}

/// The form a pleat is printed on: how its labels are ruled into rows.
struct Form {
    columns: usize,
    rows: usize,
    /// The room one label has, across and down the slope.
    cell: (f32, f32),
}

impl Form {
    /// The rows that give `most` labels the largest squares on a pleat `long` to
    /// either side of its middle.
    fn of(most: usize, long: f32) -> Self {
        let ruled = |rows: usize| {
            let columns = most.max(1).div_ceil(rows);
            let cell = (
                (PRINTED.1 - PRINTED.0) / columns as f32,
                (2. * long - 9.) / rows as f32,
            );
            Self {
                columns,
                rows,
                cell,
            }
        };
        (2..=4).map(ruled).fold(ruled(1), |best, form| {
            if form.side() > best.side() {
                form
            } else {
                best
            }
        })
    }

    fn side(&self) -> f32 {
        self.cell.0.min(self.cell.1).min(40.)
    }

    /// Where label `n` is printed on the pleat's own plane.
    fn place(&self, n: usize) -> (f32, f32) {
        let (row, column) = (n / self.columns, n % self.columns);
        (
            PRINTED.0 + self.cell.0 * (column as f32 + 0.5),
            self.cell.1 * (row as f32 + 0.5 - self.rows as f32 / 2.),
        )
    }

    /// One label: a tinted square on the paper with its agent's mark in it.
    fn label(&self, space: &mut Space, pose: &Pose, n: usize, status: AgentStatus) {
        let (x, y) = self.place(n);
        let r = 0.43 * self.side();
        let corner = |a: f32, b: f32| pose.place([x + a * r, y + b * r, 0.8]);
        let square = [
            corner(-1., -1.),
            corner(1., -1.),
            corner(1., 1.),
            corner(-1., 1.),
        ];
        space.face(&square, pose.facing(), 0.8, ink(status));
        let [a, b, c, d] = square;
        space.line(&[a, b, c, d, a], 0.55, 1., Ink::Primary);
        token(space, &pose.moved([x, y, 1.]), 0.58 * r, status, 1.);
    }
}

/// The way from `a` to `b` at `share`.
fn mix(a: f32, b: f32, share: f32) -> f32 {
    a + (b - a) * share
}

#[cfg(test)]
mod tests;
