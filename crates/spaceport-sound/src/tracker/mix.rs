//! The kit's player: four channels mixed into one stereo loop.
//!
//! This follows `reference/tracker.js` step for step, in the same order and at
//! the same widths, because the kit's numbers are what the About box was
//! reviewed against. A channel carries its sample position and its filtered
//! level in doubles; the two channels of the mix are `f32`, each frame added to
//! in channel order, as a `Float32Array` in the browser holds them.

use super::RATE;
use super::module::{CHANNELS, Cell, Effect, Module, ONE_SHOT, VOLUME_TOP};
use std::ops::Range;

/// The ticks a row is held for.
const TICKS: u32 = 6;
/// The clock a period is counted against.
const CLOCK: f64 = 3_546_895.;
/// The share of each of the four channels that goes right, from the kit:
/// narrower than hard-panned Amiga hardware.
const PANS: [f64; CHANNELS] = [0.47, 0.53, 0.69, 0.31];
/// What each channel keeps of its level in the mix, which leaves headroom.
const MIX: f64 = 0.76;
/// How far the kit's one-pole filter moves toward each sample.
const SMOOTH: f64 = 0.62;
/// The curve the sum takes into the range a device wants, and the peak it may
/// reach after it.
const HEADROOM: f64 = 1.45;
const CEILING: f64 = 0.9;
/// The frames faded at each end of the loop, so a restart does not click.
const EDGE: usize = 128;
/// The level a sample byte is worth at the top of a volume.
const SAMPLE: f64 = 8192.;
/// A row lasts `ROW_SECONDS / BPM` seconds, which is this many sixteenths of a
/// minute's sixty seconds.
const ROW_SECONDS: f64 = 15.;

/// The four channels summed, before the headroom curve: the left and right
/// channels of the loop, `frames` long.
pub(super) fn mix(module: &Module<'_>) -> (Vec<f32>, Vec<f32>) {
    let row = f64::from(RATE) * ROW_SECONDS / f64::from(module.tempo);
    let rows = module.cells.as_chunks::<CHANNELS>().0;
    let frames = (row * rows.len() as f64).round() as usize;
    let mut left = vec![0.; frames];
    let mut right = vec![0.; frames];
    for channel in 0..CHANNELS {
        let pan = PANS[channel];
        let mut voice = Voice::default();
        for (at, cells) in rows.iter().enumerate() {
            let cell = cells[channel];
            voice.trigger(module, cell);
            for tick in 0..TICKS {
                voice.slide(cell, tick);
                for frame in tick_range(at, tick, row) {
                    let level = voice.level(module);
                    left[frame] = (f64::from(left[frame]) + level * (1. - pan) * MIX) as f32;
                    right[frame] = (f64::from(right[frame]) + level * pan * MIX) as f32;
                }
            }
        }
    }
    (left, right)
}

/// The frames one tick of the row at `at` covers, rounded from the row's own
/// start so no tick drifts from the clock over a long loop.
fn tick_range(at: usize, tick: u32, row: f64) -> Range<usize> {
    let into = f64::from(tick) / f64::from(TICKS);
    let next = f64::from(tick + 1) / f64::from(TICKS);
    let start = (at as f64 + into) * row;
    let end = (at as f64 + next) * row;
    start.round() as usize..end.round() as usize
}

/// One channel's playing state across the song: what instrument it holds, how
/// far into that instrument's bytes it has read, and the level it is at.
#[derive(Default)]
struct Voice {
    /// Doubles because a period's step is a fraction of a byte a frame, and a
    /// rounded byte would drift over a million frames.
    position: f64,
    step: f64,
    /// The number of the instrument the channel plays, if it plays one.
    instrument: Option<usize>,
    volume: u8,
    /// The one-pole filter's last output, which the next sample moves from.
    smooth: f64,
}

impl Voice {
    /// Read the row's cell into the channel: a note starts its instrument and
    /// restarts the sample, a `C` sets the volume from here.
    fn trigger(&mut self, module: &Module<'_>, cell: Cell) {
        if cell.instrument != 0 {
            self.instrument = Some(usize::from(cell.instrument));
            self.volume = module.instruments[usize::from(cell.instrument)].volume;
        }
        if cell.period != 0 {
            self.position = 0.;
            self.step = CLOCK / f64::from(cell.period) / f64::from(RATE);
        }
        if cell.effect == Effect::Volume {
            self.volume = cell.param;
        }
    }

    /// Slide the volume as the row's `A` asks, which it does on every tick but
    /// the first, and never past the module's own range.
    fn slide(&mut self, cell: Cell, tick: u32) {
        if tick == 0 || cell.effect != Effect::Slide {
            return;
        }
        let up = i16::from(cell.param >> 4);
        let down = i16::from(cell.param & 0x0F);
        let slid = i16::from(self.volume) + up - down;
        self.volume = slid.clamp(0, i16::from(VOLUME_TOP)) as u8;
    }

    /// The level this channel adds to the frame, and the advance of its sample:
    /// the filtered sample while it plays one, and the filter of nothing while
    /// it holds no instrument or has read past a one-shot. The sample advances
    /// whether or not one is held, as the kit's player has it.
    fn level(&mut self, module: &Module<'_>) -> f64 {
        let mut sample = 0.;
        if let Some(number) = self.instrument {
            let instrument = &module.instruments[number];
            if self.position >= instrument.size as f64 && instrument.repeat > ONE_SHOT {
                self.position %= instrument.repeat as f64;
            }
            if (self.position as usize) < instrument.size {
                let at = instrument.start + self.position as usize;
                sample = f64::from(module.samples[at] as i8) * f64::from(self.volume) / SAMPLE;
            }
        }
        self.smooth += SMOOTH * (sample - self.smooth);
        self.position += self.step;
        self.smooth
    }
}

/// The kit's headroom curve, then a fade at each end of the loop.
pub(super) fn shape(left: &mut [f32], right: &mut [f32]) {
    for channel in [left, right] {
        for sample in channel.iter_mut() {
            *sample = ((f64::from(*sample) * HEADROOM).tanh() * CEILING) as f32;
        }
        let edge = EDGE.min(channel.len() / 2);
        let last = channel.len() - 1;
        for frame in 0..edge {
            let fade = frame as f64 / EDGE as f64;
            channel[frame] = (f64::from(channel[frame]) * fade) as f32;
            channel[last - frame] = (f64::from(channel[last - frame]) * fade) as f32;
        }
    }
}
