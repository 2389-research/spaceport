//! Sprite Rider: the skyline whose windows are its world columns', the wrap of
//! the leading column's id, the two treatments' frames, the decoded sprite's
//! square cells, and §03's three Checks as named tests.

use super::*;
use crate::about::model::Receipts;
use crate::about::render::glyphs;
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::palette::Ink;
use crate::about::render::sprite;
use crate::about::render::vector::{self, Pos};
use crate::about::session::Palette;
use std::collections::BTreeMap;

/// The reader's tint. Sprite Rider is drawn in Full color, which resolves its
/// inks without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// The instants the Checks sample: more than one bar of the scene's own tempo,
/// so every gallery of the skyline has moved and a flight has crossed the frame.
const INSTANTS: [f32; 5] = [0., 0.4, 1.25, 2., 3.1];

/// How far the name's knockout pass reaches around a stroke, in lattice steps.
const KNOCKOUT: f32 = 2.15;

/// The inks the scene is drawn in.
fn inks(mode: Palette, pixel: bool) -> Ink {
    Ink::resolve(sprite::RENDERER, mode, false, pixel, TINT)
}

/// A Vector frame of the scene alone at `t`, on the ground the stage clears it
/// to. The edge scales and the score strips the frame wears are drawn outside
/// everything these checks measure.
fn vector(t: f32, lettering: bool) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    sprite::draw_vector(&mut surface, &inks, t, lettering, &Receipts::default());
    surface
}

/// A Pixel frame of the scene at `t`, plate and all.
fn pixel(t: f32) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    sprite::draw_pixel(
        &mut surface,
        &inks,
        t,
        true,
        &mut plate,
        &Receipts::default(),
    );
    surface
}

/// One building as these Checks read it: the row it belongs to, the roof it rises
/// to, and the windows it lights as offsets from its own left edge.
type Building = (usize, f32, Vec<(i32, i32)>);

/// Every building the skyline draws at `t`, by the world column it stands at.
fn skyline(t: f32) -> BTreeMap<i32, Building> {
    let mut seen = BTreeMap::new();
    for layer in 0..3 {
        for index in sprite::COLUMNS {
            let Some(tower) = sprite::tower(layer, index, t) else {
                continue;
            };
            // Each cell as an offset from the building's own left edge: the
            // subtraction is rounded because the two addends are fractional.
            let cells = sprite::windows(tower)
                .map(|at| ((at.x - tower.left).round() as i32, at.y as i32))
                .collect();
            seen.insert(tower.column, (layer, tower.roof, cells));
        }
    }
    seen
}

/// §03's Check: the skyline scrolls without a building changing its windows
/// mid-screen. A building's roof and its lit windows are its world column's, so
/// a column keeps one shape and one pattern however long it stays on the frame
/// and however far it has scrolled.
#[test]
fn the_skyline_scrolls_without_its_windows_changing() {
    // The three rows move at 6, 19 and 32 units a second, and each covers less
    // than one building a second: at every instant a gallery of columns is
    // drawn, and the pan between two instants is a fraction of a width.
    let mut moved = 0;
    let mut seen: BTreeMap<i32, Building> = BTreeMap::new();
    for t in INSTANTS {
        for (column, (layer, roof, cells)) in skyline(t) {
            // The roof is the column's: `336 + 17k − rnd(id)·63`, where the row's
            // own offset is folded into the id.
            let independent = 336. + 17. * layer as f32 - math::sample(column as u32) * 63.;
            assert!(
                (roof - independent).abs() < 1e-3,
                "column {column} stands at {roof}, not {independent}"
            );
            if let Some((was, then, pattern)) = seen.get(&column) {
                assert_eq!(*was, layer, "column {column} moved to another row");
                assert_eq!(*then, roof, "column {column} changed its roof");
                assert_eq!(*pattern, cells, "column {column} changed its windows");
                moved += 1;
            }
            seen.insert(column, (layer, roof, cells));
        }
    }
    assert!(moved > 60, "only {moved} columns crossed the frame twice");

    // Every window cell is one the column's own scatter lights, read afresh.
    for (column, (_, _, cells)) in &seen {
        for (across, down) in cells {
            assert!(
                math::sample(
                    column
                        .wrapping_mul(33)
                        .wrapping_add(*down)
                        .wrapping_add(*across) as u32
                ) > 0.5,
                "column {column} drew a window its scatter does not light"
            );
        }
    }

    // And the pan is fractional: between two instants a column slides by part of
    // a width rather than jumping a whole one, which is what makes the scroll
    // smooth instead of stepped.
    let mut samples = Vec::new();
    for t in [0., 0.4] {
        for index in sprite::COLUMNS {
            if let Some(tower) = sprite::tower(0, index, t) {
                samples.push((tower.column, tower.left));
            }
        }
    }
    let mut slid = 0;
    for (column, left) in &samples {
        for (other, was) in &samples {
            let width = sprite::width(0);
            if column != other || left == was {
                continue;
            }
            let step = (left - was).abs();
            assert!(step > 0. && step < width, "column {column} jumped {step}");
            slid += 1;
        }
    }
    assert!(
        slid > 30,
        "only {slid} columns slid between the two instants"
    );
}

/// One Check's own arithmetic: the leading column of the skyline, whose id has
/// wrapped. The kit walks its columns from -1, and the column before the first
/// stands at an id of -1 — which its unsigned scatter wraps to the largest key
/// there is. The column is drawn, not skipped: only an off-frame edge skips it.
#[test]
fn the_leading_column_wraps_its_id() {
    // At rest the first row's leading column stands 21 units in from the left
    // edge, with an id of -1 and the roof that id scatters to.
    let Some(leading) = sprite::tower(0, -1, 0.) else {
        panic!("the leading column is on the frame");
    };
    assert_eq!(leading.column, -1);
    assert_eq!(leading.width, sprite::width(0));
    assert_eq!(leading.left, 38. - leading.width);
    assert!(leading.left > 0.);
    assert_eq!(
        leading.roof,
        336. - math::sample(u32::MAX) * 63.,
        "the id every u32 wraps to"
    );

    // The column after it is still on the frame, and the one beyond is not: the
    // kit's guard is the edge, not the sign of the id.
    assert!(sprite::tower(0, -2, 0.).is_some());
    assert!(sprite::tower(0, -3, 0.).is_none());

    // A window of that column is read through the same wrapped key, and the walk
    // over the columns keeps it: the leading building draws windows like any
    // other.
    let windows: Vec<_> = sprite::windows(leading).collect();
    assert!(!windows.is_empty(), "the leading column lights no window");

    // The Pixel skyline's leading column is the other way round: its rows scroll
    // in whole pixels, so a column can stand at a negative x — off the left edge
    // and still drawn, clipped by the raster — with its id a whole column.
    let mut found = false;
    for step in 0..64 {
        let t = step as f32 / 16.;
        let leading = sprite::wall(0, 0, t);
        if leading.left >= 0 {
            continue;
        }
        found = true;
        assert!(leading.left > -leading.width);
        // The row's scroll is held in whole pixels, so the column it has scrolled
        // to is that whole number over a building's width.
        assert_eq!(
            leading.column,
            (t * 10.) as i32 as u32 / leading.width as u32,
            "the whole-number column the row has scrolled to"
        );
        assert_eq!(
            leading.roof,
            (162. - math::sample(leading.column) * 75.) as i32
        );
    }
    assert!(found, "no instant put the leading Pixel column off frame");
}

/// §03's Check: the wing tips and the title do not detach on a resize. Every part
/// of the courier — both halves, the registration circle, the docking sight and
/// the name — is measured from one origin in the scene's own 800 × 450 units, and
/// the whole of it stays inside that frame at every instant, so a stage of any
/// size resamples one shape rather than cutting pieces out of it.
#[test]
fn the_wing_tips_and_the_title_do_not_detach() {
    for t in INSTANTS {
        let ship = sprite::ship(t);
        // The origin is the crossing of the two halves: the outline's nose and
        // tail sit on the centre line, so both halves share them exactly.
        assert!(ship.x > 0. && ship.x < 800. && ship.y > 0. && ship.y < 450.);

        // The nose flare, the wing tips and the exhaust's tail, from the kit's
        // own numbers, all inside the frame.
        let nose = ship.x + 143. + 8. + 2.;
        let tail = ship.x - 116. - 3. * 16.;
        let wing = ship.y + 99.;
        let low = ship.y - 99.;
        assert!(nose < 800., "the nose reaches {nose} at {t}");
        assert!(tail > 0., "the exhaust reaches {tail} at {t}");
        assert!(wing < 450. && low > 0., "a wing tip reaches {wing} at {t}");

        // The title is on that same origin: `type(235, y, 1.54, 1)`, where `y`
        // is the courier's own centre line. Its lattice's own box, read from the
        // kit's contours, moves with the ship and never leaves the frame.
        let title = glyphs::Lettering {
            origin: Pos {
                x: sprite::NAME.origin.x,
                y: ship.y,
            },
            ..sprite::NAME
        };
        let (mut top, mut bottom, mut left, mut right) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for contour in glyphs::contours() {
            for run in &contour.runs {
                for point in run {
                    let at = glyphs::at(title, contour.line, *point, 0.);
                    top = top.min(at.y);
                    bottom = bottom.max(at.y);
                    left = left.min(at.x);
                    right = right.max(at.x);
                }
            }
        }
        assert!(left > 0. && right < 800., "the title spans {left}..{right}");
        assert!(top > 0. && bottom < 450., "the title spans {top}..{bottom}");
        // The box is rigid to the courier: its middle is a fixed step below the
        // ship's own line, whatever the instant.
        let middle = (top + bottom) / 2.;
        assert!(
            (middle - (ship.y - 0.9)).abs() < 2.,
            "the title's middle {middle} is not on the courier at {ship:?}"
        );

        // And the drawing puts it there: hiding the lettering changes the frame
        // only inside the title's own box, on both sides of the lattice.
        let with = vector(t, true);
        let without = vector(t, false);
        // The knockout dot spreads half a sample past its radius, and a sample is
        // half a scene unit.
        let reach = KNOCKOUT * sprite::NAME.scale + 0.25;
        let mut differing = 0;
        for (index, (shown, hidden)) in with.pixels().iter().zip(without.pixels()).enumerate() {
            if shown == hidden {
                continue;
            }
            differing += 1;
            let at = Pos {
                x: (index % vector::WIDTH) as f32 / 2.,
                y: (index / vector::WIDTH) as f32 / 2.,
            };
            assert!(
                at.x > left - reach && at.x < right + reach,
                "the lettering reaches {at:?}"
            );
            assert!(
                at.y > top - reach && at.y < bottom + reach,
                "the lettering reaches {at:?}"
            );
        }
        assert!(differing > 4_000, "the name draws {differing} samples");
    }
}

/// §03's Check: Pixel sprite edges stay square. The kit's 15 rows are decoded
/// into runs of palette indices once, and a run is laid down as one rectangle
/// three pixels to a cell — so every cell is a 3 × 3 block of one ink, and no
/// block straddles a cell boundary.
#[test]
fn the_pixel_sprite_edges_stay_square() {
    // The decode is the kit's own rows: walking the runs back into a grid
    // reproduces every cell, spaces and all.
    for (row, runs) in sprite::sprite().iter().enumerate() {
        let mut cells = String::new();
        for run in runs {
            cells.push_str(&" ".repeat(run.gap));
            let digit = char::from(b'0' + run.ink as u8);
            cells.push_str(&digit.to_string().repeat(run.span));
        }
        assert_eq!(
            cells,
            sprite::PLANE[row].trim_end(),
            "row {row} decoded to {cells:?}"
        );
        assert!(runs.iter().all(|run| run.ink < sprite::PLANE_INK.len()));
    }

    // Drawn alone, on the ground, every cell is a square of one ink.
    let at = (240, 135);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, [0, 0, 0, 0xff]);
    sprite::plane(&mut surface, at);
    let mut blocks = 0;
    for (row, runs) in sprite::sprite().iter().enumerate() {
        let mut cell = 0;
        for run in runs {
            cell += run.gap;
            for span in 0..run.span {
                let x = at.0 - 53 + 3 * (cell + span) as i32;
                let y = at.1 - 11 + 3 * row as i32;
                for down in 0..3 {
                    for across in 0..3 {
                        let pixel = surface.pixels()
                            [(y + down) as usize * pixel::WIDTH + (x + across) as usize];
                        assert_eq!(
                            pixel,
                            sprite::PLANE_INK[run.ink],
                            "cell ({row}, {}) is not square at ({x}, {y})",
                            cell + span
                        );
                    }
                }
                blocks += 1;
            }
            cell += run.span;
        }
    }
    assert!(blocks > 150, "the sprite covers {blocks} cells");

    // The sprite is a whole number of cells tall and starts and ends on cell
    // boundaries: nothing bleeds a pixel past its own row.
    let ink = sprite::PLANE_INK[2];
    let top = at.1 - 11;
    assert!(
        !surface.pixels()[(top - 1) as usize * pixel::WIDTH..]
            .iter()
            .take(pixel::WIDTH)
            .any(|pixel| *pixel == ink)
    );
    let bottom = at.1 - 11 + 3 * 15;
    assert!(
        !surface.pixels()[(bottom + 1) as usize * pixel::WIDTH..]
            .iter()
            .take(pixel::WIDTH)
            .any(|pixel| *pixel == ink)
    );
}

/// Both treatments draw the scene: the Vector skyline and courier leave the
/// ground, and the Pixel frame is the recloured picture the plate sits in — one
/// still of each is nothing like the ground it starts on.
#[test]
fn both_treatments_draw_the_scene() {
    let ground = inks(Palette::FullColor, false).ground;
    let lit = vector(2., true)
        .pixels()
        .iter()
        .filter(|at| **at != ground)
        .count();
    assert!(lit > 60_000, "the Vector frame painted {lit} samples");

    let ground = inks(Palette::FullColor, true).ground;
    let coloured: std::collections::BTreeSet<Rgba> = pixel(2.)
        .pixels()
        .iter()
        .copied()
        .filter(|at| *at != ground)
        .collect();
    assert!(
        coloured.len() > 200,
        "the Pixel frame uses {} inks",
        coloured.len()
    );

    // The name is the kit's own: the disc face, slanted, and hiding it leaves the
    // courier and the skyline alone.
    assert_eq!(sprite::NAME.face, glyphs::Face::Disc);
    assert_eq!(sprite::NAME.style, glyphs::Style::Slant);
    assert_eq!(sprite::NAME.scale, 1.54);
}

/// The residue a committed switch out of Deep Packet leaves on Sprite Rider, read
/// through the model at `t` so the marks are where the model put them.
fn traffic(t: f32) -> Receipts {
    let tips: Vec<crate::about::model::Sample> = (0..16)
        .map(|index| crate::about::model::Sample {
            channel: index as u8 % 4,
            feature: index as u32,
            point: crate::about::model::Point {
                x: 0.08 + 0.055 * index as f32,
                y: 0.06 + 0.055 * index as f32,
            },
            tangent: 0.3 * index as f32,
        })
        .collect();
    let mut model = crate::about::model::Model::new(
        crate::about::model::Mode::Generative(crate::about::model::Seed::fixed(0x2389)),
        false,
    );
    model.advance(0.5);
    model.present(&tips);
    model.leave(crate::about::Scene::DeepPacket);
    model.advance(f64::from(t));
    model.receipts(crate::about::Scene::SpriteRider, t)
}

/// A Vector frame at `t` carrying `receipts`.
fn vector_with(t: f32, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    sprite::draw_vector(&mut surface, &inks, t, lettering, receipts);
    surface
}

/// A Pixel frame at `t` carrying `receipts`.
fn pixel_with(t: f32, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    sprite::draw_pixel(&mut surface, &inks, t, lettering, &mut plate, receipts);
    surface
}

/// The distant traffic is drawn in the sky band and nowhere else: every sample the
/// residue changes is at or above the skyline's own floor, so no mark lands on a
/// building or the floor. The courier and the name are kept over the marks by the
/// drawing order, which `render/tests/residue.rs::the_name_is_drawn_over_the_marks`
/// and the skyline's own `both_treatments_draw_the_scene` frame hold.
#[test]
fn the_traffic_flies_only_in_the_sky_above_the_skyline() {
    let t = 1.2;
    let receipts = traffic(t);
    let bare = vector(t, true);
    let marked = vector_with(t, true, &receipts);
    let reach = 8.;
    let mut changed = 0;
    for row in 0..vector::HEIGHT {
        for column in 0..vector::WIDTH {
            let index = row * vector::WIDTH + column;
            if bare.pixels()[index] == marked.pixels()[index] {
                continue;
            }
            changed += 1;
            let y = row as f32 * vector::UNITS_HEIGHT / vector::HEIGHT as f32;
            assert!(
                y <= sprite::SKY_FLOOR + reach,
                "a mark changed ({}, {y}), below the sky",
                column as f32 * vector::UNITS_WIDTH / vector::WIDTH as f32
            );
        }
    }
    assert!(changed > 0, "the scene drew no traffic at all");
}

/// The Pixel traffic lives in the dusk band too: every cell the residue changed is
/// above the walls, and the walls cover the rest of the plate.
#[test]
fn the_pixel_traffic_stays_in_the_dusk_band() {
    let t = 1.2;
    let receipts = traffic(t);
    let bare = pixel_with(t, true, &Receipts::default());
    let marked = pixel_with(t, true, &receipts);
    let mut changed = 0;
    for row in 0..pixel::HEIGHT {
        for column in 0..pixel::WIDTH {
            let index = row * pixel::WIDTH + column;
            if bare.pixels()[index] == marked.pixels()[index] {
                continue;
            }
            changed += 1;
            let y = row as f32 * vector::UNITS_HEIGHT / pixel::HEIGHT as f32;
            assert!(
                y <= sprite::SKY_FLOOR + 1.,
                "a cell changed at row {row}, below the sky"
            );
        }
    }
    assert!(changed > 0, "the Pixel scene drew no traffic at all");
}
