//! The colours the stage paints with: what a layer shows at, what that leaves
//! the credits reading, and how far the field stands off the ground it moves
//! over. Every built-in theme is read here, because the rules are the same for
//! a theme the user brought as for one the app ships.

use super::*;
use crate::about::demos::{DARK_VEIL, LIGHT_VEIL};
use crate::about::effects::ramp::{self, darkens};
use crate::about::effects::{LOOP, plasma};
use crate::config::Theme;
use crate::contrast::ratio;

/// How far the field must stand off its ground, at the frame of the loop a
/// quarter of the way through it, for the scene to read as a scene rather than
/// a wash: 1.5 is a colour plainly there, against near-black or against white.
///
/// At the veil the scene showed before it asked the ground — a sixth of the
/// same three slots, on both kinds of stage — three of the built-in themes
/// reached it, and no light one did: their field stood 1.16 to 1.35 off the
/// ground, which is the wash the report named. Read off the ground, the veil
/// clears it on every theme, from 1.57 on the palest to 2.51 on the brightest.
const FIELD: f32 = 1.5;

/// How the loop is read: the frames it is read at, and the cells of each
/// frame. The field is analytic, so these read it; they sample nothing the
/// screen ever did.
const FRAMES: usize = 60;
const CELLS: usize = 16;

/// The field's value at the middle of one of those cells, `t` into the loop.
fn at(column: usize, row: usize, t: f32) -> f32 {
    let across = (column as f32 + 0.5) / CELLS as f32;
    let down = (row as f32 + 0.5) / CELLS as f32;
    plasma::field((across, down), t)
}

/// The frame `frame` of the read loop, in seconds.
fn time(frame: usize) -> f32 {
    frame as f32 * LOOP / FRAMES as f32
}

/// Every built-in theme, by the name it lists under.
fn themes() -> impl Iterator<Item = (&'static str, Theme)> {
    Theme::BUILTIN_NAMES.iter().map(|name| {
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("missing theme {name}"));
        (*name, theme)
    })
}

/// The palette slots the field has always been read from: the theme's three
/// ANSI brights.
fn slots(theme: &Theme) -> [u32; 3] {
    [theme.palette[12], theme.palette[14], theme.palette[13]]
}

/// How far a colour stands from its own grey: 0 for a shade, and at its widest
/// for a colour the gamut leaves no room to push further.
fn chroma(colour: u32) -> u32 {
    let channels = [16, 8, 0].map(|shift| (colour >> shift) & 0xff);
    channels.iter().max().unwrap_or(&0) - channels.iter().min().unwrap_or(&0)
}

/// A dark stage lifts its layers' saturation and shows them at a heavier veil;
/// a bright one keeps the theme's own slots. The branch is read off the ground
/// the way the wordmark's bevel reads it, so the scene follows a theme to
/// either end.
#[test]
fn a_dark_stage_lifts_its_layers_where_a_bright_one_leaves_them() {
    let (mut lifted, mut kept) = (Vec::new(), Vec::new());
    for (name, theme) in themes() {
        let ink = Ink::of(&theme);
        let bright = slots(&theme);
        if darkens(theme.background) {
            kept.push(name);
            assert_eq!(
                ink.field, bright,
                "{name}: a bright stage recoloured its field"
            );
            assert_eq!(ink.veil, LIGHT_VEIL, "{name}");
            continue;
        }
        assert_eq!(ink.veil, DARK_VEIL, "{name}");
        for (stop, slot) in ink.field.iter().zip(bright) {
            assert!(
                chroma(*stop) >= chroma(slot),
                "{name}: {stop:06x} is a weaker colour than {slot:06x}"
            );
        }
        // A stop already at the gamut's edge has nowhere further to go, so the
        // stage is only counted as lifting one it actually moved.
        if ink.field != bright {
            lifted.push(name);
        }
    }
    assert!(
        !lifted.is_empty() && !kept.is_empty(),
        "the themes read only one kind of stage: {lifted:?} {kept:?}"
    );
}

/// The credits are drawn over the stage, not over the bare ground, so their
/// dim ink is the one that clears the app's own contrast ratio against what the
/// layers leave behind — at the worst cell of the worst frame of the loop, not
/// at a sample of it. The stage inks it against the furthest colour any of its
/// layers reaches, so this holds wherever the field is at its brightest.
#[test]
fn the_credits_clear_their_ratio_over_the_worst_cell_of_the_loop() {
    for (name, theme) in themes() {
        let ink = Ink::of(&theme);
        let asked = theme.contrast.mark_ratio();
        let horizon = ramp::horizon(ink.ground, ink.veil, &[&ink.field, &ink.copper, &ink.tile]);
        assert!(
            ratio(ink.credits, horizon) >= asked,
            "{name}: {:.2} against the horizon {horizon:06x}",
            ratio(ink.credits, horizon)
        );
        for frame in 0..FRAMES {
            for column in 0..CELLS {
                for row in 0..CELLS {
                    let hue = plasma::colour(at(column, row, time(frame)), &ink.field);
                    let composite = ramp::mix(ink.ground, hue, ink.veil);
                    assert!(
                        ratio(ink.credits, composite) >= asked,
                        "{name}: {:.2} at frame {frame} cell ({column}, {row}) over {composite:06x}",
                        ratio(ink.credits, composite)
                    );
                }
            }
        }
    }
}

/// The field stands off its ground, so the scene reads as a scene: in three
/// frames of four its brightest cell is a colour plainly there rather than a
/// tint. The veil is what makes that true, and it is decided from the ground,
/// so a stage that cannot lift its layers shows more of them instead.
#[test]
fn the_field_stands_off_the_ground_at_the_quarter_of_frames() {
    for (name, theme) in themes() {
        let ink = Ink::of(&theme);
        let mut brightest: Vec<f32> = (0..FRAMES)
            .map(|frame| {
                (0..CELLS)
                    .flat_map(|column| (0..CELLS).map(move |row| (column, row)))
                    .map(|(column, row)| {
                        let hue = plasma::colour(at(column, row, time(frame)), &ink.field);
                        ratio(ramp::mix(ink.ground, hue, ink.veil), ink.ground)
                    })
                    .fold(0., f32::max)
            })
            .collect();
        brightest.sort_by(f32::total_cmp);
        let quarter = brightest[brightest.len() / 4];
        assert!(
            quarter >= FIELD,
            "{name}: the field stands {quarter:.2} off its ground"
        );
    }
}
