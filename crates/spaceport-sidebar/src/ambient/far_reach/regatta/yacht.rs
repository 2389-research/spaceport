//! The yacht that leads the Regatta: a slim hull up on its foils, a mast raked
//! over it, and two sails that belly to leeward and swing across in a tack.

use super::{Cover, Finish, Ink, PI, Pose, Space, TAU, V3, mix};

/// The hull's stations from the stern to the bow: how far fore of the mast each
/// one is, half its beam, and how high its deck stands.
const HULL: [(f32, f32, f32); 6] = [
    (-50., 9., 8.),
    (-30., 13., 8.5),
    (-5., 14.5, 9.),
    (22., 11., 10.),
    (46., 5., 11.5),
    (62., 0.4, 13.),
];
/// The masthead's height over the waterline, and where the jib is hoisted to.
const MAST: f32 = 178.;
const HOIST: f32 = 0.82;
/// The crew who sit out along the high rail.
const CREW: usize = 5;

/// The yacht at one instant. Its points are given `fore` of the mast, to one
/// `side` of the keel and `up` from the waterline.
pub(super) struct Yacht {
    /// Where the waterline under the mast is, and how the hull lies.
    pub(super) stand: Pose,
    pub(super) k: f32,
    /// The side the sails are on, -1 to 1, through 0 as they cross the keel.
    pub(super) side: f32,
    /// How high the hull rides over the water.
    pub(super) up: f32,
    pub(super) q: f32,
}

impl Yacht {
    pub(super) fn at(&self, fore: f32, side: f32, up: f32) -> V3 {
        self.stand
            .place([self.k * side, -self.k * up, -self.k * fore])
    }

    /// The sails hide what lies behind them.
    pub(super) fn covers(&self) -> Vec<Cover> {
        let across = self.stand.turned([0., 1., 0.], PI / 2. - 0.3 * self.side);
        [(24., 60., 26.), (62., 112., 15.)]
            .into_iter()
            .map(|(low, high, wide)| Cover::Panel {
                pose: across.standing_at(self.main(0.5, (low + high) / 2. / MAST)),
                half: (self.k * wide, self.k * (high - low) / 2.),
            })
            .collect()
    }

    /// The mainsail, `out` of the way from the mast to its free edge and `up` of
    /// the way to the masthead. It twists off toward the top.
    pub(super) fn main(&self, out: f32, up: f32) -> V3 {
        let swing = self.side * (0.1 + 0.2 * up);
        let (sin, cos) = swing.sin_cos();
        let long = out * (50. * (1. - up).powf(0.62) + 5. * (1. - up * up));
        let shake = (1. - self.side.abs()) * 6. * (14. * self.q + 5. * out).sin() * out;
        let belly = (15. * self.side * (1. - 0.5 * up) + shake) * (PI * out.powf(0.8)).sin();
        self.at(
            -long * cos - belly * sin.abs() - 6. * up,
            long * sin + belly * cos,
            mix(20., MAST, up),
        )
    }

    /// The jib, from the forestay `out` to its free edge.
    pub(super) fn jib(&self, out: f32, up: f32) -> V3 {
        let (stay, head) = (mix(58., -4., up * HOIST), mix(14., MAST, up * HOIST));
        let long = 60. * out * (1. - up).powf(0.9);
        let shake = (1. - self.side.abs()) * 7. * (12. * self.q + 4. * out).sin() * out;
        let belly = (17. * self.side + shake) * (PI * out.powf(0.8)).sin() * (1. - 0.7 * up);
        self.at(
            stay - long * 0.95,
            long * 0.16 * self.side + belly,
            head + 5. * out * (1. - up),
        )
    }

    pub(super) fn draw(&self, space: &mut Space) {
        self.foils(space);
        // The hull stands under the sails, never behind them.
        space.inside(|space| self.hull(space));
        self.rig(space);
        self.sails(space);
        self.crew(space);
    }

    fn hull(&self, space: &mut Space) {
        let skin = |face| Finish {
            ink: Ink::Primary,
            face,
            edge: 0.,
            width: 1.,
        };
        for pair in HULL.windows(2) {
            let (aft, fore) = (pair[0], pair[1]);
            let rim = |(x, wide, up): (f32, f32, f32), side: f32| self.at(x, side * wide, up);
            let keel = |(x, wide, _): (f32, f32, f32)| self.at(x, 0., -0.35 * wide);
            for side in [-1., 1.] {
                let wall = [rim(aft, side), rim(fore, side), keel(fore), keel(aft)];
                space.plate(&wall, self.stand.aim([side * 0.86, 0.5, 0.]), skin(0.8));
                space.line(&wall[..2], 0.75, 1.5, Ink::Primary);
            }
            let deck = [rim(aft, -1.), rim(aft, 1.), rim(fore, 1.), rim(fore, -1.)];
            space.plate(&deck, self.stand.aim([0., -1., 0.]), skin(0.42));
        }
        let (x, wide, up) = HULL[0];
        let stern = [
            self.at(x, -wide, up),
            self.at(x, wide, up),
            self.at(x, 0., -0.35 * wide),
        ];
        let finish = Finish {
            edge: 0.6,
            ..skin(0.6)
        };
        space.plate(&stern, self.stand.aim([0., 0., 1.]), finish);
        // The well the crew works from.
        let well = [(-40., 7.), (-12., 9.), (-12., -9.), (-40., -7.), (-40., 7.)];
        space.line(
            &well.map(|(x, side)| self.at(x, side, 9.)),
            0.45,
            1.,
            Ink::Muted,
        );
    }

    /// The struts under the hull and the wings they ride the water on.
    fn foils(&self, space: &mut Space) {
        let deep = -(self.up / self.k) - 7.;
        for (fore, wide) in [(4., 25.), (-46., 15.)] {
            space.line(
                &[self.at(fore, 0., -4.), self.at(fore - 2., 0., deep)],
                0.7,
                2.4,
                Ink::Primary,
            );
            let wing = [
                self.at(fore + 3., 0., deep),
                self.at(fore - 4., wide, deep + 3.),
                self.at(fore - 7., wide, deep + 3.),
                self.at(fore - 5., 0., deep),
                self.at(fore - 7., -wide, deep + 3.),
                self.at(fore - 4., -wide, deep + 3.),
            ];
            space.sheet(&wing, 0.5, Ink::Primary);
        }
    }

    fn rig(&self, space: &mut Space) {
        let head = self.at(-6., 0., MAST);
        space.line(
            &[self.at(0., 0., 9.), self.at(-3., 0., MAST / 2.), head],
            0.85,
            2.6,
            Ink::Primary,
        );
        let hoist = self.at(-6. * HOIST, 0., MAST * HOIST);
        for side in [-1., 1.] {
            let spread = self.at(-3., 9. * side, 0.55 * MAST);
            space.line(
                &[self.at(-6., 13.5 * side, 9.), spread, hoist],
                0.34,
                1.,
                Ink::Muted,
            );
        }
        space.line(&[self.at(60., 0., 13.), hoist], 0.4, 1., Ink::Muted);
        space.lamp(head, 7., 0.6, Ink::Primary);
        let flag = |f: f32| {
            let wave = 2.5 * (6. * self.q - 7. * f).sin() * f;
            self.at(-6. - 20. * f, wave + 8. * f * self.side, MAST + 3. - 2. * f)
        };
        space.curve((6, 3), flag, 0.7, 1.6, Ink::Primary);
    }

    fn sails(&self, space: &mut Space) {
        let cloth = |face, ink| Finish {
            ink,
            face,
            edge: 0.,
            width: 1.,
        };
        space.drape(
            (4, 8),
            |out, up| self.main(out, up),
            cloth(0.5, Ink::Primary),
        );
        space.drape((4, 6), |out, up| self.jib(out, up), cloth(0.42, Ink::Muted));
        space.curve((12, 3), |f| self.main(1., f), 0.72, 1.5, Ink::Primary);
        space.curve((6, 3), |f| self.main(f, 0.), 0.72, 2., Ink::Primary);
        for n in 1..7 {
            space.curve(
                (6, 3),
                |f| self.main(f, n as f32 / 7.),
                0.34,
                1.,
                Ink::Primary,
            );
        }
        space.curve((12, 3), |f| self.jib(1., f), 0.62, 1.3, Ink::Muted);
        space.curve((6, 3), |f| self.jib(f, 0.), 0.62, 1.3, Ink::Muted);
        for n in 1..5 {
            space.curve((6, 3), |f| self.jib(f, n as f32 / 5.), 0.28, 1., Ink::Muted);
        }
        // The class badge: a ring on the head of the main.
        let badge = |f: f32| {
            let (sin, cos) = (TAU * f).sin_cos();
            self.main(0.45 + 0.24 * cos, 0.62 + 0.05 * sin)
        };
        space.curve((14, 7), badge, 0.6, 1.3, Ink::Primary);
    }

    /// The crew sit out on the high rail and scramble across it in a tack.
    fn crew(&self, space: &mut Space) {
        for n in 0..CREW {
            let fore = -34. + 9. * n as f32;
            let over = -self.side;
            let duck = 4. * (1. - self.side.abs());
            let seat = self.at(fore, 11. * over, 10.);
            let head = self.at(fore, 17. * over, 19. - duck);
            space.line(
                &[self.at(fore + 3., 8. * over, 9.), seat, head],
                0.6,
                2.,
                Ink::Primary,
            );
            space.dot(head, 3.6 * self.k, 0.85, Ink::Primary);
        }
    }
}
