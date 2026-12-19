//! Dispatch: a continuous fanfold of pressure-printed receipts, one embossed
//! mark for each assignment the fleet lists.
//!
//! Each mark is a glyph of the studies' own script, struck in the agent's status
//! ink; a working job gets an underscore and a blocked one a double strike in the
//! margin. The printhead runs further down the paper as the load rises, and a
//! wider desk unfolds additional sheets, each with its own folds and seals.

use super::super::draw::{G, Ink, Part, RUNE_POINTS, RUNE_STROKES};
use super::bench::{Arc, Bench};
use super::support::{SIDES, Slice, closed, count, ink, mark, marks, peak, polygon};
use spaceport_client::protocol::AgentStatus;

/// The sheets a desk is given, and the folds down each sheet: beyond these the
/// paper is finer rather than longer.
const SHEETS: f32 = 8.;
const FOLDS: f32 = 11.;

/// The marks one fold carries across its width: the handoff's seven glyphs to a
/// row.
const ROW: usize = 7;

/// The full fleet a fold's rows are measured against, so a busier manifest
/// prints smaller rather than running off the paper.
const FULL: f32 = 40.;

/// The height of paper a fold crosses before it carries a seal.
const SEALED: f32 = 88.;

pub(super) fn plot(b: &Bench, g: &mut G) {
    let columns = count(2. * b.x / 193. + 0.28, 1., SHEETS);
    let width = 2. * b.x / columns;
    let folds = count(b.y / 46. + 0.8, 2., FOLDS);
    let rows = ((FULL / columns / folds / ROW as f32).ceil() as usize).max(1);
    for m in 0..columns as usize {
        sheet(b, g, m, (columns, folds, rows), width);
    }
}

/// One sheet of the manifest: its column's place across the panel, the paper's
/// width and the folds down it.
struct Sheet {
    /// The sheet's place in the desk, which its glyphs' keys are salted with.
    m: usize,
    /// The paper's centre line across the bench.
    x: f32,
    /// The paper's width.
    w: f32,
    /// The height of one fold.
    hh: f32,
    /// How many folds the paper has.
    folds: f32,
    /// How many rows of glyphs one fold carries.
    rows: usize,
    /// The panel's half height in bench units.
    y_max: f32,
}

impl Sheet {
    /// The paper's leading edge at `t` folds down the sheet: its fold line,
    /// which the fleet's own sway carries off true.
    fn fold(&self, b: &Bench, t: f32) -> (f32, f32) {
        (
            self.x + (-1f32).powi(t as i32) * 0.074 * self.w + b.load * 3. * (2. * b.q + t).sin(),
            (self.y_max - 23.) * (2. * t / self.folds - 1.) + b.load * 3. * (t + b.q).cos(),
        )
    }
}

/// One sheet of the manifest: its margin rules and ticks, its folds, the rolls at
/// each end and the printhead travelling down it.
fn sheet(b: &Bench, g: &mut G, m: usize, (columns, folds, rows): (f32, f32, usize), width: f32) {
    let sheet = Sheet {
        m,
        x: -b.x + width * (m as f32 + 0.5),
        w: (width * 0.73).min(168.),
        hh: (2. * b.y - 46.) / folds,
        folds,
        rows,
        y_max: b.y,
    };
    let roll = super::support::slice(b.c, m, columns as usize);
    for s in SIDES {
        margin(b, g, &sheet, s);
    }
    for j in 0..folds as usize {
        folded(b, g, &sheet, j, &roll);
    }
    for t in [0., folds] {
        let (u, v) = sheet.fold(b, t);
        b.line(
            g,
            (u - sheet.w * 0.53, v + 5.),
            (u + sheet.w * 0.53, v - 5.),
            0.54,
            2.15,
            Ink::Muted,
        );
        for j in -5..=5 {
            b.dot(
                g,
                (u + j as f32 * 0.086 * sheet.w, v - j as f32 * 0.85),
                2.4,
                0.5,
                Ink::Primary,
            );
        }
    }
    head(b, g, &sheet);
}

/// The rules and the tick strip down one margin of a sheet.
fn margin(b: &Bench, g: &mut G, sheet: &Sheet, s: f32) {
    let (x, w, y_max) = (sheet.x, sheet.w, sheet.y_max);
    g.part(Part::Hud, |g| {
        b.line(
            g,
            (x + s * w * 0.625, -y_max + 13.),
            (x + s * w * 0.625, y_max - 13.),
            0.38,
            0.95,
            Ink::Primary,
        );
    });
    g.part(Part::Hud, |g| {
        for j in 0..((y_max / 6.).floor().min(55.)) as usize {
            b.rect(
                g,
                (x + s * w * 0.625 - 1., 12. * j as f32 - y_max + 13.),
                (3., if j % 4 != 0 { 2. } else { 5. }),
                0.24 + 0.19 * peak(j as f64 * 0.54 - 2. * f64::from(b.q)),
                Ink::Muted,
            );
        }
    });
}

/// One fold: its paper, its dots, its glyphs, its tally and ticks, and the seal a
/// tall fold carries.
fn folded(b: &Bench, g: &mut G, sheet: &Sheet, j: usize, roll: &Slice) {
    let (u, v) = sheet.fold(b, j as f32);
    let (a, c) = sheet.fold(b, j as f32 + 1.);
    let xy = |i: f32, t: f32| (u + (a - u) * t + i * sheet.w, v + (c - v) * t - i * 9.);
    let paper = [xy(-0.5, 0.), xy(0.5, 0.), xy(0.5, 1.), xy(-0.5, 1.)];
    b.fill(
        g,
        &paper,
        if j.is_multiple_of(2) { 0.145 } else { 0.06 },
        Ink::Primary,
    );
    b.path(g, &closed(&paper), 0.47, 1.1, Ink::Primary);
    g.part(Part::Hud, |g| {
        for k in 0..ROW {
            for s in SIDES {
                b.dot(
                    g,
                    xy(0.46 * s, (k as f32 + 0.5) / ROW as f32),
                    2.,
                    0.32,
                    Ink::Primary,
                );
            }
        }
    });
    let batch = marks(roll.slots(), j, sheet.folds as usize);
    let rows = sheet.rows;
    let size = ((sheet.hh - 8.) / rows as f32 * 0.33)
        .min(7.6)
        .min(sheet.w * 0.04);
    for l in 0..rows {
        let t = (l as f32 + 0.5) / rows as f32;
        g.part(Part::Hud, |g| {
            b.line(
                g,
                xy(-0.415, t + 0.32 / rows as f32),
                xy(0.416, t + 0.32 / rows as f32),
                0.23,
                0.77,
                Ink::Primary,
            );
        });
        for k in 0..ROW {
            glyph(b, g, sheet, (l * ROW + k, j), (size, t, k), &batch, &xy);
        }
    }
    ledger(b, g, j, sheet.hh, &xy);
    if c - v > SEALED {
        g.part(Part::Hud, |g| seal(b, g, xy(0.26, 0.78)));
    }
    if batch.blocked() > 0 {
        let (sx, sy) = xy(-0.446, 0.5);
        b.line(
            g,
            (sx - 7., sy - 10.),
            (sx - 7., sy + 10.),
            0.6,
            2.,
            Ink::Blocked,
        );
        b.line(
            g,
            (sx - 3., sy - 10.),
            (sx - 3., sy + 10.),
            0.6,
            2.,
            Ink::Blocked,
        );
    }
}

/// One mark of the manifest: the glyph its place in the queue and the sheet it is
/// printed on pick, or a speck where the fold holds no assignment.
fn glyph(
    b: &Bench,
    g: &mut G,
    sheet: &Sheet,
    (index, j): (usize, usize),
    (size, t, k): (f32, f32, usize),
    batch: &Slice,
    xy: &impl Fn(f32, f32) -> (f32, f32),
) {
    let (cx, cy) = xy((k as f32 - 3.) * 0.114, t);
    let Some(status) = batch.get(index) else {
        b.dot(g, (cx, cy), 1.68, 0.27, Ink::Primary);
        return;
    };
    let key = RUNE_STROKES[(index * ROW + j * 4 + sheet.m) % 12];
    let rune: Vec<(f32, f32)> = key
        .iter()
        .map(|&i| {
            let [px, py] = RUNE_POINTS[i];
            (cx + size * px, cy + size * py)
        })
        .collect();
    b.path(g, &rune, 0.4, 2.2, Ink::Primary);
    b.path(g, &rune, 0.6, 1.41, ink(status));
    if status == AgentStatus::Working {
        b.line(
            g,
            (cx - size * 0.7, cy + size * 1.1),
            (cx + size * 0.7, cy + size * 1.1),
            0.59 * b.load,
            1.48,
            Ink::Muted,
        );
    }
    mark(b, g, (cx, cy + size * 1.54), 1.87, status, 1.);
}

/// The running tally and the rows of ticks a fold carries down its left side.
fn ledger(b: &Bench, g: &mut G, j: usize, hh: f32, xy: &impl Fn(f32, f32) -> (f32, f32)) {
    g.part(Part::Hud, |g| {
        for k in 0..((hh / 29.).floor().min(4.)) as usize {
            let y = 0.065 + 0.057 * k as f32;
            let long = 4 + (j * 3 + k * 7) % 9;
            for p in 0..long {
                let p = p as f32;
                b.line(
                    g,
                    xy(-0.4 + p * 0.042, y),
                    xy(-0.372 + p * 0.042, y),
                    0.31,
                    1.36,
                    Ink::Primary,
                );
            }
        }
    });
    g.part(Part::Hud, |g| {
        for k in 0..9 {
            let k = k as f32;
            b.line(
                g,
                xy(0.17 + k * 0.027, 0.065),
                xy(0.17 + k * 0.027, 0.109 + 0.03 * ((k as usize) % 3) as f32),
                0.46,
                1.37,
                Ink::Muted,
            );
        }
    });
    g.part(Part::Hud, |g| {
        for k in 0..3 {
            let k = k as f32;
            b.line(
                g,
                xy(-0.39 + k * 0.05, 0.89),
                xy(-0.36 + k * 0.05, 0.89),
                0.46,
                1.5,
                Ink::Muted,
            );
        }
    });
}

/// The embossed seal a tall fold carries: its ring, its five-point star and the
/// postmark struck across it.
fn seal(b: &Bench, g: &mut G, at: (f32, f32)) {
    let (stx, sty) = at;
    b.arc(g, (stx, sty), 12., 0.34, 1.36, Ink::Muted, Arc::ring(24));
    b.path(g, &polygon((stx, sty), 8., 5, 0.12), 0.42, 0.91, Ink::Muted);
    for m in -1..2 {
        let m = m as f32;
        b.line(
            g,
            (stx - 16., sty + m * 4. + 4.),
            (stx + 18., sty + m * 4. - 4.),
            0.31,
            0.86,
            Ink::Muted,
        );
    }
}

/// The printhead riding down the sheet's right edge, further at a higher load.
fn head(b: &Bench, g: &mut G, sheet: &Sheet) {
    let (x, w, y_max) = (sheet.x, sheet.w, sheet.y_max);
    let yy = (y_max - 29.) * b.sway(sheet.m as f32, 2);
    let at = x + w * 0.51;
    b.rect(g, (at - 5., yy - 14.), (10., 28.), 0.17, Ink::Muted);
    let arm = [
        (at + 6., yy - 11.),
        (at - 7., yy - 11.),
        (at - 14., yy),
        (at - 7., yy + 11.),
        (at + 6., yy + 11.),
    ];
    b.path(g, &arm, 0.56, 1.34, Ink::Muted);
    b.light(g, (at - 8., yy), 6., 0.58, Ink::Muted);
}
