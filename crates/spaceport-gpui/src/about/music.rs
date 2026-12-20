//! The About box's music: the reader's consent, the song that plays, and the one
//! window of the app that owns it.
//!
//! Nothing here plays a sound on its own. The reader presses Music, which is the
//! consent the box needs: only then is the scene's score decoded — off the UI
//! thread — and only then does [`Stream`] open a device. Every open starts
//! silent, and closing the box takes the sound with it on the same teardown
//! route as the stage's picture.
//!
//! The level the song plays at is the box's own, set by the transport's volume
//! row from the 45 an open starts on and never saved: it is the reader's for as
//! long as the box is open, and the next open is silent and at 45 again.
//!
//! One box across every window of the app is heard at a time: a window that asks
//! for sound takes it from the window that had it ([`Owner`]), and the window it
//! was taken from finds its toggle off. A device that goes away, or a score that
//! will not decode, clears the consent too: the box says so in the footer's own
//! line, keeps drawing, and asks for nothing again until the reader does.

use super::catalog::Scene;
use super::session::{AboutSession, Stopped};
use crate::{SpaceportWindow, menu::Page};
use gpui::{prelude::*, *};
use spaceport_sound::music::{Music as Stream, Song};
use spaceport_sound::tracker::Loop;
use std::sync::Arc;

/// The window that owns the app's one About song. About is one box however many
/// windows show it, and only one of them is heard: a window that asks for sound
/// takes it, and the window it is taken from says so.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Owner {
    holder: Option<EntityId>,
}

impl Global for Owner {}

impl Owner {
    /// Gives the sound to `window`, taking it from whichever window had it.
    pub(crate) fn take(cx: &mut App, window: EntityId) {
        Self::edit(cx, |owner| owner.holder = Some(window));
    }

    /// Gives the sound up, if `window` holds it: a window that stopped, closed
    /// or lost its device leaves the sound for whichever window asks next.
    pub(crate) fn release(cx: &mut App, window: EntityId) {
        Self::edit(cx, |owner| {
            if owner.holder == Some(window) {
                owner.holder = None;
            }
        });
    }

    /// Whether `window` is the window the sound belongs to.
    pub(crate) fn owned_by(cx: &App, window: EntityId) -> bool {
        cx.try_global::<Self>()
            .is_none_or(|owner| owner.holder == Some(window))
    }

    /// Runs `edit` over the owner and tells every window when the owner changed,
    /// and nothing when it did not.
    fn edit(cx: &mut App, edit: impl FnOnce(&mut Self)) {
        let mut owner = cx.try_global::<Self>().copied().unwrap_or_default();
        let held = owner.holder;
        edit(&mut owner);
        if owner.holder != held {
            cx.set_global(owner);
        }
    }
}

/// What the box should do about the sound on this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Plan {
    /// Nothing moves: the song that plays is the scene on the stage.
    Idle,
    /// The scene's score is wanted and nothing is decoding it yet.
    Ask(Scene),
    /// Nothing should play, and a song is.
    Stop,
}

/// The score the box asked for and has not been answered on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Decoding {
    /// The open that asked, so an answer never lands in another box.
    open: u64,
    /// The song within the open: an answer for an older one is dropped.
    generation: u64,
    /// The scene the score is the score of.
    pub(crate) scene: Scene,
}

/// The About box's music for one open: the stream, the song playing, and the
/// generation a decode is stamped with.
pub(crate) struct Music {
    /// The worker and its device, opened by the first song and given back when
    /// the box closes.
    stream: Stream,
    /// The scene whose score is playing, and the song the box's clock reads.
    song: Option<(Scene, Song)>,
    /// The decode asked for and not answered yet.
    decoding: Option<Decoding>,
    /// One per song asked for this open.
    generation: u64,
    /// How many scores this open has decoded, which is what "nothing is decoded
    /// before the reader asks" is held to.
    decoded: u64,
    /// Whether this process plays no sound at all.
    silent: bool,
}

impl Music {
    /// A box that has asked for nothing: no worker, no device and no song.
    pub(crate) fn new() -> Self {
        Self {
            stream: Stream::new(),
            song: None,
            decoding: None,
            generation: 0,
            decoded: 0,
            // A test build is not a reader's process: it plays nothing itself,
            // and the box in it behaves as a box whose reader may ask.
            silent: !cfg!(test) && spaceport_sound::muted(),
        }
    }

    /// Whether this process plays no sound at all: `HERDR_DISABLE_SOUND`, say.
    /// The box's Music control says so and takes no press.
    pub(crate) fn silent(&self) -> bool {
        self.silent
    }

    /// The second the song has presented, which the animation clock follows
    /// while there is one, or `None` while nothing plays.
    pub(crate) fn heard(&self) -> Option<f64> {
        self.song.as_ref().map(|(_, song)| song.seconds())
    }

    /// What the box should do about the sound on this frame: the scene's score
    /// while the reader has music on, silence otherwise.
    pub(crate) fn plan(&self, session: &AboutSession) -> Plan {
        if session.music_off {
            return if self.song.is_some() {
                Plan::Stop
            } else {
                Plan::Idle
            };
        }
        let scene = session.scene;
        if self
            .song
            .as_ref()
            .is_some_and(|(playing, _)| *playing == scene)
        {
            return Plan::Idle;
        }
        if self.decoding.is_some_and(|pending| pending.scene == scene) {
            return Plan::Idle;
        }
        Plan::Ask(scene)
    }

    /// Stops the song that plays, if one does. The box hears it fade out; the
    /// generation goes on, so a decode still in flight is for a song nobody
    /// wants any more.
    pub(crate) fn stop(&mut self) {
        if let Some((_, song)) = self.song.take() {
            song.stop();
        }
        if self.decoding.take().is_some() {
            self.generation += 1;
        }
    }

    /// Asks for `scene`'s score for the open `open`, which is the one decode this
    /// open is waiting on.
    pub(crate) fn ask(&mut self, scene: Scene, open: u64) -> Decoding {
        self.stop();
        self.generation += 1;
        self.decoded += 1;
        let pending = Decoding {
            open,
            generation: self.generation,
            scene,
        };
        self.decoding = Some(pending);
        pending
    }

    /// Takes the answer to `pending`, or answers `false` when the box has moved
    /// on: an answer for another song, another open or a closed box releases its
    /// score and nothing else.
    pub(crate) fn take(&mut self, pending: Decoding) -> bool {
        if self.decoding != Some(pending) {
            return false;
        }
        self.decoding = None;
        true
    }

    /// Plays `score` for `pending`'s scene from `at` seconds of the box's own
    /// clock, so the picture and the score are one phase, at `volume` percent.
    /// Answers whether the sound took it.
    pub(crate) fn play(
        &mut self,
        pending: Decoding,
        score: Arc<Loop>,
        at: f64,
        volume: u8,
    ) -> bool {
        let Some(song) = self.stream.play(score, at, volume) else {
            return false;
        };
        self.song = Some((pending.scene, song));
        true
    }

    /// Plays the song at `volume` percent from now on. A song that is not playing
    /// yet plays at the level it is asked for when it starts.
    pub(crate) fn set_volume(&self, volume: u8) {
        self.stream.set_volume(volume);
    }

    /// The fault the device reported since the last frame, if any: the box clears
    /// the consent it gave and says so.
    pub(crate) fn fault(&self) -> Option<spaceport_sound::music::Fault> {
        self.stream.take_fault()
    }

    /// Stops the song and gives the device back: what closing the box does, on
    /// the same route as the stage's picture.
    pub(crate) fn close(&mut self) {
        self.stop();
        self.stream = Stream::new();
    }

    /// How many scores this open has decoded, which is zero until the reader
    /// asks for sound.
    #[cfg(test)]
    pub(crate) fn decoded(&self) -> u64 {
        self.decoded
    }

    /// The decode this open is waiting on, which a test answers in place of the
    /// one it asked for.
    #[cfg(test)]
    pub(crate) fn pending(&self) -> Option<Decoding> {
        self.decoding
    }

    /// Presents `frames` of the song, as a device would, so a test reads the
    /// box's clock against the sound without a device.
    #[cfg(test)]
    pub(crate) fn present(&self, frames: u64) {
        if let Some((_, song)) = &self.song {
            song.present(frames);
        }
    }

    /// Reports `fault` as the device would, so a test reads the box's answer to a
    /// device that failed without one failing.
    #[cfg(test)]
    pub(crate) fn fail(&self, fault: spaceport_sound::music::Fault) {
        self.stream.fail(fault);
    }

    /// What this open has been asked to play, for the tests that hold the box to
    /// the second it asked for.
    #[cfg(test)]
    pub(crate) fn asked(&self) -> &[spaceport_sound::music::Asked] {
        self.stream.asked()
    }

    /// The levels this open set while a song played, for the tests that hold the
    /// volume row to the sound.
    #[cfg(test)]
    pub(crate) fn levels(&self) -> Vec<u8> {
        self.stream.levels()
    }
}

impl SpaceportWindow {
    /// Watches the app's one sound, so a window that takes it turns this box's
    /// toggle off.
    pub(crate) fn observe_about_music(cx: &mut Context<Self>) -> Subscription {
        cx.observe_global::<Owner>(|this, cx| {
            if this.menu.page == Some(Page::About) {
                this.revoke_about_music(cx);
            }
        })
    }

    /// Gives the sound up when another window has taken it: the toggle says off
    /// and the song fades out, and the picture carries on from where it was
    /// showing.
    fn revoke_about_music(&mut self, cx: &mut Context<Self>) {
        if Owner::owned_by(cx, cx.entity_id()) || self.about.music_off {
            return;
        }
        let heard = self.about_music.heard();
        self.about_music.stop();
        self.about.stop_music(heard);
        cx.notify();
    }

    /// The Music control, which is the reader's consent: pressing it on takes the
    /// app's one sound for this window, and pressing it off stops the song and
    /// leaves the picture at the phase it was showing. A process that plays no
    /// sound takes neither press, and its control says so.
    pub(super) fn toggle_about_music(&mut self, cx: &mut Context<Self>) {
        let window = cx.entity_id();
        if self.about.music_off {
            if !self.about.sound {
                return;
            }
            self.about.start_music();
            Owner::take(cx, window);
        } else {
            let heard = self.about_music.heard();
            self.about.stop_music(heard);
            self.about_music.stop();
            Owner::release(cx, window);
        }
        cx.notify();
    }

    /// Sets the level the box's music plays at, and the song that is playing with
    /// it. The level is the box's own: nothing else about the picture moves, and
    /// nothing is saved.
    pub(super) fn set_about_volume(&mut self, volume: u8, cx: &mut Context<Self>) {
        self.about.set_volume(volume);
        self.about_music.set_volume(self.about.volume);
        cx.notify();
    }

    /// Moves the level one [`VOLUME_STEP`](super::session::VOLUME_STEP) up or down:
    /// what the volume row's arrow keys do while the row holds them.
    pub(super) fn step_about_volume(&mut self, up: bool, cx: &mut Context<Self>) {
        self.about.step_volume(up);
        self.about_music.set_volume(self.about.volume);
        cx.notify();
    }

    /// Brings the sound in line with the box, once a frame: what the device
    /// reported, and the score of the scene on the stage while the reader has
    /// music on.
    pub(crate) fn follow_about_music(&mut self, cx: &mut Context<Self>) {
        // A hidden window is silent: nothing is asked for while nobody is
        // looking, and the box asks again when it is shown.
        if self.menu.page != Some(Page::About) || self.about.hidden {
            return;
        }
        let window = cx.entity_id();
        if self.about_music.fault().is_some() {
            // A device that failed is consent withdrawn: the box says why, keeps
            // drawing, and asks for nothing again until the reader does.
            let heard = self.about_music.heard();
            self.about.music_stopped(Stopped::Device, heard);
            self.about_music.stop();
            Owner::release(cx, window);
            cx.notify();
        }
        match self.about_music.plan(&self.about) {
            Plan::Idle => {}
            Plan::Stop => self.about_music.stop(),
            Plan::Ask(scene) => {
                let pending = self.about_music.ask(scene, self.about.token());
                self.decode_about_song(pending, cx);
            }
        }
    }

    /// Decodes the score `pending` names off the UI thread. Nothing reads a
    /// module's bytes before the reader asks for sound, and nothing decodes on
    /// the thread that draws.
    fn decode_about_song(&mut self, pending: Decoding, cx: &mut Context<Self>) {
        let bytes = pending.scene.score();
        let decode = cx.background_spawn(async move { spaceport_sound::tracker::decode(bytes) });
        cx.spawn(async move |view, cx| {
            let decoded = decode.await;
            let _ = view.update(cx, |view, cx| view.finish_about_song(pending, decoded, cx));
        })
        .detach();
    }

    /// The score `pending` asked for: the song plays from the second the picture
    /// shows, so the two are one phase, or the box says why it cannot. An answer
    /// that arrives after the box has moved on — another scene, another consent,
    /// another open, a close — releases its score and nothing else.
    pub(super) fn finish_about_song(
        &mut self,
        pending: Decoding,
        decoded: Result<Loop, spaceport_sound::tracker::Error>,
        cx: &mut Context<Self>,
    ) {
        if self.menu.page != Some(Page::About) || pending.open != self.about.token() {
            return;
        }
        if !self.about_music.take(pending) {
            return;
        }
        let window = cx.entity_id();
        match decoded {
            Ok(score) => {
                let at = self.about.scene_time.seconds();
                let volume = self.about.volume;
                if !self.about_music.play(pending, Arc::new(score), at, volume) {
                    self.about.music_stopped(Stopped::Device, None);
                    Owner::release(cx, window);
                }
            }
            Err(error) => {
                tracing::warn!(%error, "About score did not decode");
                self.about.music_stopped(Stopped::Score, None);
                Owner::release(cx, window);
            }
        }
        cx.notify();
    }
}
