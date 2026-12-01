//! The colours the stage paints with: what a layer shows at, what that leaves
//! the credits reading, and how far the field stands off the ground it moves
//! over. Every built-in theme is read here, because the rules are the same for
//! a theme the user brought as for one the app ships.

use super::*;
use crate::about::demos::VEIL;
use crate::about::effects::ramp::{self, darkens};
use crate::about::effects::{LOOP, plasma};
use crate::config::Theme;
use crate::contrast::ratio;

/// How far the field must stand off its ground, at the frame of the loop a
/// quarter of the way through it, for the scene to read as a scene rather than
/// a wash: 1.5 is a colour plainly there, against near-black or against white.
///
/// At the veil the scene showed for years — a sixth of the same three slots —
/// three of the built-in themes reached it and no light one did: their field
/// stood 1.16 to 1.35 off the ground. At half, every theme clears it, from
/// 1.62 on One Half Light to 4.37 on the default dark theme.
const FIELD: f32 = 1.5;

/// How far the field must move a channel of the ground it paints on, over the
/// loop, for the layer to read as colour on either kind of stage: a quarter of
/// the channel range is plainly a tint rather than a shade of the ground.
///
/// The report measured what the scene did instead: a channel or five over a
/// dark ground, 33 over a light one. At half of a saturated stop the worst
/// built-in theme moves 76 and the widest 127.
const CHANNEL: u32 = 64;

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

/// One recipe paints either kind of stage: the theme's bright slots with their
/// saturation lifted, at the one veil. The ground decides only what the
/// credits' ink has to be, never how much of a layer shows, because a light
/// stage washes out exactly as a dark one does.
#[test]
fn both_kinds_of_stage_take_the_same_recipe() {
    let (mut bright, mut dark) = (Vec::new(), Vec::new());
    for (name, theme) in themes() {
        let ink = Ink::of(&theme);
        assert_eq!(ink.veil, VEIL, "{name}");
        for (stop, slot) in ink.field.iter().zip(slots(&theme)) {
            assert!(
                chroma(*stop) >= chroma(slot),
                "{name}: {stop:06x} is a weaker colour than {slot:06x}"
            );
        }
        if darkens(theme.background) {
            bright.push(name);
        } else {
            dark.push(name);
        }
    }
    assert!(
        !bright.is_empty() && !dark.is_empty(),
        "the themes read only one kind of stage: {bright:?} {dark:?}"
    );
}

/// The layer reads on whichever ground it is drawn on, as colour rather than a
/// shade of the ground: somewhere in the loop the field moves a channel of the
/// ground by a quarter of the range, on a theme nearer white as much as on one
/// nearer black.
#[test]
fn the_field_moves_the_ground_it_paints_on() {
    for (name, theme) in themes() {
        let ink = Ink::of(&theme);
        let mut moved = 0;
        for frame in 0..FRAMES {
            for column in 0..CELLS {
                for row in 0..CELLS {
                    let hue = plasma::colour(at(column, row, time(frame)), &ink.field);
                    let composite = ramp::mix(ink.ground, hue, ink.veil);
                    let channels = [16, 8, 0].map(|shift| (composite >> shift) & 0xff);
                    let ground = [16, 8, 0].map(|shift| (ink.ground >> shift) & 0xff);
                    let delta = channels
                        .iter()
                        .zip(ground)
                        .map(|(composite, ground)| composite.abs_diff(ground))
                        .max()
                        .unwrap_or(0);
                    moved = moved.max(delta);
                }
            }
        }
        assert!(moved >= CHANNEL, "{name}: the field moves {moved} of 255");
    }
}

/// The credits are drawn over the stage, not over the bare ground, so their
/// dim ink is the one that clears the app's own contrast ratio against what the
/// layers leave behind — at every cell of every frame of the loop, not at a
/// sample of it. The stage inks it against the darkest and the lightest colour
/// any of its layers reaches, so this holds wherever the field takes it.
#[test]
fn the_credits_clear_their_ratio_over_the_worst_cell_of_the_loop() {
    for (name, theme) in themes() {
        let ink = Ink::of(&theme);
        let asked = theme.contrast.mark_ratio();
        let span = ramp::span(ink.ground, ink.veil, &[&ink.field, &ink.copper, &ink.tile]);
        // The dim rows and the marquee draw in the stage's own ink; the
        // publisher row draws in the theme's foreground, moved off the stage
        // the same way, so both are read here.
        for drawn in [ink.credits, ink.body] {
            for end in span {
                assert!(
                    ratio(drawn, end) >= asked,
                    "{name}: {:.6} against {end:06x}",
                    ratio(drawn, end)
                );
            }
        }
        for frame in 0..FRAMES {
            for column in 0..CELLS {
                for row in 0..CELLS {
                    let hue = plasma::colour(at(column, row, time(frame)), &ink.field);
                    let composite = ramp::mix(ink.ground, hue, ink.veil);
                    for drawn in [ink.credits, ink.body] {
                        assert!(
                            ratio(drawn, composite) >= asked,
                            "{name}: {:.6} at frame {frame} cell ({column}, {row}) over {composite:06x} against span {span:06x?}",
                            ratio(drawn, composite)
                        );
                    }
                }
            }
        }
    }
}

/// The field stands off its ground, so the scene reads as a scene: in three
/// frames of four its brightest cell is a colour plainly there rather than a
/// tint. One veil does that for both kinds of ground — the ground decides only
/// what ink is drawn in over it, never how much of a layer shows.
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
