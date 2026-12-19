//! The ten modules against the kit's player, run outside a browser.
//!
//! `reference.json` is `reference.mjs`'s output: the kit's own
//! `reference/tracker.js`, its player for these ten modules, with Web Audio
//! replaced by two arrays this crate can be held to. Two comparisons run here:
//!
//! - A window of the mixed loop is compared **sample for sample**, as the
//!   exact `f32` the player wrote, at the same row of every score. The mixer's
//!   arithmetic is the browser's, so nothing is approximated.
//! - The shaped loop is compared by **level**: its peak and its RMS on each
//!   side, against the kit's own numbers. These are `f64` sums of the shaped
//!   samples and so include the headroom curve's `tanh`, whose last bit is the
//!   maths library's — the one step whose result is not the same bits on every
//!   platform. The tolerance is far below anything a listener could hear.
//!
//! The loop's length is compared with the kit's spec in `spec.rs`, and with the
//! reference's own frame count here.

use super::*;
use crate::tracker::mix::{mix, shape};
use crate::tracker::module::Module;
use serde::Deserialize;

/// The kit's player's numbers for the ten modules, made by `reference.mjs`.
const REFERENCE: &str = include_str!("reference.json");
/// How far the shaped loop's level may sit from the kit's, which allows the
/// headroom curve's last bit and nothing else.
const LEVEL_TOLERANCE: f64 = 1e-9;

/// What the kit's player made of one module.
#[derive(Deserialize)]
struct Reference {
    module: String,
    frames: usize,
    window: usize,
    window_frames: usize,
    /// The mixed loop's frames at `window`, as the `f32` bits the player wrote.
    mixed_left: Vec<String>,
    mixed_right: Vec<String>,
    level: Level,
}

/// What the shaped loop peaks at and averages on each side.
#[derive(Deserialize)]
struct Level {
    peak_left: f64,
    peak_right: f64,
    rms_left: f64,
    rms_right: f64,
}

/// What the reference was run at, and what it made of the ten modules.
#[derive(Deserialize)]
struct Make {
    rate: u32,
    scores: Vec<Reference>,
}

/// The reference, parsed.
fn reference() -> Make {
    serde_json::from_str(REFERENCE).unwrap()
}

/// The reference's score for the module the box ships under `file`.
fn score<'a>(make: &'a Make, file: &str) -> &'a Reference {
    make.scores
        .iter()
        .find(|score| score.module == file)
        .unwrap_or_else(|| panic!("the reference has no {file}"))
}

/// An `f32` as the player in the browser wrote it, from four hex digits of its
/// bits.
fn bits(sample: &str) -> f32 {
    let bits = u32::from_str_radix(sample.trim_start_matches("0x"), 16).unwrap();
    f32::from_bits(bits)
}

#[test]
fn the_reference_played_the_ten_modules_at_the_rate_this_decodes_at() {
    let make = reference();
    assert_eq!(make.rate, RATE);
    assert_eq!(make.scores.len(), bundled().len());
}

#[test]
fn a_window_of_every_score_is_sample_exact_against_the_kit_player() {
    let make = reference();
    for (file, bytes) in bundled() {
        let expected = score(&make, file);
        let module = Module::read(bytes).unwrap();
        let (left, right) = mix(&module);
        assert_eq!(left.len(), expected.frames, "{file} mixes a different loop");
        assert_eq!(
            right.len(),
            expected.frames,
            "{file} mixes a different loop"
        );
        let frames = expected.window..expected.window + expected.window_frames;
        assert_eq!(expected.mixed_left.len(), expected.window_frames);
        for frame in frames {
            let at = frame - expected.window;
            assert_eq!(
                left[frame].to_bits(),
                bits(&expected.mixed_left[at]).to_bits(),
                "{file} differs at frame {frame}, left"
            );
            assert_eq!(
                right[frame].to_bits(),
                bits(&expected.mixed_right[at]).to_bits(),
                "{file} differs at frame {frame}, right"
            );
        }
    }
}

#[test]
fn every_shaped_loop_lands_at_the_kit_players_level_on_the_same_side() {
    let make = reference();
    for (file, bytes) in bundled() {
        let expected = score(&make, file);
        let decoded = decode(bytes).unwrap();
        let (left, right) = (&decoded.left, &decoded.right);
        let level = level(left, right);
        for (read, expected) in [
            (level.peak_left, expected.level.peak_left),
            (level.peak_right, expected.level.peak_right),
            (level.rms_left, expected.level.rms_left),
            (level.rms_right, expected.level.rms_right),
        ] {
            assert!(
                (read - expected).abs() <= LEVEL_TOLERANCE,
                "{file} is at {read}, not {expected}"
            );
        }
        // The kit pans the four channels unequally, so the two sides of a score
        // are never the same signal.
        assert!((level.peak_left - level.peak_right).abs() > 1e-3, "{file}");
        // The loop fades at both edges so its restart does not click.
        assert_eq!(left[0], 0.);
        assert_eq!(right[0], 0.);
        assert_eq!(left[left.len() - 1], 0.);
        assert_eq!(right[right.len() - 1], 0.);
    }
}

/// What a shaped loop peaks at and averages on each side.
struct Shaped {
    peak_left: f64,
    peak_right: f64,
    rms_left: f64,
    rms_right: f64,
}

fn level(left: &[f32], right: &[f32]) -> Shaped {
    fn side(channel: &[f32]) -> (f64, f64) {
        let mut peak = 0.0f64;
        let mut squares = 0.0f64;
        for sample in channel {
            peak = peak.max(f64::from(*sample).abs());
            squares += f64::from(*sample) * f64::from(*sample);
        }
        (peak, (squares / channel.len() as f64).sqrt())
    }
    let (peak_left, rms_left) = side(left);
    let (peak_right, rms_right) = side(right);
    Shaped {
        peak_left,
        peak_right,
        rms_left,
        rms_right,
    }
}

#[test]
fn the_headroom_curve_holds_a_loud_sum_inside_its_ceiling() {
    // A sum louder than any score reaches still lands under the headroom
    // curve's ceiling, and the edges fade to nothing.
    let mut left = vec![4.; 1024];
    let mut right = vec![4.; 1024];
    shape(&mut left, &mut right);
    assert!(
        left.iter()
            .chain(&right)
            .all(|sample| f64::from(*sample).abs() <= 0.9)
    );
    assert_eq!(left[0], 0.);
    assert_eq!(right[right.len() - 1], 0.);
    // The fades take 128 frames at each end; the middle keeps the curve's level.
    let curve = (4f64 * 1.45).tanh() * 0.9;
    assert!((f64::from(left[512]) - curve).abs() < 1e-6);
}
