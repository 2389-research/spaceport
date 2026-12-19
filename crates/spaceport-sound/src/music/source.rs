//! One decoded score, as the About box's own stream pulls it: the phase it was
//! asked for, the frames it has presented, and its gain ramp.
//!
//! Nothing here opens a device or decides when a song plays; [`Track`] is what
//! the worker's player pulls, and everything it tells the box — the frames it
//! has presented, whether the box asked it to stop — is shared through [`Song`].
//!
//! The score loops for as long as the box wants it, so a song never ends by
//! itself: it ends when the box asks it to, after [`RAMP`](super::RAMP) of
//! fading out, and then reports nothing more. Every frame it presents is added
//! to its own count, which is the box's animation clock while the song plays;
//! the count starts at the second within the score the picture was showing, so
//! the picture and the score are one phase before the first sample is heard.

use crate::tracker::{Loop, RATE};
use rodio::{ChannelCount, SampleRate, Source};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

/// The two channels the ten scores are written in. The counts are the library's
/// non-zero types and these are not zero, which is why the match has no other
/// arm: a build that could not say so would not compile.
const CHANNELS: ChannelCount = match ChannelCount::new(2) {
    Some(count) => count,
    None => unreachable!(),
};

/// The rate the scores play at, which is the rate they were decoded at.
const RATE_HZ: SampleRate = match SampleRate::new(RATE) {
    Some(rate) => rate,
    None => unreachable!(),
};

/// Which of a frame's two channels the next sample comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Channel {
    Left,
    Right,
}

/// One song the box is playing: the frames its stream has presented since it
/// began, and the box's one request to stop it. A song carries its own count, so
/// a song the box has stopped and replaced can never move the clock of the one
/// that replaced it.
#[derive(Clone, Debug)]
pub struct Song {
    state: Arc<State>,
}

impl Song {
    /// A song that starts at the `start` second of its score and has presented
    /// nothing yet.
    pub(super) fn at(start: f64) -> Self {
        let presented = (start * f64::from(RATE)).round().max(0.) as u64;
        Self {
            state: Arc::new(State {
                presented: AtomicU64::new(presented),
                stopping: AtomicBool::new(false),
            }),
        }
    }

    /// The seconds the stream has presented since this song began, unwrapped:
    /// the box's animation clock while the song plays.
    pub fn seconds(&self) -> f64 {
        self.state.presented.load(Ordering::Relaxed) as f64 / f64::from(RATE)
    }

    /// Asks for this song to stop: it ramps its gain down over [`RAMP`] and
    /// ends, and the song after it starts as this one finishes.
    pub fn stop(&self) {
        self.state.stopping.store(true, Ordering::Release);
    }

    /// The frames presented so far, which a test poses instead of a device.
    #[cfg(any(test, feature = "test-support"))]
    pub fn present(&self, frames: u64) {
        self.state.presented.fetch_add(frames, Ordering::Relaxed);
    }
}

/// What a song shares with the stream that plays it.
#[derive(Debug)]
struct State {
    /// Frames presented since the song began, unwrapped.
    presented: AtomicU64,
    /// Whether the box asked the song to stop.
    stopping: AtomicBool,
}

impl State {
    fn stopping(&self) -> bool {
        self.stopping.load(Ordering::Acquire)
    }
}

/// One score, played by the box's stream: it starts at the phase the picture is
/// showing, ramps its gain in, loops for as long as it is wanted, and ramps out
/// and ends when the box asks it to.
pub struct Track {
    /// The score, and the frame of it the next sample comes from.
    score: Arc<Loop>,
    at: usize,
    /// Which of that frame's two channels comes next.
    channel: Channel,
    /// Frames this track has yielded, which is what its ramp counts.
    frames: u64,
    /// The frame the box asked it to stop at, once it has.
    fade: Option<u64>,
    /// Frames a ramp takes, which is the box's [`RAMP`] at this rate.
    ramp: u64,
    state: Arc<State>,
}

impl Track {
    /// The score played from `song`'s phase, ramping its gain over `ramp`.
    pub(super) fn new(score: Arc<Loop>, song: &Song, ramp: Duration) -> Self {
        let frames = score.frames();
        let start = song.state.presented.load(Ordering::Relaxed);
        Self {
            at: if frames == 0 {
                0
            } else {
                (start % frames as u64) as usize
            },
            channel: Channel::Left,
            fade: None,
            frames: 0,
            ramp: (ramp.as_secs_f64() * f64::from(RATE)).round().max(1.) as u64,
            score,
            state: Arc::clone(&song.state),
        }
    }

    /// The gain this frame plays at: rising over the first `ramp` frames of the
    /// song, and falling over the `ramp` that follow the box's stop.
    fn gain(&mut self) -> f32 {
        if self.state.stopping() && self.fade.is_none() {
            self.fade = Some(self.frames);
        }
        let ramp = self.ramp as f32;
        match self.fade {
            None => ((self.frames + 1) as f32 / ramp).min(1.),
            Some(at) => 1. - self.frames.saturating_sub(at) as f32 / ramp,
        }
    }

    /// Moves to the frame after this one, counting it as presented.
    fn advance(&mut self) {
        let frames = self.score.frames();
        if frames > 0 {
            self.at = (self.at + 1) % frames;
        }
        self.frames += 1;
        self.state.presented.fetch_add(1, Ordering::Relaxed);
    }
}

impl Iterator for Track {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.score.frames() == 0 {
            return None;
        }
        let gain = self.gain();
        if gain <= 0. && self.fade.is_some() {
            return None;
        }
        match self.channel {
            Channel::Left => {
                self.channel = Channel::Right;
                Some(self.score.left[self.at] * gain)
            }
            Channel::Right => {
                self.channel = Channel::Left;
                let sample = self.score.right[self.at] * gain;
                self.advance();
                Some(sample)
            }
        }
    }
}

impl Source for Track {
    /// Never ends on its own: a song ends where the box stops it.
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        CHANNELS
    }

    fn sample_rate(&self) -> SampleRate {
        RATE_HZ
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
