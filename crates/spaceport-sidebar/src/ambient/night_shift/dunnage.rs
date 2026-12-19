//! Dunnage: a folding barge's manifest split across an articulated rack, one
//! crate for each agent the fleet lists, with an overhead crane travelling to
//! the next bay and a lift serving the decks.
//!
//! A busy crate bobs on the loop and a blocked one stands above the stack; the
//! lift, the crane's travel and the light it scans the load with all read the
//! fleet's load. A roomier gap takes larger lids, corrugated sides and more
//! decks rather than stretching the crates already there.

use super::super::draw::{G, Ink, Part};
use super::bench::Bench;
use super::support::{Bay, SIDES, bays, closed, count, ink, mark, peak};
use spaceport_client::protocol::AgentStatus;
use std::f32::consts::PI;

/// The height one deck of a rack is composed for, in bench units, and the most
/// decks a roomy gap earns: a deck arrives at a whole threshold rather than the
/// crates stretching, so extra room changes the rack's own topology.
const PITCH: f32 = 198.;
const DECKS: f32 = 10.;

/// The columns of crates and the ranks back from the front that a rack of one,
/// two, three, four or more decks lays out: a taller rack stands fewer crates on
/// each of its decks.
const LAYOUT: [(f32, f32); 5] = [(5., 8.), (4., 5.), (4., 4.), (3., 4.), (3., 3.)];

/// The statuses a deck tallies along the head over it, in the census's own
/// order: blocked first.
const TALLY: [AgentStatus; 5] = [
    AgentStatus::Blocked,
    AgentStatus::Working,
    AgentStatus::Idle,
    AgentStatus::Done,
    AgentStatus::Unknown,
];

pub(super) fn plot(b: &Bench, g: &mut G) {
    let decks = bays(b, PITCH, DECKS);
    let Some(first) = decks.first() else {
        return;
    };
    let (step, down) = (first.step, first.v);
    crane(b, g, (decks.len(), step, down));
    for bay in &decks {
        rack(b, g, &Deck::new(bay, (decks.len(), step, down)));
    }
}

/// The overhead crane's run down the rack's long axis: the two rails with their
/// ticks, the lift travelling along them, and the light it scans the load with.
fn crane(b: &Bench, g: &mut G, (n, step, down): (usize, f32, bool)) {
    let travel = (n as f32 - 1.) * step / 2.;
    let rail = if down { b.x - 12. } else { b.y - 14. };
    let at = |d: f32, h: f32| if down { (h, d) } else { (d, h) };
    for s in SIDES {
        g.part(Part::Plate, |g| {
            for u in [0., 4.] {
                b.line(
                    g,
                    at(-travel - step * 0.41, s * (rail - u)),
                    at(travel + step * 0.41, s * (rail - u)),
                    0.38,
                    if u > 0. { 0.7 } else { 1.35 },
                    Ink::Primary,
                );
            }
        });
        let ticks = count((travel * 2. + step * 0.8) / 12., 5., 100.);
        g.part(Part::Hud, |g| {
            for j in 0..=ticks as usize {
                let d = (j as f32 / ticks - 0.5) * (travel * 2. + step * 0.8);
                let long = j.is_multiple_of(5);
                b.line(
                    g,
                    at(d, s * rail),
                    at(d, s * (rail + if long { 6. } else { 2. })),
                    if long { 0.52 } else { 0.24 },
                    0.98,
                    Ink::Muted,
                );
            }
        });
        let lift = (travel + 0.28 * step) * b.sway(s * 0.3, 2);
        let held = at(lift, s * (rail - 2.));
        let (across, deep) = if down { (4., 12.) } else { (12., 4.) };
        b.rect(
            g,
            (held.0 - across, held.1 - deep),
            (across * 2., deep * 2.),
            0.19,
            Ink::Muted,
        );
        for k in -2..=2 {
            let k = k as f32;
            b.line(
                g,
                at(lift + 4. * k, s * (rail - 5.)),
                at(lift + 4. * k + 2., s * (rail + 1.)),
                0.57,
                1.55,
                Ink::Muted,
            );
        }
        b.light(g, held, 5., 0.56, Ink::Muted);
    }
}

/// One deck of the rack and the crate geometry its bay lays out: where its
/// origin stands in the bench, how wide and deep one crate is, and how tall a
/// loaded one stands.
struct Deck<'a> {
    /// How wide one crate is across the deck.
    a: f32,
    /// The deck's own origin in the bench.
    at: (f32, f32),
    /// The bay the deck stands in, and the marks its own agents are drawn as.
    bay: &'a Bay,
    /// How deep one crate is along the deck.
    dy: f32,
    /// The columns of crates across the deck and the ranks of them back from the
    /// front.
    grid: (f32, f32),
    /// How tall a fully loaded crate stands.
    height: f32,
    /// How many decks the rack holds.
    n: usize,
    /// How much of the gap's major axis one deck is given.
    step: f32,
}

impl<'a> Deck<'a> {
    /// The deck `bay` of `n` decks holds, each `step` along the gap's major axis,
    /// laid `down` the panel rather than across it.
    fn new(bay: &'a Bay, (n, step, down): (usize, f32, bool)) -> Self {
        let grid = LAYOUT[(n - 1).min(LAYOUT.len() - 1)];
        let a = (193. / (grid.0 + grid.1))
            .min((if down { 182. } else { step - 19. }) / (grid.0 + grid.1));
        Self {
            a,
            at: (bay.x, bay.y),
            bay,
            dy: a * 0.49,
            height: (a * 1.08).min(30.),
            grid,
            n,
            step,
        }
    }

    /// The bench point of the crate at column `u` and rank `r`, `h` above the
    /// deck: the handoff's isometric floor, back to front and left to right.
    fn iso(&self, u: f32, r: f32, h: f32) -> (f32, f32) {
        let (cols, rows) = self.grid;
        (
            self.at.0 + (u - r + (rows - cols) / 2.) * self.a,
            self.at.1 + 11. + (u + r - (cols + rows - 2.) / 2.) * self.dy - h,
        )
    }
}

/// One deck: its outline, the ranks of crates standing on it, the crane clearing
/// the tallest of them, and the tally over its head.
fn rack(b: &Bench, g: &mut G, deck: &Deck) {
    let (cols, rows) = deck.grid;
    let floor = [
        deck.iso(-0.52, -0.52, 0.),
        deck.iso(cols - 0.48, -0.52, 0.),
        deck.iso(cols - 0.48, rows - 0.48, 0.),
        deck.iso(-0.52, rows - 0.48, 0.),
    ];
    for j in 0..2 {
        let lifted: Vec<(f32, f32)> = floor
            .iter()
            .map(|&(x, y)| (x, y + 6. + j as f32 * 5.))
            .collect();
        b.path(g, &closed(&lifted), 0.26, 0.91, Ink::Primary);
        if j == 0 {
            b.fill(g, &lifted, 0.045, Ink::Primary);
        }
    }
    for &(x, y) in &floor {
        b.line(g, (x, y), (x, y + 11.), 0.54, 1.3, Ink::Primary);
        b.dot(g, (x, y + 6.), 2.9, 0.6, Ink::Muted);
    }
    b.path(g, &closed(&floor), 0.52, 1.18, Ink::Primary);
    // Ranks back to front, so a crate stands in front of the one behind it and
    // the crane always clears the tallest.
    for rank in 0..(cols + rows - 1.) as usize {
        for u in 0..cols as usize {
            let j = rank as f32 - u as f32;
            if j < 0. || j >= rows {
                continue;
            }
            crate_at(b, g, deck, (u as f32, j));
        }
    }
    overhead(b, g, deck);
    head(b, g, deck);
}

/// One slot of the deck: the crate standing in it, or the outlined place one
/// would stand in where the deck's slice holds no agent.
fn crate_at(b: &Bench, g: &mut G, deck: &Deck, (u, j): (f32, f32)) {
    let status = deck.bay.c.get((u * deck.grid.1 + j) as usize);
    let (x, y) = deck.iso(u, j, 0.);
    let lift = match status {
        None => 0.,
        Some(AgentStatus::Blocked) => deck.height * 1.32,
        Some(AgentStatus::Working) => {
            deck.height * (1. + 0.085 * (2. * b.q - j + deck.bay.i as f32).sin())
        }
        Some(AgentStatus::Idle) => deck.height * 0.56,
        Some(_) => deck.height * 0.77,
    };
    let top = y - lift;
    let r = deck.a * 0.88;
    let z = deck.dy * 0.88;
    let face = [(x - r, top), (x, top - z), (x + r, top), (x, top + z)];
    let Some(status) = status else {
        b.path(g, &closed(&face), 0.23, 0.87, Ink::Primary);
        if deck.n >= 3 {
            b.line(g, (x - 3., y), (x + 3., y), 0.33, 1., Ink::Primary);
            b.line(g, (x, y - 2.), (x, y + 2.), 0.33, 1., Ink::Primary);
        } else {
            b.dot(g, (x, y), 1.8, 0.3, Ink::Primary);
        }
        return;
    };
    let tint = ink(status);
    for s in SIDES {
        let side = [(x, top + z), (x + r * s, top), (x + r * s, y), (x, y + z)];
        b.fill(g, &side, if s < 0. { 0.084 } else { 0.18 }, tint);
        b.path(g, &side, 0.41, 0.96, tint);
        if deck.n >= 2 {
            for corrugation in 1..=3 {
                let f = corrugation as f32 / 4.;
                let px = x + s * r * f;
                let pz = z * (1. - f);
                b.line(
                    g,
                    (px, top + pz + 2.),
                    (px, y + pz - 2.),
                    0.29 * b.fine,
                    0.85,
                    tint,
                );
            }
        }
    }
    b.fill(g, &face, 0.2, tint);
    b.path(g, &closed(&face), 0.52, 2.1, Ink::Primary);
    b.path(g, &closed(&face), 0.6, 1.18, tint);
    mark(b, g, (x, top), z * 0.62, status, 1.);
    if status == AgentStatus::Blocked {
        b.line(
            g,
            (x + 3., top + z + 2.),
            (x + r - 2., top + 4.),
            0.6,
            2.,
            tint,
        );
    }
    if status == AgentStatus::Working && deck.n <= 5 {
        for bar in 0..3 {
            let bar = bar as f32;
            b.rect(
                g,
                (x + 1. + bar * r * 0.23, top + z + 2. - bar * 1.5),
                (1.9, 3.),
                b.load * (0.23 + 0.34 * peak(4. * f64::from(b.q) + f64::from(bar))),
                Ink::Muted,
            );
        }
    }
    if status == AgentStatus::Done {
        b.line(
            g,
            (x - r * 0.9, top + 4.),
            (x - 2., top + z + 3.),
            0.55,
            1.2,
            tint,
        );
    }
}

/// The crane over the deck: the bar it spans the rack with, the trolley that
/// travels it, and the light it scans the stack with once the fleet is working.
fn overhead(b: &Bench, g: &mut G, deck: &Deck) {
    let (cols, rows) = deck.grid;
    let j = (rows - 1.) * 0.5 + 0.5 * rows * b.sway(PI * 0.5 + deck.bay.i as f32 * 0.61, 2);
    let clear = deck.height * 1.4 + 8.;
    let left = deck.iso(-0.5, j, clear);
    let right = deck.iso(cols - 0.5, j, clear);
    b.path(
        g,
        &[
            deck.iso(-0.5, j, 0.),
            left,
            right,
            deck.iso(cols - 0.5, j, 0.),
        ],
        0.52,
        1.35,
        Ink::Muted,
    );
    for at in [left, right] {
        b.light(g, at, 4.8, 0.57, Ink::Muted);
    }
    let (u, r) = deck.iso(
        (cols - 1.) * 0.5 + 0.39 * cols * b.sway(deck.bay.i as f32, 3),
        j,
        clear,
    );
    b.path(
        g,
        &[(u - 5., r - 6.), (u + 5., r), (u + 5., r + 5.), (u - 5., r)],
        0.6,
        1.25,
        Ink::Muted,
    );
    b.line(g, (u, r), (u, r + 7.), 0.52, 1., Ink::Muted);
    if b.load <= 0.01 {
        return;
    }
    let near = deck.iso(-0.5, j, 0.);
    let far = deck.iso(cols - 0.5, j, 0.);
    b.fill(g, &[left, right, far, near], 0.097 * b.load, Ink::Muted);
    for scan in 0..5 {
        let slot = (cols - 0.2) * (scan as f32 + 0.5) / 5. - 0.4;
        let top = clear * (0.56 + 0.37 * (3. * b.q + scan as f32 + deck.bay.i as f32).sin());
        b.line(
            g,
            deck.iso(slot, j, top),
            deck.iso(slot, j, top + 6.),
            b.load * 0.55,
            1.28,
            Ink::Muted,
        );
    }
}

/// The head over the deck: its bracket, the tally of the bay's own agents, the
/// count of decks above it and the spurs along the deck's edge.
fn head(b: &Bench, g: &mut G, deck: &Deck) {
    let (x, y) = deck.at;
    let line = y - (deck.step * 0.425).min(86.);
    for (place, status) in TALLY.into_iter().enumerate() {
        let l = x + 32. + place as f32 * 11.;
        b.rect(g, (l, line + 7.), (7., 1.), 0.36, Ink::Primary);
        for j in 0..deck.bay.c.count(status).min(4) {
            b.rect(
                g,
                (l, line + 3. - 3. * j as f32),
                (6., 1.55),
                0.57,
                ink(status),
            );
        }
    }
    g.part(Part::Plate, |g| {
        b.path(
            g,
            &[
                (x - 89., y - 32.),
                (x - 89., line + 17.),
                (x - 61., line + 2.),
                (x - 14., line + 2.),
            ],
            0.39,
            1.,
            Ink::Primary,
        );
    });
    g.part(Part::Hud, |g| {
        for j in 0..(deck.bay.i + 1).min(10) {
            b.rect(
                g,
                (x - 60. + 4. * j as f32, line + 6.),
                (2., 4.),
                0.54,
                Ink::Muted,
            );
        }
    });
    g.part(Part::Plate, |g| {
        for j in 0..deck.grid.1 as usize {
            b.line(
                g,
                deck.iso(-0.5, j as f32, -7.),
                deck.iso(-0.76, j as f32, -7.),
                0.5,
                1.3,
                Ink::Primary,
            );
        }
    });
}
