//! The About box's music: one decoded score at a time, on a stream of its own.
//!
//! The box asks before it plays (a reader presses Music), so nothing here opens
//! a device, reads a file or decodes anything by itself: [`Music::new`] costs no
//! thread and no stream, and the worker that owns the device is started by the
//! first [`Music::play`]. One worker, one device and one stream live as long as
//! the box does, however many songs it plays; dropping the last [`Music`] stops
//! what is playing and gives the device back, on whichever thread drops it.
//!
//! A song is a [`tracker::Loop`](crate::tracker::Loop) handed to [`Track`], the
//! source this stream pulls: it seeks to the phase the picture is showing, ramps
//! its gain in over [`RAMP`], counts the frames it presents, and ramps out and
//! ends when the box asks it to stop. The count is the box's animation clock
//! while a song plays, and it belongs to that song alone ([`Song`]), so a song
//! the box has replaced can never move the clock of the one that replaced it.
//!
//! This shares nothing with the notification service: that one is MP3-only,
//! stops a job after fifteen seconds and answers to `[sound] volume`, and none
//! of it is reachable from here. Notification volume is not read, its worker is
//! not told anything, and a box that plays music leaves both exactly as they
//! were.

mod error;
mod source;
#[cfg(test)]
mod tests;

pub use error::Error;
pub use source::{Song, Track};

use crate::playback::{MAX_VOLUME, gain, muted};
use crate::tracker::Loop;
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
        mpsc,
    },
    time::Duration,
};

/// The level the About box's music starts at, as a percentage of its own level.
pub const START_VOLUME: u8 = 45;

/// How long a song takes to reach its level and to leave it again: long enough
/// that a start and a stop are not a click, short enough to be a change of song.
pub const RAMP: Duration = Duration::from_millis(24);

/// The commands the worker drains: one song, a level, and the box's leaving.
enum Command {
    Play { source: Track, volume: u8 },
    Volume(u8),
    Quit,
}

/// How long the worker waits for a command before it looks at the device again.
const POLL: Duration = Duration::from_millis(25);
/// Commands that may wait for the worker. A box that outruns this drops its own
/// commands rather than wait on the thread that draws it.
const MAX_QUEUED: usize = 8;

/// Why the music stopped by itself: what the device answered, which the box
/// turns into a message and never retries on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The output device would not open.
    Open,
    /// The device went away under the stream that was playing.
    Lost,
}

impl Fault {
    /// The number this fault is kept as, between the worker and the box.
    fn code(self) -> u8 {
        match self {
            Self::Open => 1,
            Self::Lost => 2,
        }
    }

    /// The fault `code` names, if it names one.
    fn of(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::Open),
            2 => Some(Self::Lost),
            _ => None,
        }
    }
}

/// One song the box asked for, as this handle records it for a build that plays
/// nothing and for the tests that read what the box asked for.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked {
    /// The frames the score loops for.
    pub frames: usize,
    /// The second of the score playback starts at.
    pub start: f64,
    /// The level it was asked for at, clamped to what this process may play.
    pub volume: u8,
}

/// The About box's music: the worker that plays it, on this process's behalf.
pub struct Music {
    /// What the device reported, until the box takes it.
    fault: Arc<AtomicU8>,
    /// The worker's queue; none until the box first asks for a song, and none
    /// at all in a process that plays no sound.
    sender: Option<mpsc::SyncSender<Command>>,
    /// What this handle has been asked to play, in a build that plays nothing.
    #[cfg(any(test, feature = "test-support"))]
    asked: Vec<Asked>,
    /// The levels it was asked to play at, in the same build.
    #[cfg(any(test, feature = "test-support"))]
    levels: std::sync::Mutex<Vec<u8>>,
}

impl Default for Music {
    fn default() -> Self {
        Self::new()
    }
}

impl Music {
    /// A player that has opened nothing: no thread, no stream and no device
    /// until the box asks for a song.
    pub fn new() -> Self {
        Self {
            fault: Arc::new(AtomicU8::new(0)),
            sender: None,
            #[cfg(any(test, feature = "test-support"))]
            asked: Vec::new(),
            #[cfg(any(test, feature = "test-support"))]
            levels: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// Plays `score` from `start` seconds at `volume` percent, after whatever
    /// played before. Answers the song the box reads and stops, or `None` when
    /// nothing will play: the box has asked for no sound at all, or the worker
    /// would not start.
    ///
    /// The box stops the song it is playing before it asks for this one, so the
    /// two do not play over each other: the new song begins as the old one's
    /// ramp out has finished.
    pub fn play(&mut self, score: Arc<Loop>, start: f64, volume: u8) -> Option<Song> {
        let frames = score.frames();
        if frames == 0 {
            return None;
        }
        let start = start.max(0.);
        let volume = volume.min(MAX_VOLUME);
        #[cfg(any(test, feature = "test-support"))]
        self.asked.push(Asked {
            frames,
            start,
            volume,
        });
        let plays = !silent();
        if self.sender.is_none() && plays {
            self.sender = start_worker(Arc::clone(&self.fault));
        }
        let song = Song::at(start);
        let source = Track::new(score, &song, RAMP);
        let Some(sender) = &self.sender else {
            // A build that plays nothing keeps the clock the box poses on the
            // song; a worker that would not start answers `None` from `play`,
            // and the box reads that as no music.
            return (!plays).then_some(song);
        };
        sender
            .try_send(Command::Play { source, volume })
            .is_ok()
            .then_some(song)
    }

    /// Plays the song now playing, and every song after it, at `volume` percent
    /// on the host's volume curve. A song that is not playing yet plays at the
    /// level it is asked for when it starts.
    pub fn set_volume(&self, volume: u8) {
        let volume = volume.min(MAX_VOLUME);
        #[cfg(any(test, feature = "test-support"))]
        if let Ok(mut levels) = self.levels.lock() {
            levels.push(volume);
        }
        if let Some(sender) = &self.sender {
            let _ = sender.try_send(Command::Volume(volume));
        }
    }

    /// The fault the device reported since the last call, if any. The box clears
    /// what it hears about, and nothing here retries a device that failed.
    pub fn take_fault(&self) -> Option<Fault> {
        Fault::of(self.fault.swap(0, Ordering::AcqRel))
    }

    /// What the box has been asked to play this open, for a build that plays
    /// nothing and for the tests that hold the box to it.
    #[cfg(any(test, feature = "test-support"))]
    pub fn asked(&self) -> &[Asked] {
        &self.asked
    }

    /// The levels this handle was asked to play at, in a build that plays
    /// nothing, for the tests that hold the box's volume row to it.
    #[cfg(any(test, feature = "test-support"))]
    pub fn levels(&self) -> Vec<u8> {
        self.levels
            .lock()
            .map(|levels| levels.clone())
            .unwrap_or_default()
    }

    /// Reports `fault` as the device would, so a test reads the box's answer to a
    /// device that failed without one failing.
    #[cfg(any(test, feature = "test-support"))]
    pub fn fail(&self, fault: Fault) {
        self.fault.store(fault.code(), Ordering::Release);
    }
}

impl Drop for Music {
    /// Leaves: the worker stops what it plays and gives the device back. Nothing
    /// is joined — the box closes on the UI thread, and the worker's own end
    /// releases the stream.
    fn drop(&mut self) {
        if let Some(sender) = self.sender.take() {
            let _ = sender.try_send(Command::Quit);
        }
    }
}

/// Whether this process plays no sound at all: `muted()`, with the two overrides
/// a test build adds, `HERDR_DISABLE_SOUND` and `NEXTEST`.
pub(crate) fn silent() -> bool {
    cfg!(any(test, feature = "test-support")) || muted()
}

/// The worker and its queue, or none when its thread would not start: the box
/// reads that as a device that would not open.
fn start_worker(fault: Arc<AtomicU8>) -> Option<mpsc::SyncSender<Command>> {
    let (sender, receiver) = mpsc::sync_channel::<Command>(MAX_QUEUED);
    let spawned = std::thread::Builder::new()
        .name("spaceport-about-music".into())
        .spawn(move || work(receiver, fault));
    match spawned {
        Ok(_) => Some(sender),
        Err(error) => {
            tracing::warn!(%error, "Could not start About music worker");
            None
        }
    }
}

/// The worker: one device and one stream for as long as it runs, holding the
/// song that is playing and the level the box last asked for. A song that has
/// ramped out leaves the device open, idle, for the next one; a device that
/// fails is given back rather than reopened, so the box decides whether to ask
/// again.
fn work(receiver: mpsc::Receiver<Command>, fault: Arc<AtomicU8>) {
    let (errors, failed) = mpsc::sync_channel(MAX_QUEUED);
    let mut playing: Option<(MixerDeviceSink, Player)> = None;
    // The level the box last asked for: its own opening level until it asks.
    let mut volume;
    loop {
        // A device that reported an error is on its way out: give it back and
        // wait to be asked again, never reopening on our own.
        while let Ok(error) = failed.try_recv() {
            let error = Error::from(error);
            tracing::warn!(kind = error.kind(), "About music stream failed");
            report(&fault, error.fault());
            playing = None;
        }
        match receiver.recv_timeout(POLL) {
            Ok(Command::Play {
                source,
                volume: asked,
            }) => {
                volume = asked;
                if playing.is_none() {
                    playing = open(&errors, &fault);
                }
                if let Some((_, player)) = &playing {
                    player.set_volume(gain(volume));
                    player.append(source);
                }
            }
            Ok(Command::Volume(asked)) => {
                volume = asked;
                if let Some((_, player)) = &playing {
                    player.set_volume(gain(volume));
                }
            }
            // The box left: dropping the player and the sink discards what was
            // buffered and gives the device back.
            Ok(Command::Quit) | Err(mpsc::RecvTimeoutError::Disconnected) => return,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

/// The default device, opened once for the box's stream lifetime, reporting what
/// fails afterwards to the worker.
fn open(
    errors: &mpsc::SyncSender<rodio::cpal::StreamError>,
    fault: &AtomicU8,
) -> Option<(MixerDeviceSink, Player)> {
    let callback = errors.clone();
    let opened = DeviceSinkBuilder::from_default_device().and_then(|builder| {
        builder
            .with_error_callback(move |error| {
                let _ = callback.try_send(error);
            })
            .open_sink_or_fallback()
    });
    match opened {
        Ok(mut sink) => {
            sink.log_on_drop(false);
            let player = Player::connect_new(sink.mixer());
            Some((sink, player))
        }
        Err(error) => {
            let error = Error::from(error);
            tracing::warn!(kind = error.kind(), "About music device did not open");
            report(fault, error.fault());
            None
        }
    }
}

/// Records a fault for the box to read. The first one wins: a second fault
/// arriving before the box read the first does not overwrite it.
fn report(faults: &AtomicU8, fault: Fault) {
    let _ = faults.compare_exchange(0, fault.code(), Ordering::AcqRel, Ordering::Acquire);
}
