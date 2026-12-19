//! field.c's score strip, and the beat both rasters flash on.
//!
//! Four strips of forty rows sit along the scene's lower edge, each row a bar
//! whose height follows the pitch of the module's next rows: taller for a note,
//! a single unit for a rest. The strips are fixed cursors over a loop — they
//! read the same four period values whether or not the reader has music on, so
//! the strip is a periodic accent and never an amplitude meter.
//!
//! The period tables are the kit's own `spec/score.json`, compiled in and read
//! once rather than transcribed into a second table here. The spec lists its
//! ten tracks in picker order, while a scene is drawn by its renderer id, so a
//! track's place in these tables is `(picker + 8) % 10` — the spec's one wrap,
//! where scene 01 is renderer 9. A period becomes the pitch index the kit's
//! `patterns.py` derives: its place in the MOD period table, from 1, and 0 for
//! a rest.
//!
//! # The beat accent
//!
//! Both rasters flash a value that falls from one at the beat to zero at the
//! next, [`kick`]. The kit's PRD asks for `(1 − fract(beat))²` on the Vector
//! side and the cube on the Pixel side, but the reference C squares nothing:
//! `field.c` line 873 reads `kick=1-fract(beat);kick*=kick*kick;` and `disk.c`
//! line 430 the same, so both rasters read the cube. The C is what the kit's
//! frame signatures were rendered from, so the cube is what this port draws for
//! both, and the PRD's square is a transcription slip rather than a drawing.

mod error;

pub(in crate::about) use error::Error;

use super::palette::Ink;
use super::vector::{self, Pos};
use super::{Surface, math};
use serde::Deserialize;
use std::sync::OnceLock;

/// The kit's `spec/score.json`, compiled in verbatim.
pub(in crate::about) const SPEC: &str = include_str!("score.json");

/// The periods a module is written in, low note to high: the table
/// `patterns.py` indexes to get a pitch index.
const PERIODS: [u16; 36] = [
    856, 808, 762, 720, 678, 640, 604, 570, 538, 508, 480, 453, 428, 404, 381, 360, 339, 320, 302,
    285, 269, 254, 240, 226, 214, 202, 190, 180, 170, 160, 151, 143, 135, 127, 120, 113,
];

/// The rows a strip shows, and the row at its middle.
const ROWS: i32 = 40;
const MIDDLE_ROW: i32 = 19;
/// How many rows a track's loop holds, which is also the mask a slot wraps by.
const SLOTS: usize = 256;

/// Where the four strips start, and how far apart their rows are.
const BASE: f32 = 30.;
const STRIDE: f32 = 190.;
const PITCH: f32 = 4.42;
/// The strip's middle row down from the scene's top.
const MIDDLE: f32 = 425.;
/// The band the strips occupy, in scene units: their cursors run from its top
/// to its bottom, and nothing else in the drawing may reach it.
pub(in crate::about) const BAND_TOP: f32 = 416.;
pub(in crate::about) const BAND_BOTTOM: f32 = 434.;

/// The beat the kit counts: the scene's elapsed seconds at its tempo.
pub(in crate::about) fn beat(t: f32, bpm: f32) -> f32 {
    t * bpm / 60.
}

/// The accent that falls from one at a beat to zero at the next, as both C
/// files compute it: `(1 − fract(beat))³`.
pub(in crate::about) fn kick(beat: f32) -> f32 {
    let into = 1. - math::phase(beat);
    into * into * into
}

/// The slot the strip's row `row` past its middle reads at `beat`:
/// `(floor(4 × beat) + row − 19) & 255`.
pub(in crate::about) fn slot(row: i32, beat: f32) -> u8 {
    let at = (beat * 4.).floor() as i32;
    (at.wrapping_add(row - MIDDLE_ROW) & (SLOTS as i32 - 1)) as u8
}

/// How tall the bar at pitch index `pitch` stands, in scene units: one unit for
/// a rest, `2 + .273 × pitch` for a note.
pub(in crate::about) fn height(pitch: u8) -> f32 {
    if pitch == 0 {
        1.
    } else {
        2. + 0.273 * f32::from(pitch)
    }
}

/// One track of the kit's spec: its picker number and its rows of periods.
#[derive(Deserialize)]
struct Track {
    picker: usize,
    periods: Vec<[u16; 4]>,
}

/// The four pitch tables the strips read, one per renderer id.
#[derive(Debug)]
pub(in crate::about) struct Pitch {
    rows: Box<[[[u8; 4]; SLOTS]; 10]>,
}

impl Pitch {
    /// The pitch of `channel`'s note at `slot` of `scene`'s loop: 0 for a rest.
    pub(in crate::about) fn note(&self, scene: usize, slot: u8, channel: usize) -> u8 {
        let Some(row) = self
            .rows
            .get(scene)
            .and_then(|rows| rows.get(usize::from(slot)))
        else {
            return 0;
        };
        row.get(channel).copied().unwrap_or(0)
    }

    /// The spec this build carries, read once.
    pub(in crate::about) fn compiled() -> Result<Self, Error> {
        Self::parse(SPEC)
    }

    /// The tables `json` describes, in renderer order.
    pub(in crate::about) fn parse(json: &str) -> Result<Self, Error> {
        let tracks: Vec<Track> = serde_json::from_str(json)?;
        if tracks.len() != 10 {
            return Err(Error::Tracks {
                tracks: tracks.len(),
            });
        }
        let mut rows = Box::new([[[0; 4]; SLOTS]; 10]);
        for track in tracks {
            let scene = renderer(track.picker)?;
            if track.periods.len() != SLOTS {
                return Err(Error::Rows {
                    picker: track.picker,
                    rows: track.periods.len(),
                });
            }
            for (row, periods) in rows[scene].iter_mut().zip(track.periods) {
                for (pitch, period) in row.iter_mut().zip(periods) {
                    *pitch = index(period)?;
                }
            }
        }
        Ok(Self { rows })
    }
}

/// The tables this build carries, read once and kept.
pub(in crate::about) fn pitch() -> Result<&'static Pitch, &'static Error> {
    static PITCH: OnceLock<Result<Pitch, Error>> = OnceLock::new();
    PITCH.get_or_init(Pitch::compiled).as_ref()
}

/// The renderer id a track's picker number draws: the spec lists its tracks by
/// picker, and scene 01 is the one that wraps to renderer 9.
fn renderer(picker: usize) -> Result<usize, Error> {
    match picker {
        1..=10 => Ok((picker + 8) % 10),
        _ => Err(Error::Picker { picker }),
    }
}

/// The pitch index of `period`: its place in the MOD table from 1, or 0 for a
/// rest.
fn index(period: u16) -> Result<u8, Error> {
    if period == 0 {
        return Ok(0);
    }
    match PERIODS.iter().position(|held| *held == period) {
        Some(at) => Ok(at as u8 + 1),
        None => Err(Error::Period { period }),
    }
}

/// The four strips of `scene`'s score at `beat`, drawn in `inks`: the first and
/// third in the primary ink, the second and fourth in the hot one.
pub(in crate::about) fn draw(
    surface: &mut Surface,
    scene: usize,
    beat: f32,
    inks: &Ink,
    pitch: &Pitch,
) {
    let across = math::phase(beat * 4.);
    for channel in 0..4 {
        let base = BASE + channel as f32 * STRIDE;
        let colour = if channel % 2 == 1 {
            inks.hot
        } else {
            inks.primary
        };
        for row in 0..ROWS {
            let note = pitch.note(scene, slot(row, beat), channel);
            let tall = height(note);
            let x = base + PITCH * (row as f32 - across);
            vector::rect(
                surface,
                x,
                MIDDLE - tall * 0.5,
                1.8,
                tall,
                colour,
                if note == 0 {
                    0.17
                } else if row == MIDDLE_ROW {
                    1.
                } else {
                    0.31 + 0.36 * (1. - (MIDDLE_ROW - row).abs() as f32 / 20.)
                },
            );
        }
        let cursor = base + MIDDLE_ROW as f32 * PITCH;
        vector::ln(
            surface,
            cursor,
            BAND_TOP,
            cursor,
            BAND_BOTTOM,
            inks.front,
            0.68,
        );
        if channel != 3 {
            vector::diamond(
                surface,
                Pos {
                    x: base + 181.,
                    y: MIDDLE,
                },
                2.3,
                inks.third,
                0.83,
            );
        }
    }
}
