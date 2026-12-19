//! What the About box's music asks for, what it plays, and what it leaves alone.
//!
//! The device is never opened by a test: a test build plays nothing at all
//! ([`silent`]), so the song the box is answered with is pulled here instead, by
//! [`Track`] — the same source the worker's player would pull. That is the fake
//! sink these suites run on, and it counts exactly what a device would.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::tests::bundled;

mod clock;
mod device;
mod isolation;
mod loops;
mod ramp;

/// The frames a ramp takes, which is what [`RAMP`] is at the score's rate.
fn ramp_frames() -> usize {
    (RAMP.as_secs_f64() * f64::from(crate::tracker::RATE)).round() as usize
}

/// A score of `frames` frames that say where they are: the left channel counts
/// up from zero and the right counts down from a thousand, so a pull can tell
/// which frame it came from.
fn counting(frames: usize) -> Loop {
    Loop {
        left: (0..frames).map(|frame| frame as f32).collect(),
        right: (0..frames).map(|frame| 1000. - frame as f32).collect(),
    }
}

/// A score whose every sample is the same, so a pull reads the gain alone.
fn flat(frames: usize, level: f32) -> Loop {
    Loop {
        left: vec![level; frames],
        right: vec![level; frames],
    }
}

/// `count` frames of `track`, each as its left and right sample, stopping where
/// the track ends.
fn pull(track: &mut Track, count: usize) -> Vec<(f32, f32)> {
    let mut frames = Vec::with_capacity(count);
    for _ in 0..count {
        let (Some(left), Some(right)) = (track.next(), track.next()) else {
            break;
        };
        frames.push((left, right));
    }
    frames
}

/// A box that has asked for `score` from its beginning at full level, and the
/// source the device would pull for it.
fn playing(score: Loop) -> (Music, Song, Track) {
    let mut music = Music::new();
    let score = Arc::new(score);
    let song = music
        .play(Arc::clone(&score), 0., MAX_VOLUME)
        .expect("a score of frames plays");
    let track = Track::new(score, &song, RAMP);
    (music, song, track)
}
