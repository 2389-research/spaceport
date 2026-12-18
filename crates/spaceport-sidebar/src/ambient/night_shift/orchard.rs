//! Orchard: a trellised fruit tree carrying one graft for each agent the fleet
//! lists.
//!
//! The crown and the taproot share an S-shaped stem, so the tree bends as one
//! plant and the leaves inherit the bough's movement. Working grafts unfurl
//! leaves, a blocked one carries a split bud and a completed one blooms. A wider
//! room supports several trunks and a taller one exposes the roots and the upper
//! boughs.

use super::super::draw::{G, Ink, Part};
use super::super::stage::{self, TAU, sample};
use super::bench::{Arc, Bench};
use super::support::{SIDES, Slice, closed, count, ink, mark, peak, slice};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The trunks a wide room supports, and the branch levels a tall one exposes:
/// beyond these the tree is drawn finer rather than taller.
const TRUNKS: f32 = 8.;
const LEVELS: f32 = 18.;

/// The full fleet a tree's grafts are measured against, so a fuller tree grows
/// more grafts to a bough rather than dropping any.
const FULL: f32 = 40.;

/// One tree of the orchard: where it stands, how far its boughs reach, and the
/// crown and soil it is drawn between.
struct Tree {
    /// Its trunk's centre line across the bench.
    x: f32,
    /// How far its boughs reach.
    r: f32,
    /// The soil line, down the bench.
    soil: f32,
    /// The crown's height above the soil.
    h: f32,
    /// The boughs the tree carries, both sides counted.
    total: f32,
    /// How many grafts each bough carries.
    per: f32,
    /// The marks its own agents are drawn as.
    c: Slice,
}

impl Tree {
    /// The stem at `u` of the way from the roots to the crown: one S-shaped line
    /// for the crown and the taproot alike, so the whole plant bends together.
    fn stem(&self, b: &Bench, u: f32) -> (f32, f32) {
        (
            self.x
                + self.r * (0.13 * (u * 8. - 0.56).sin() + 0.048 * u * b.q.sin() * (0.22 + b.load)),
            self.soil - u * self.h,
        )
    }
}

/// One bough of a tree: the line its grafts hang from, how far it reaches, which
/// way it leans, and how much the fleet's sway bends it.
struct Bough<'a> {
    /// The bough's own line, at `f` of the way along it.
    line: &'a dyn Fn(f32) -> (f32, f32),
    /// Which side of the trunk it grows from.
    side: f32,
    /// How far it reaches from the trunk.
    reach: f32,
    /// How far the fleet's own sway bends it, in 0..1.
    bend: f32,
    /// The bough's place in the tree, which its grafts' places are salted with.
    j: usize,
}

pub(super) fn plot(b: &Bench, g: &mut G) {
    let (x_max, y_max) = (b.x, b.y);
    let trunks = count(x_max / 104. + 0.26, 1., TRUNKS);
    let h = y_max * 1.5;
    let total = count(h / 28., 5., LEVELS) * 2.;
    let per = (FULL / trunks / total).ceil();
    for t in 0..trunks as usize {
        let tree = Tree {
            x: -x_max + (t as f32 + 0.5) * 2. * x_max / trunks,
            r: (x_max / trunks - 5.).min(104.),
            soil: y_max * 0.64,
            h,
            total,
            per,
            c: slice(b.c, t, trunks as usize),
        };
        plant(b, g, &tree);
        canopy(b, g, &tree);
        drift(b, g, &tree, y_max);
    }
}

/// A tree's own body: its bark, the taproot behind it, the fibres that spread
/// into the soil and the ground line it stands on.
fn plant(b: &Bench, g: &mut G, tree: &Tree) {
    let bark = sample(30, |u, _| {
        let (l, h) = tree.stem(b, u);
        (l - 6. * (1. - u) - 0.6, h)
    });
    let back = sample(30, |v, _| {
        let (l, h) = tree.stem(b, 1. - v);
        (l + 6. * v + 0.6, h)
    });
    let mut barked = bark.clone();
    barked.extend(back.iter().copied());
    b.fill(g, &barked, 0.2, Ink::Primary);
    b.path(g, &bark, 0.53, 1.5, Ink::Primary);
    b.path(g, &back, 0.48, 1.2, Ink::Primary);
    let toe = tree.stem(b, 0.).0;
    for j in 0..11 {
        let a = (j as f32 - 5.) / 5.;
        let fibre = sample(12, |u, _| {
            (
                toe + a * tree.r * 0.86 * u.sqrt() + 3. * (u * 7. + j as f32).sin() * u,
                tree.soil + u * (b.y - tree.soil - 5.) * (0.4 + 0.6 * (1. - a.abs())),
            )
        });
        b.path(g, &fibre, 0.25, 1.16, Ink::Primary);
        b.dot(g, fibre[12], 2.35, 0.48, Ink::Muted);
    }
    for s in SIDES {
        b.path(
            g,
            &[
                (tree.x + s * tree.r * 0.85, tree.soil - 5.),
                (tree.x + s * tree.r * 0.65, tree.soil + 7.),
                (tree.x + s * tree.r * 0.23, tree.soil + 13.),
                (tree.x, tree.soil + 13.),
            ],
            0.45,
            1.23,
            Ink::Muted,
        );
    }
    g.part(Part::Plate, |g| {
        b.line(
            g,
            (tree.x - tree.r * 0.88, tree.soil - 5.),
            (tree.x + tree.r * 0.88, tree.soil - 5.),
            0.5,
            1.4,
            Ink::Muted,
        );
    });
}

/// The boughs, their leaves and the grafts that carry the tree's own agents.
fn canopy(b: &Bench, g: &mut G, tree: &Tree) {
    for j in 0..tree.total as usize {
        let side = if j % 2 == 1 { 1. } else { -1. };
        let u = 0.1 + 0.79 * (j as f32 / tree.total);
        let (cx, cy) = tree.stem(b, u);
        let bend = (b.q + j as f32 * 0.7).sin() * (0.18 + 0.82 * b.load);
        let reach = tree.r * (0.76 + 0.12 * (13. * u + j as f32).sin() - u * u * 0.31);
        let rise = (tree.h * 0.148).min(64.);
        let line = |f: f32| {
            (
                cx + side * reach * f,
                cy - rise * (0.58 * f + 0.29 * (PI * f).sin() + 0.12 * f * bend),
            )
        };
        b.path(g, &sample(12, |f, _| line(f)), 0.48, 1.65, Ink::Primary);
        foliole(b, g, (side, bend), (j, &line));
        let bough = Bough {
            line: &line,
            side,
            reach,
            bend,
            j,
        };
        for z in 0..tree.per as usize {
            graft(b, g, tree, &bough, z);
        }
    }
}

/// The five leaves a bough carries of its own, which is what makes it a bough
/// rather than a wire: each drawn from its own place along the bough.
fn foliole(
    b: &Bench,
    g: &mut G,
    (side, bend): (f32, f32),
    (j, line): (usize, &impl Fn(f32) -> (f32, f32)),
) {
    for f in 0..5 {
        let (a, d) = line(0.16 + f as f32 * 0.177);
        let dir = if f % 2 != 0 { 1. } else { -1. };
        let span = (6. + 7. * stage::hash(j as i32, f)) * (1. + (b.y / 620.).min(0.7));
        let tip = (a + side * span, d + dir * span * (0.85 + 0.18 * bend));
        let frond = [
            (a, d),
            (a + side * span * 0.55, d + dir * span * 0.11),
            tip,
            (a + side * span * 0.22, d + dir * span * 0.63),
        ];
        b.fill(g, &frond, 0.13, Ink::Primary);
        b.path(g, &closed(&frond), 0.32, 0.93, Ink::Primary);
        b.line(g, (a, d), tip, 0.33, 0.72, Ink::Primary);
    }
}

/// One graft hanging from a bough: the twig it hangs by and the leaf its agent
/// unfurls, which is a split bud when blocked and a bloom when done.
fn graft(b: &Bench, g: &mut G, tree: &Tree, bough: &Bough, z: usize) {
    let (j, side) = (bough.j, bough.side);
    let id = j as f32 + z as f32 * tree.total;
    let last = tree.total * tree.per - 1.;
    let place = ((id * last + (tree.total * 0.64).floor()) % (tree.total * tree.per)) as usize;
    let k = tree.c.get(place);
    let (ux, uy) = (bough.line)((z as f32 + 0.77) / tree.per);
    let dx = side * (3. + 3. * (j as f32 + z as f32).sin());
    let dy = if z % 2 == 1 { 1. } else { -1. } * (6. + 3. * stage::hash(z as i32, j as i32));
    b.line(g, (ux, uy), (ux + dx, uy + dy), 0.47, 1.03, Ink::Primary);
    let (l, h) = (ux + dx, uy + dy);
    let Some(status) = k else {
        b.dot(g, (l, h), 2.3, 0.34, Ink::Primary);
        return;
    };
    let r = (bough.reach / tree.per * 0.44).min(9.5);
    let angle = -1.12 + 0.17 * bough.bend;
    match status {
        AgentStatus::Working | AgentStatus::Idle => {
            leaf(b, g, (l, h), (angle, r * 1.45), status);
            if status == AgentStatus::Working {
                leaf(
                    b,
                    g,
                    (l, h),
                    (angle + 1.55 + 0.21 * (3. * b.q + j as f32).sin(), r * 1.36),
                    status,
                );
            }
        }
        AgentStatus::Done => {
            for p in 0..5 {
                leaf(b, g, (l, h), (angle + p as f32 * TAU / 5., r), status);
            }
        }
        _ => {}
    }
    if status == AgentStatus::Working {
        b.light(g, (l, h), 4.5, 0.52, ink(status));
    }
    if status == AgentStatus::Blocked {
        b.arc(g, (l, h), r * 0.86, 0.55, 1.15, ink(status), Arc::ring(12));
    }
    mark(b, g, (l, h), r * 0.41, status, 1.);
}

/// One leaf of a graft, `v` units out from the twig at `ang`.
fn leaf(b: &Bench, g: &mut G, (l, h): (f32, f32), (ang, v): (f32, f32), status: AgentStatus) {
    let (sin, cos) = ang.sin_cos();
    let at = |d: f32, e: f32| (l + v * (d * cos - e * sin), h + v * (d * sin + e * cos));
    let shape = [
        at(0., 0.),
        at(0.36, -0.24),
        at(0.72, -0.22),
        at(1., 0.),
        at(0.64, 0.29),
        at(0.28, 0.2),
    ];
    let tint = ink(status);
    b.fill(g, &shape, 0.17, tint);
    b.path(g, &closed(&shape), 0.51, 0.96, tint);
}

/// The pollen drifting through the orchard on the loop, thickest where the fleet
/// is busiest.
fn drift(b: &Bench, g: &mut G, tree: &Tree, y_max: f32) {
    for j in 0..28 {
        let u = j as f32 * TAU / 28. + b.q;
        b.dot(
            g,
            (
                tree.x + tree.r * (4. * j as f32).sin() + 5. * (b.q + j as f32).cos(),
                y_max * 0.74 * u.sin(),
            ),
            1.9,
            (0.12 + 0.32 * b.load) * peak(j as f64 - f64::from(b.q)),
            Ink::Muted,
        );
    }
}
