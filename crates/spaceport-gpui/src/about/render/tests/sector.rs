//! Bad Sector: the imported stencil and its flags, the scan that reads it, the
//! falling columns, both treatments' frames, and §03's two Checks as named
//! tests.

use super::*;
use crate::about::model::Receipts;
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::palette::{Ink, rgb};
use crate::about::render::score;
use crate::about::render::sector::{self, BONES, Cell, ROWS};
use crate::about::render::vector::{self, Pos};
use crate::about::session::Palette;

/// The reader's tint. Bad Sector is drawn in Full color, which resolves its inks
/// without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// The inks the scene is drawn in.
fn inks(mode: Palette, pixel: bool) -> Ink {
    Ink::resolve(sector::RENDERER, mode, false, pixel, TINT)
}

/// A Vector frame of the scene alone at `t` in `mode`, on the ground the stage
/// clears it to. The edge scales and the score strips the frame wears are drawn
/// outside everything these checks measure.
fn vector(t: f32, mode: Palette, lettering: bool) -> Surface {
    let inks = inks(mode, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    sector::draw_vector(&mut surface, &inks, t, lettering, &Receipts::default());
    surface
}

/// A Pixel frame of the scene at `t`, plate and all.
fn pixel(t: f32) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    sector::draw_pixel(
        &mut surface,
        &inks,
        t,
        true,
        &mut plate,
        &Receipts::default(),
    );
    surface
}

/// The colour the sample nearest the logical point `x`, `y` holds.
fn sample_at(surface: &Surface, x: f32, y: f32) -> Rgba {
    surface.pixels()[(y * 2.) as usize * surface.width() + (x * 2.) as usize]
}

/// How bright a colour is, in the kit's own channel sum.
fn luma(colour: Rgba) -> f32 {
    (f32::from(colour[0]) * 0.25 + f32::from(colour[1]) * 0.62 + f32::from(colour[2]) * 0.13) / 255.
}

/// Where the cell on `row`, `column` is drawn on `side` while the scan leaves it
/// alone: the face's own grid, mirrored about the middle.
fn cell_centre(side: f32, row: u8, column: u8) -> Pos {
    Pos {
        x: 400. + side * (4.6 + f32::from(column) * sector::CELL),
        y: sector::CROWN + sector::CELL * f32::from(row),
    }
}

/// How many samples of the cell at `centre` are inked more than half the way to
/// the foreground: what a filled block leaves of itself and a single line does
/// not. The box is the cell's own 8 units, three rows deep from just under the
/// block's top edge.
fn solid(surface: &Surface, centre: Pos, middle: f32) -> usize {
    let mut count = 0;
    for down in [-2., 0., 2.] {
        for step in 0..16 {
            let x = centre.x - 4. + step as f32 * 0.5;
            if luma(sample_at(surface, x, centre.y + down)) > middle {
                count += 1;
            }
        }
    }
    count
}

/// The kit's stencil is imported whole: a space keeps its column, so the face is
/// never compacted on the way in, and each digit becomes the weight the cell is
/// inked at together with the marks it carries.
#[test]
fn the_stencil_keeps_its_spaces_and_decodes_its_marks() {
    let cells = sector::cells();
    let occupied = BONES
        .iter()
        .flat_map(|row| row.chars())
        .filter(|digit| digit.is_ascii_digit())
        .count();
    assert_eq!(cells.len(), occupied, "a cell per digit in the kit's rows");
    // The cells are in the kit's own row-major order, and each one's column is
    // the column it was written in.
    for pair in cells.windows(2) {
        assert!((pair[0].row, pair[0].column) < (pair[1].row, pair[1].column));
    }
    for cell in cells {
        let written = BONES[usize::from(cell.row)].as_bytes()[usize::from(cell.column)];
        assert_eq!(written, b'0' + cell.weight);
        assert_eq!(cell.fill, cell.weight == 8);
        assert_eq!(cell.slash, cell.weight == 4);
        assert_eq!(cell.hatch, matches!(cell.weight, 2 | 4));
    }
    // The spaces are kept as gaps rather than dropped: row eleven's four leading
    // cells are followed by eight open columns and then three more cells.
    let row: Vec<u8> = cells
        .iter()
        .filter(|cell| cell.row == 11)
        .map(|cell| cell.column)
        .collect();
    assert_eq!(row, [0, 1, 2, 3, 12, 13, 14]);
    // The eye sockets are the two rows of four columns the kit lights, and only
    // the cells actually written there carry the flag.
    let eyes: Vec<Cell> = cells.iter().copied().filter(|cell| cell.eye).collect();
    assert_eq!(eyes.len(), 4);
    assert!(eyes.iter().all(|cell| [12, 13].contains(&cell.row)));
    assert!(eyes.iter().all(|cell| (6..10).contains(&cell.column)));
}

/// §03's Check: in Mono the skull, cheek edges and eye sockets are clear. Mono
/// collapses the family's three inks to nearly one tone, so what carries the face
/// is its structure: every row of the stencil drawn, the open columns beside the
/// cheek's own block left as ground, and the sockets standing as the only solid
/// block of their rows.
#[test]
fn the_skull_and_its_eye_sockets_read_in_mono() {
    let inks = inks(Palette::Mono, false);
    // The tone the three inks reduce to is all but one colour, which is why the
    // sockets have to be carried by their shape.
    let spread = (luma(inks.hot) - luma(inks.primary)).abs();
    assert!(spread < 0.05, "the Mono inks are {spread} apart");
    // At t = 0 the sweep is two units above the crown, so no cell is pushed more
    // than a fifth of its own width and each block still covers its middle.
    assert_eq!(sector::scan(0.), -2.);
    for cell in sector::cells() {
        let push = sector::displacement(i32::from(cell.row), sector::scan(0.));
        assert!(push < 0.4, "row {} is pushed {push} at the crown", cell.row);
    }
    let surface = vector(0., Palette::Mono, false);
    let ground = inks.ground;
    let middle = (luma(ground) + luma(inks.front)) / 2.;

    // The skull reads from crown to jaw: the innermost and outermost cell of
    // every row of the stencil is drawn, on both sides of the middle.
    for row in 0..ROWS {
        let written: Vec<Cell> = sector::cells()
            .iter()
            .copied()
            .filter(|cell| usize::from(cell.row) == row)
            .collect();
        assert!(!written.is_empty(), "row {row} has no cells");
        for cell in [written[0], written[written.len() - 1]] {
            for side in [-1., 1.] {
                let at = cell_centre(side, cell.row, cell.column);
                assert_ne!(
                    sample_at(&surface, at.x, at.y),
                    ground,
                    "row {row} column {} is not drawn",
                    cell.column
                );
            }
        }
    }
    // The cheek's edge stands apart: the two open columns beside its outer cell
    // are still ground on both sides, so the edge is an edge rather than a smear.
    for row in [19, 20] {
        for side in [-1., 1.] {
            let edge = cell_centre(side, row, 11);
            assert_ne!(sample_at(&surface, edge.x, edge.y), ground);
            for open in [9, 10] {
                let at = cell_centre(side, row, open);
                assert_eq!(
                    sample_at(&surface, at.x, at.y),
                    ground,
                    "row {row} column {open} is not open"
                );
            }
        }
    }
    // The sockets are the only solid block of their own rows: a filled cell
    // leaves three rows of ink here and a single line leaves almost none.
    for row in [12, 13] {
        let eyes: Vec<usize> = sector::cells()
            .iter()
            .filter(|cell| usize::from(cell.row) == row && cell.eye)
            .map(|cell| {
                let at = cell_centre(1., cell.row, cell.column);
                solid(&surface, at, middle)
            })
            .collect();
        let others: Vec<usize> = sector::cells()
            .iter()
            .filter(|cell| usize::from(cell.row) == row && !cell.eye)
            .map(|cell| {
                let at = cell_centre(1., cell.row, cell.column);
                solid(&surface, at, middle)
            })
            .collect();
        let socket = eyes.iter().copied().max().unwrap_or(0);
        let plain = others.iter().copied().max().unwrap_or(0);
        assert!(
            socket > 30 && socket > 2 * plain,
            "row {row}: the socket holds {socket} samples, the face {plain}"
        );
    }
}

/// §03's Check: the scan displaces nearby rows and leaves a recognizable face
/// through its full cycle. The head's own row is pushed the full 14 units and a
/// row three away is not moved at all, so at most seven of the twenty-nine rows
/// move at any instant, and no row ever leaves its own column by more than a
/// cell and a half.
#[test]
fn the_scan_moves_nearby_rows_and_leaves_a_recognizable_face() {
    let mut lowest = f32::MAX;
    let mut highest = f32::MIN;
    for step in 0..72 {
        let sweep = sector::scan(step as f32 * 0.08);
        assert!((-2. ..31.).contains(&sweep), "{sweep}");
        lowest = lowest.min(sweep);
        highest = highest.max(sweep);
    }
    // The head walks the face's own rows: from above the crown, out through the
    // jaw and to the last row of it, once every 1/.18 of a second.
    assert_eq!(lowest, -2.);
    assert!(highest > 29., "the sweep leaves the face at {highest}");

    for sweep in [0., 7.5, 12., 20., 30.] {
        let mut moved = 0;
        for row in 0..ROWS as i32 {
            let push = sector::displacement(row, sweep);
            assert!((0. ..=1.).contains(&push));
            let away = (row as f32 - sweep).abs();
            if away < 1e-6 {
                assert_eq!(push, 1., "the head's own row is not pushed at {sweep}");
            }
            if away > 3.125 {
                assert_eq!(push, 0., "row {row} is pushed from {away} away");
            }
            if push > 0. {
                moved += 1;
            }
            // The furthest a row can move is 14 units, which is under two of the
            // face's 9.2-unit cells.
            assert!(push * push * 14. < 2. * sector::CELL);
        }
        assert!(moved <= 7, "{moved} rows are moved at {sweep}");
    }

    // The face stays readable: at every instant of a sweep cycle each socket is
    // a solid block within a cell and a half of where the stencil puts it.
    let inks = inks(Palette::FullColor, false);
    let middle = (luma(inks.ground) + luma(inks.front)) / 2.;
    for step in 0..18 {
        let t = step as f32 * (1. / 0.18) / 18.;
        let surface = vector(t, Palette::FullColor, false);
        for cell in sector::cells().iter().filter(|cell| cell.eye) {
            let expected = cell_centre(1., cell.row, cell.column);
            let found = (0..=64)
                .map(|offset| {
                    let at = Pos {
                        x: expected.x - 16. + offset as f32 * 0.5,
                        y: expected.y,
                    };
                    solid(&surface, at, middle)
                })
                .max()
                .unwrap_or(0);
            assert!(
                found > 30,
                "the socket at ({:.1}, {:.1}) is not solid at {t}",
                expected.x,
                expected.y
            );
        }
    }
}

/// The falling columns keep their head's row and stack the rest nine pixels
/// behind it, wrapped at 360 on a signed row: the band between the surface's 270
/// rows and the wrap is off the picture rather than folded onto its top.
#[test]
fn the_falling_glyphs_wrap_at_360_on_a_signed_row() {
    for t in [0., 1.25, 2., 2.25, 7.5] {
        for column in 0..60 {
            let crown = sector::head(column, t);
            assert!((0..sector::RAIN_WRAP).contains(&crown), "{crown}");
            let rows: Vec<i32> = (0..32)
                .map(|entry| sector::entry_row(crown, entry))
                .collect();
            // Never negative, always inside the wrap, and nine rows apart down
            // the column.
            for row in &rows {
                assert!((0..sector::RAIN_WRAP).contains(row), "{row}");
            }
            for pair in rows.windows(2) {
                assert_eq!((pair[0] - pair[1]).rem_euclid(sector::RAIN_WRAP), 9);
            }
            // A column whose head is at the top carries ten entries in the
            // 270..360 band, and those are the ones the picture never shows.
            let hidden = rows
                .iter()
                .filter(|row| **row >= pixel::HEIGHT as i32)
                .count();
            assert!(hidden > 0, "column {column} has no entry off the picture");
        }
    }
    // The head entry is drawn where `entry_row` puts it, in its own bright ink.
    let surface = pixel(2.);
    let head = rgb(0xaaffb2);
    let visible = pixel::HEIGHT as i32 - 6;
    let drawn = (0..60)
        .filter(|column| {
            let crown = sector::head(*column, 2.);
            let across = *column as i32 * 8;
            crown < visible
                && (crown..crown + 6).any(|row| {
                    (across..across + 5)
                        .any(|x| surface.pixels()[row as usize * pixel::WIDTH + x as usize] == head)
                })
        })
        .count();
    assert!(drawn > 30, "only {drawn} of the columns show their head");
}

/// The Pixel frame is three impressions of the same stencil: the bright centre
/// one at its own cell size, and an echo each side of it laid in the shade — with
/// the eye sockets pulsing on the scene's beat in all three.
#[test]
fn the_pixel_frame_sets_an_echo_each_side_of_the_skull() {
    let surface = pixel(2.);
    let pulse = score::kick(score::beat(2., sector::BPM));
    let eye = blend(rgb(0xfe3478), rgb(0xffefcf), pulse);
    // The eyes are the only thing drawn in their own colour, so counting them
    // in each third of the frame counts the three impressions.
    let thirds = [0..160, 160..320, 320..pixel::WIDTH];
    let counts: Vec<usize> = thirds
        .into_iter()
        .map(|range| {
            (0..pixel::HEIGHT)
                .flat_map(|row| range.clone().map(move |column| (row, column)))
                .filter(|(row, column)| surface.pixels()[row * pixel::WIDTH + column] == eye)
                .count()
        })
        .collect();
    assert!(counts.iter().all(|count| *count > 0), "{counts:?}");
    // The centre impression's cells are 4 units a side more than its echoes', so
    // it carries the most of them.
    assert!(counts[1] > counts[0] && counts[1] > counts[2], "{counts:?}");
    // The sockets pulse: the ink they are drawn in is the beat's, not a constant.
    let later = blend(
        rgb(0xfe3478),
        rgb(0xffefcf),
        score::kick(score::beat(2.2, sector::BPM)),
    );
    assert_ne!(eye, later);
    assert_ne!(surface.pixels(), pixel(2.2).pixels());
}

/// The Pixel picture is the palette's to recolour, plate and all: a Mono frame
/// is not the full-color one.
#[test]
fn the_pixel_picture_is_the_palettes_to_recolour() {
    let full = pixel(2.);
    let mono = inks(Palette::Mono, true);
    let mut other = Surface::filled(pixel::WIDTH, pixel::HEIGHT, mono.ground);
    let mut plate = Cache::new(&ARTWORK);
    sector::draw_pixel(
        &mut other,
        &mono,
        2.,
        true,
        &mut plate,
        &Receipts::default(),
    );
    assert_ne!(full.pixels(), other.pixels());
    for pixel_at in [0, 1000, 192 * pixel::WIDTH + 200] {
        assert_eq!(
            other.pixels()[pixel_at],
            mono.recolour(full.pixels()[pixel_at])
        );
    }
}

/// A frame is a pure function of the instant it is asked for, and the reading
/// moves with it: holding the scene holds the head, the banks and the columns.
#[test]
fn a_pause_freezes_the_face_with_the_scene() {
    assert_eq!(
        vector(2., Palette::FullColor, true).pixels(),
        vector(2., Palette::FullColor, true).pixels()
    );
    assert_ne!(
        vector(2., Palette::FullColor, true).pixels(),
        vector(2.25, Palette::FullColor, true).pixels()
    );
    assert_eq!(pixel(2.).pixels(), pixel(2.).pixels());
    assert_ne!(pixel(2.).pixels(), pixel(2.25).pixels());
    assert_ne!(sector::scan(2.), sector::scan(2.25));
    assert_ne!(sector::head(0, 2.), sector::head(0, 2.25));
}
