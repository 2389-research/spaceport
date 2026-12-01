//! The wordmark itself: the block letters the About box opens on, the shade
//! table beside them, and the shadow that table casts.

use super::*;
use crate::about::mark::{self, Bevel};
use std::collections::BTreeSet;

/// The glyphs a cell of the wordmark may hold: the lattice's three blocks and
/// the shadow's dither, and the two coarser dithers the art may reach for.
/// Nothing outside U+2580–259F.
const GLYPHS: [char; 6] = [
    '\u{2580}', '\u{2584}', '\u{2588}', '\u{2591}', '\u{2592}', '\u{2593}',
];

/// The one glyph a shadowed cell is drawn with.
const SHADOW: char = '\u{2592}';

/// The cells a letter is wide: seven units, with one between each pair.
const LETTER: usize = 7;

/// The wordmark is block letters and gaps alone, drawn on the pixel grid:
/// nothing in it is a word, so it needs no translation and a screen reader
/// reads the credits instead.
#[test]
fn the_wordmark_is_block_letters_and_gaps() {
    assert_eq!(nfo::mark_size(13.), nfo::mark_size(13.).round());
    for line in mark::MARK {
        for cell in line.chars() {
            assert!(cell == ' ' || GLYPHS.contains(&cell), "{line}: {cell:?}");
            // The pseudo-locale leak check reads every shaped line that holds
            // a letter as a message. The art must never look like one.
            assert!(!cell.is_alphabetic(), "{line}: {cell:?}");
        }
    }
}

/// Every row of the art is a row of one grid, and the shade table is a row of
/// that same grid: a cell the letters leave empty has no bevel to paint, and a
/// shadowed cell is the one place the shadow's dither goes.
#[test]
fn every_row_of_the_wordmark_is_one_grid() {
    assert_eq!(mark::MARK.len(), mark::MARK_SHADE.len());
    let width = mark::MARK[0].chars().count();
    for (index, (row, shade)) in mark::MARK.iter().zip(mark::MARK_SHADE).enumerate() {
        assert_eq!(row.chars().count(), width, "row {index}: {row}");
        assert_eq!(shade.chars().count(), width, "shade {index}: {shade}");
        for (cell, place) in row.chars().zip(shade.chars()) {
            assert_eq!(
                Bevel::of(place).is_none(),
                cell == ' ',
                "row {index}: {cell:?} is painted {place:?}"
            );
            assert_eq!(place == '.', cell == SHADOW, "row {index}: {cell:?}");
        }
    }
}

/// The shadow is the letters' own, one cell down and one right of them, so it
/// cannot drift from an edit to the art. It fills a cell of the stage the
/// letters do not close around; a counter a letter closes keeps its own light.
#[test]
fn the_wordmark_casts_the_shadow_the_art_records() {
    let mut recorded = BTreeSet::new();
    for (down, row) in mark::MARK.iter().enumerate() {
        for (right, cell) in row.chars().enumerate() {
            if cell == SHADOW {
                recorded.insert((down, right));
            }
        }
    }
    assert_eq!(recorded, cast_shadow(&mark::MARK));
}

/// The bevel runs from the light: the face at the top of a stroke catches it
/// and the face at its foot turns away, never the other way round. The E that
/// closes SPACE is the letter to read it on.
#[test]
fn the_bevel_lights_the_top_of_a_stroke_and_shades_its_foot() {
    let closing = mark::MARK[0].trim_end().chars().count() - 1;
    let stem = closing + 1 - LETTER;
    assert_eq!(bevel_at(0, stem), Some(Bevel::Hi));
    assert_eq!(bevel_at(4, stem), Some(Bevel::Shade));
    // The three faces and the shadow are four colours, so an inverted bevel
    // cannot pass for the right one.
    let theme = crate::config::Theme::default();
    let ink = mark::Palette::of(&theme, &Ink::of(&theme).stage);
    let colors: BTreeSet<u32> = [Bevel::Body, Bevel::Hi, Bevel::Shade, Bevel::Shadow]
        .into_iter()
        .map(|bevel| ink.color(bevel))
        .collect();
    assert_eq!(colors.len(), 4);
}

/// A row paints as runs: the ranges climb through the row, cover every lit
/// cell and nothing else, and each names the bevel its cells are recorded
/// with — one shaped line with a handful of highlights on it.
#[test]
fn the_mark_paints_one_run_a_stretch() {
    for (index, (row, shade)) in mark::MARK.iter().zip(mark::MARK_SHADE).enumerate() {
        let mut byte = 0;
        let mut cell = 0;
        for (range, bevel) in mark::runs(row, shade) {
            assert!(range.start >= byte, "row {index}: {range:?} runs backwards");
            let skipped = &row[byte..range.start];
            assert!(
                skipped.chars().all(|empty| empty == ' '),
                "row {index}: {skipped:?} belongs to no run"
            );
            cell += skipped.chars().count();
            let covered = &row[range.clone()];
            assert!(
                covered.chars().all(|lit| lit != ' '),
                "row {index}: a run over {covered:?}"
            );
            for place in shade.chars().skip(cell).take(covered.chars().count()) {
                assert_eq!(Bevel::of(place), Some(bevel), "row {index}: {covered:?}");
            }
            cell += covered.chars().count();
            byte = range.end;
        }
        assert!(
            row[byte..].chars().all(|empty| empty == ' '),
            "row {index}: the art runs past its last run"
        );
    }
}

/// The bevel `row`'s `cell` is recorded with, counting cells rather than the
/// bytes a block glyph takes.
fn bevel_at(row: usize, cell: usize) -> Option<Bevel> {
    mark::MARK_SHADE[row].chars().nth(cell).and_then(Bevel::of)
}

/// The cells the letters of `rows` cast their shadow into: one down and one
/// right of a lit cell, where the stage is open to the edge of the art. A cell
/// the letters close around is not stage, and takes no shadow.
fn cast_shadow(rows: &[&str]) -> BTreeSet<(usize, usize)> {
    let cells: Vec<Vec<char>> = rows.iter().map(|row| row.chars().collect()).collect();
    let (height, width) = (cells.len(), cells[0].len());
    let lit = |down: usize, right: usize| cells[down][right] != ' ' && cells[down][right] != SHADOW;

    // The stage: every cell reachable from the edge without crossing a letter.
    let mut open = vec![vec![false; width]; height];
    let mut pending = Vec::new();
    for (down, row) in open.iter_mut().enumerate() {
        for (right, cell) in row.iter_mut().enumerate() {
            let edge = down == 0 || right == 0 || down + 1 == height || right + 1 == width;
            if edge && !lit(down, right) {
                *cell = true;
                pending.push((down, right));
            }
        }
    }
    while let Some((down, right)) = pending.pop() {
        let mut neighbours = Vec::with_capacity(4);
        if down > 0 {
            neighbours.push((down - 1, right));
        }
        if down + 1 < height {
            neighbours.push((down + 1, right));
        }
        if right > 0 {
            neighbours.push((down, right - 1));
        }
        if right + 1 < width {
            neighbours.push((down, right + 1));
        }
        for (down, right) in neighbours {
            if !lit(down, right) && !open[down][right] {
                open[down][right] = true;
                pending.push((down, right));
            }
        }
    }

    let mut shadowed = BTreeSet::new();
    for (down, row) in open.iter().enumerate().skip(1) {
        for (right, &shaded) in row.iter().enumerate().skip(1) {
            if shaded && lit(down - 1, right - 1) {
                shadowed.insert((down, right));
            }
        }
    }
    shadowed
}
