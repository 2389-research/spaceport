//! The About box's own state for as long as it is open: which route the box
//! draws, the scene the stage shows and the treatment it is shown in, and what
//! the reader has done to it. One session per open, replaced when the box opens
//! again, so no fact about one open — a copy's outcome, an expansion, a reading
//! position — leaks into the next.
//!
//! The session is a value: the painter reads it and the page's key handler
//! writes it. It holds no GPUI handle and starts no job, so a test can pose any
//! state it likes without a window.
//!
//! The session owns the box's two clocks: the scene's own seconds, which every
//! drawing pass reads, and the module's playhead, which the music resumes from.
//! A frame of the window hands both the seconds it has run, and the second the
//! song has presented when one is playing ([`tick`]); the session never reads a
//! clock itself, so a test poses time instead of waiting for it.
//!
//! Every open takes a fresh [`AboutSession::token`]. Work started under one
//! open carries the token it started with, so it can tell it is looking at a
//! session that has closed.
//!
//! [`tick`]: AboutSession::tick

use super::catalog::Scene;
use super::demos::Demo;
use super::model::{Mode, Model};
use crate::i18n::fl;
use gpui::ScrollHandle;
use spaceport_sound::MAX_VOLUME;
use spaceport_sound::music::START_VOLUME;
use std::sync::atomic::{AtomicU64, Ordering};

/// Bumped by every open, so two opens of the box never share a token.
static OPENS: AtomicU64 = AtomicU64::new(0);

/// How far one press of the volume row, one arrow key or one step of a drag
/// moves the box's own music: a twentieth of the range, so the whole of it is
/// twenty presses and every level the reference's slider can name is on the grid
/// its 45% start sits on.
pub(crate) const VOLUME_STEP: u8 = 5;

// keep-sorted start
/// The box's scene clock and its module clock: the seconds a drawing has run
/// and the playhead the music resumes from. Both start at zero on an open and
/// on a selection, and both stop while the box is hidden.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Clock {
    seconds: f64,
}

/// One control the transport row offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Control {
    Expand,
    Music,
    Next,
    Options,
    Pause,
    Picker,
    Previous,
    Volume,
}

/// What the last copy of the version did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Copy {
    /// The platform clipboard took the version.
    Copied,
    /// It refused it: the version is marked so the reader can select it.
    Failed,
    /// Nothing has been copied this open.
    #[default]
    Idle,
}

/// One stop of the page's keyboard, in the order Tab walks them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Copy,
    Expand,
    FullColor,
    GroundDark,
    GroundLight,
    Lettering,
    License,
    Mono,
    Music,
    Next,
    Notices,
    Ok,
    Options,
    Pause,
    Picker,
    Pixel,
    Previous,
    Repository,
    Tint,
    Upstream,
    Vector,
    Volume,
    Website,
}

/// The two panels the stage can preview the artwork on: the local light and dark
/// preview, which changes the drawing and leaves the document alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Ground {
    #[default]
    Dark,
    Light,
}

/// The two treatments the stage can draw in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Style {
    #[default]
    Vector,
    Pixel,
}

/// How the box draws its document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// The 1.0 layout: a live stage in a box of its own, the transport under
    /// it, the reading area, and the footer. The ordinary route.
    Document,
    /// The animated overlay the box has always drawn: the demo's canvas behind
    /// the NFO and the marquee riding over it. A development build's QA route,
    /// asked for by [`super::scene::CLASSIC`].
    Legacy,
    /// The credits alone, with no stage at all: where a build that cannot draw
    /// the stage falls back to. Slice 1 defines the seam; nothing selects it.
    Plain,
}

/// The colour the Tint palette draws its marks in: the kit's own neutral white,
/// which its lift mixes a dark tint toward, and the colour the options show in
/// the Tint's swatch.
pub(crate) const TINT: u32 = 0xf8_f8_f8;

/// The three palettes the display options offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Palette {
    #[default]
    FullColor,
    Mono,
    Tint,
}

/// Why the box's music stopped by itself, which the box says in its own words
/// and never retries on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stopped {
    /// The audio device would not open, or went away under the stream.
    Device,
    /// The scene's score would not decode.
    Score,
}
// keep-sorted end

impl Stopped {
    /// The message the box shows for this: one line, in the footer's own words
    /// rather than a row of its own, so nothing moves and nothing waits.
    pub(crate) fn message(self) -> String {
        match self {
            Self::Device => fl!("about-music-device"),
            Self::Score => fl!("about-music-score"),
        }
    }
}

impl Control {
    /// Every control the transport row offers, in the order it draws them.
    pub(crate) const ALL: [Self; 8] = [
        Self::Previous,
        Self::Picker,
        Self::Next,
        Self::Pause,
        Self::Options,
        Self::Expand,
        Self::Music,
        Self::Volume,
    ];

    /// The controls the row draws as one glyph each: every control but the
    /// picker, which draws a name beside its caret, and the volume row, which
    /// draws a track and a thumb.
    pub(crate) const GLYPHS: usize = Self::ALL.len() - 2;

    /// Whether the stage can honour this control. The arrows and the picker
    /// choose a scene the live stage draws, motion pauses it, and the options and
    /// the expansion are the page's own surfaces, so they always act. Music needs
    /// a process that may play a sound at all, and the volume row needs a song to
    /// set the level of: both say so where they cannot.
    pub(crate) fn enabled(self, session: &AboutSession) -> bool {
        match self {
            Self::Music => session.sound,
            Self::Volume => !session.music_off,
            _ => true,
        }
    }
}

impl Field {
    /// The stops a stop of the page's keyboard keeps while the stage has the
    /// box: the transport's own controls and OK, with the document out of
    /// reach.
    pub(crate) const EXPANDED: [Self; 3] = [Self::Options, Self::Expand, Self::Ok];

    /// The stops the display options hold while they are over the artwork: what
    /// the stage draws and how it draws it, in the order the panel lists them.
    pub(crate) const OPTIONS: [Self; 8] = [
        Self::FullColor,
        Self::Mono,
        Self::Tint,
        Self::Vector,
        Self::Pixel,
        Self::Lettering,
        Self::GroundDark,
        Self::GroundLight,
    ];

    /// The debug selector of the control this stop holds, so the painter can
    /// ring it and a test can find it.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Copy => "about-version",
            Self::Expand => "about-expand",
            Self::FullColor => "about-palette-full-color",
            Self::GroundDark => "about-preview-dark",
            Self::GroundLight => "about-preview-light",
            Self::Lettering => "about-lettering",
            Self::License => "about-license",
            Self::Mono => "about-palette-mono",
            Self::Music => "about-music",
            Self::Next => "about-next",
            Self::Notices => "about-notices",
            Self::Ok => "about-close",
            Self::Options => "about-display-options",
            Self::Pause => "about-pause",
            Self::Picker => "about-picker",
            Self::Pixel => "about-style-pixel",
            Self::Previous => "about-previous",
            Self::Repository => "about-repository",
            Self::Tint => "about-palette-tint",
            Self::Upstream => "about-upstream-repository",
            Self::Vector => "about-style-vector",
            Self::Volume => "about-volume",
            Self::Website => "about-website",
        }
    }

    /// The address this stop opens, for the stops that are links: the same
    /// address the row behind it opens with the pointer.
    pub(crate) fn url(self) -> Option<&'static str> {
        match self {
            Self::License => Some(super::LICENSE_URL),
            Self::Notices => Some(super::NOTICE),
            Self::Repository => Some(super::REPOSITORY),
            Self::Upstream => Some(super::UPSTREAM_REPOSITORY),
            Self::Website => Some(super::WEBSITE),
            Self::Copy
            | Self::Expand
            | Self::FullColor
            | Self::GroundDark
            | Self::GroundLight
            | Self::Lettering
            | Self::Mono
            | Self::Music
            | Self::Next
            | Self::Ok
            | Self::Options
            | Self::Pause
            | Self::Picker
            | Self::Pixel
            | Self::Previous
            | Self::Tint
            | Self::Vector
            | Self::Volume => None,
        }
    }

    /// The transport control this stop holds, for the stops the row draws.
    pub(crate) fn control(self) -> Option<Control> {
        match self {
            Self::Expand => Some(Control::Expand),
            Self::Music => Some(Control::Music),
            Self::Next => Some(Control::Next),
            Self::Options => Some(Control::Options),
            Self::Pause => Some(Control::Pause),
            Self::Picker => Some(Control::Picker),
            Self::Previous => Some(Control::Previous),
            Self::Volume => Some(Control::Volume),
            Self::Copy
            | Self::FullColor
            | Self::GroundDark
            | Self::GroundLight
            | Self::Lettering
            | Self::License
            | Self::Mono
            | Self::Notices
            | Self::Ok
            | Self::Pixel
            | Self::Repository
            | Self::Tint
            | Self::Upstream
            | Self::Vector
            | Self::Website => None,
        }
    }

    /// Whether Tab stops here: a control the stage cannot honour keeps no stop,
    /// because a stop that does nothing is a stop that lies.
    pub(crate) fn available(self, session: &AboutSession) -> bool {
        self.control()
            .is_none_or(|control| control.enabled(session))
    }

    /// Every stop of the page's keyboard, in the order Tab walks them: the
    /// transport's row from its left, the copy affordance, every link and OK.
    pub(crate) const ALL: [Self; 15] = [
        Self::Previous,
        Self::Picker,
        Self::Next,
        Self::Pause,
        Self::Options,
        Self::Expand,
        Self::Music,
        Self::Volume,
        Self::Copy,
        Self::Repository,
        Self::Website,
        Self::Upstream,
        Self::License,
        Self::Notices,
        Self::Ok,
    ];
}

impl Ground {
    /// Both panels, in the order the options offer them.
    pub(crate) const ALL: [Self; 2] = [Self::Dark, Self::Light];

    /// The panel's own name, as the options word it.
    pub(crate) fn name(self) -> String {
        match self {
            Self::Dark => fl!("about-ground-dark"),
            Self::Light => fl!("about-ground-light"),
        }
    }
}

impl Palette {
    /// Every palette the options offer, in the order the reference lists them.
    pub(crate) const ALL: [Self; 3] = [Self::FullColor, Self::Mono, Self::Tint];

    /// The palette's own name, as the options row words it.
    pub(crate) fn name(self) -> String {
        match self {
            Self::FullColor => fl!("about-palette-full-color"),
            Self::Mono => fl!("about-palette-mono"),
            Self::Tint => fl!("about-palette-tint"),
        }
    }
}

impl Clock {
    /// The seconds the clock has run.
    pub(crate) fn seconds(self) -> f64 {
        self.seconds
    }

    /// A clock at zero: what a new picture starts from.
    fn restart(&mut self) {
        self.seconds = 0.;
    }

    /// The clock `seconds` further on, if that is time at all.
    fn advance(&mut self, seconds: f64) {
        if seconds.is_finite() && seconds > 0. {
            self.seconds += seconds;
        }
    }

    /// Moves the clock to `seconds`, if that is time at all: what the box does
    /// when the sound, rather than a frame of its own, says where the picture
    /// is.
    fn set(&mut self, seconds: f64) {
        if seconds.is_finite() && seconds >= 0. {
            self.seconds = seconds;
        }
    }
}

impl Style {
    /// Both treatments, in the order the options offer them.
    pub(crate) const ALL: [Self; 2] = [Self::Vector, Self::Pixel];

    /// The treatment's own name, as the options row words it.
    pub(crate) fn name(self) -> String {
        match self {
            Self::Vector => fl!("about-style-vector"),
            Self::Pixel => fl!("about-style-pixel"),
        }
    }
}

/// Everything a window knows about the open box.
#[derive(Clone)]
pub(crate) struct AboutSession {
    /// What the last copy of the version did this open.
    pub(crate) copy: Copy,
    /// The demo the legacy route paints. Picked once an open, so a redraw never
    /// changes the scene under the reader.
    pub(crate) demo: Demo,
    /// Whether the stage fills the box for a closer look at the artwork.
    pub(crate) expanded: bool,
    /// The stop the document's keyboard held when the stage took the box, so
    /// returning from the expansion gives it back.
    expanded_from: Option<Field>,
    /// The stop of the page's keyboard that holds it.
    pub(crate) focused: Field,
    /// The panel the stage previews the artwork on.
    pub(crate) ground: Ground,
    /// Whether the window is hidden, minimized or wholly covered. Both clocks
    /// are suspended while it is, and drawing asks for nothing.
    pub(crate) hidden: bool,
    /// Whether the artwork draws its decorative lettering.
    pub(crate) lettering: bool,
    /// The module's playhead: what playing music resumes from. It runs while
    /// the music does, whatever the drawing is doing, and a song that is playing
    /// is where it points.
    pub(crate) module_time: Clock,
    /// B1's generative model: the seed this open drew, the impulses the pointer
    /// left on the art and the residue a switch carried, or the baseline, which
    /// holds none of them. The box's clocks, selections and pointer are what feed
    /// and age it, and the stage draws what [`Self::present`] and [`Self::point_at`]
    /// hand it.
    pub(crate) model: Model,
    /// Whether the Music control reads off: the box opened silent, or the reader
    /// turned the sound off, or it stopped by itself.
    pub(crate) music_off: bool,
    /// The token this open holds; see [`Self::token`].
    open: u64,
    /// Whether the display options surface is open.
    pub(crate) options: bool,
    /// The stop the page held when the options took the keyboard, so dismissing
    /// them gives it back.
    options_from: Option<Field>,
    /// The palette the display options name.
    pub(crate) palette: Palette,
    /// Whether the reader paused the motion of the artwork, which is the scene
    /// clock's own state rather than the music's.
    pub(crate) paused: bool,
    /// Whether the numbered scene menu is open over the artwork.
    pub(crate) picker: bool,
    /// The reading area's own scroll position. It lives here rather than in the
    /// element so an expansion, which takes the document off the panel, comes
    /// back to the row the reader left it on.
    pub(crate) reading: ScrollHandle,
    /// Whether the host asks for reduced motion, as the window last read it.
    /// The box answers with the composed still its PRD asks for: the scene clock
    /// holds where it is while this is set, and the music is the reader's as it
    /// was.
    pub(crate) reduced: bool,
    /// How the box draws its document.
    pub(crate) route: Route,
    /// The scene the stage shows.
    pub(crate) scene: Scene,
    /// The scene's own seconds: the instant every drawing pass reads.
    pub(crate) scene_time: Clock,
    /// Whether this process may play a sound at all: `HERDR_DISABLE_SOUND` and a
    /// test run say it may not, and the Music control says so rather than
    /// offering a sound nothing would play.
    pub(crate) sound: bool,
    /// Why the music stopped by itself, until the box is asked for sound again.
    pub(crate) stopped: Option<Stopped>,
    /// The treatment the stage draws in.
    pub(crate) style: Style,
    /// The level About's music plays at, as a percent of its own level: the
    /// reader's own, local to the box, and never saved.
    pub(crate) volume: u8,
}

impl Default for AboutSession {
    fn default() -> Self {
        Self {
            copy: Copy::Idle,
            demo: Demo::Starfield,
            expanded: false,
            expanded_from: None,
            focused: Field::Ok,
            ground: Ground::default(),
            hidden: false,
            lettering: true,
            module_time: Clock::default(),
            model: Model::default(),
            music_off: true,
            open: 0,
            options: false,
            options_from: None,
            palette: Palette::default(),
            paused: false,
            picker: false,
            reading: ScrollHandle::default(),
            reduced: false,
            route: Route::Document,
            scene: Scene::OuterTrack,
            scene_time: Clock::default(),
            sound: true,
            stopped: None,
            style: Style::default(),
            volume: START_VOLUME,
        }
    }
}

impl AboutSession {
    /// The session one open of the box starts with: the route the development
    /// switch asked for, the demo it pinned, and the reference's defaults —
    /// Vector, the host theme, Full color, lettering on and sound off. Which
    /// scene the pins start is [`super::pick`]'s, and lands with the live stage.
    ///
    /// `reduced_motion` is the host's own setting, and a box that opens under it
    /// opens on a composed still: nothing of the scene's clock runs, though the
    /// reader may still ask for the score.
    pub(super) fn open(classic: bool, demo: Demo, focused: Field, reduced_motion: bool) -> Self {
        Self {
            demo,
            focused,
            model: Model::new(Mode::Baseline, reduced_motion),
            open: OPENS.fetch_add(1, Ordering::Relaxed) + 1,
            reduced: reduced_motion,
            route: if classic {
                Route::Legacy
            } else {
                Route::Document
            },
            ..Self::default()
        }
    }

    /// The token this open holds: different for every open of the box, even on
    /// the same scene, so late work can tell it outlived its session.
    pub(crate) fn token(&self) -> u64 {
        self.open
    }

    /// The scene the stage draws, in the words the transport names it: its slot,
    /// its name and the tempo its score runs at. This is what the picker
    /// announces whatever the row has room to draw of it.
    pub(crate) fn scene_label(&self) -> String {
        super::picker::label(self.scene)
    }

    /// The same without the tempo: the first thing a narrow row drops.
    pub(crate) fn scene_label_without_tempo(&self) -> String {
        super::picker::short_label(self.scene)
    }

    /// The slot alone: what the picker draws where even the scene's name does
    /// not fit, while the name it announces is still the whole of
    /// [`Self::scene_label`].
    pub(crate) fn slot_label(&self) -> String {
        super::picker::slot_label(self.scene)
    }

    /// The control the keyboard holds, when the transport holds it.
    pub(crate) fn focused_control(&self) -> Option<Control> {
        self.focused.control()
    }

    /// The stop Tab takes after this one, and Shift-Tab the one before. A
    /// surface over the artwork holds the keyboard while it is open: the options
    /// walk their own controls, and an expanded stage keeps only the transport
    /// and OK.
    pub(crate) fn step(&self, back: bool) -> Field {
        let stops: Vec<Field> = if self.options {
            Field::OPTIONS.to_vec()
        } else if self.expanded {
            Field::EXPANDED.to_vec()
        } else {
            Field::ALL
                .into_iter()
                .filter(|stop| stop.available(self))
                .collect()
        };
        let at = stops
            .iter()
            .position(|stop| *stop == self.focused)
            .unwrap_or(0);
        let count = stops.len();
        stops[if back {
            (at + count - 1) % count
        } else {
            (at + 1) % count
        }]
    }

    /// Expands the stage, or returns it to the document. Dismissing the options
    /// as it goes keeps one surface over the artwork at a time. A stop the
    /// document held is remembered while it is off the panel and given back on
    /// the return; the clocks are the reader's either way, so a look closer at
    /// the artwork costs no phase.
    pub(crate) fn toggle_expanded(&mut self) {
        self.expanded = !self.expanded;
        self.options = false;
        self.picker = false;
        if self.expanded {
            if !Field::EXPANDED.contains(&self.focused) {
                self.expanded_from = Some(self.focused);
                self.focused = Field::Expand;
            }
        } else if let Some(from) = self.expanded_from.take() {
            self.focused = from;
        }
    }

    /// Opens the display options over the artwork, or dismisses them. One
    /// surface at a time: the scene menu closes as this one opens, and the other
    /// way round. Opening takes the keyboard to the options' first control and
    /// dismissing gives back the stop the page held before them.
    pub(crate) fn toggle_options(&mut self) {
        if self.options {
            self.close_options();
            return;
        }
        self.options = true;
        self.picker = false;
        self.options_from = Some(self.focused);
        self.focused = Field::FullColor;
    }

    /// Dismisses the display options and gives the keyboard back to the stop
    /// that held it before them, so a reader who opened them mid-document keeps
    /// their place.
    fn close_options(&mut self) {
        self.options = false;
        if let Some(from) = self.options_from.take()
            && Field::ALL.contains(&from)
        {
            self.focused = from;
        }
    }

    /// Opens the numbered scene menu over the artwork, or dismisses it.
    pub(crate) fn toggle_picker(&mut self) {
        self.picker = !self.picker;
        if self.picker {
            self.options = false;
        }
    }

    /// Selects the scene the picker's number `number` names, the way the
    /// reference numbers them: 1 to 9 count up from the first, and 0 is the
    /// tenth, so the digits are a full keyboard without a tenth key.
    pub(crate) fn choose(&mut self, number: u8) -> bool {
        let at = if number == 0 {
            Scene::ALL.len() - 1
        } else {
            usize::from(number) - 1
        };
        match Scene::ALL.get(at).copied() {
            Some(scene) => self.select(scene),
            None => false,
        }
    }

    /// Copies `version` and records what came of it. `write` is the platform's
    /// clipboard: the box hands it the version alone, and a test poses one that
    /// refuses the write, which is the state the failure wording and the marked
    /// version are for.
    pub(crate) fn copy(&mut self, version: &str, write: impl FnOnce(&str) -> bool) -> Copy {
        self.copy = if write(version) {
            Copy::Copied
        } else {
            Copy::Failed
        };
        self.copy
    }

    /// The Escape stack, in the reference's order: dismiss the surface over the
    /// artwork (giving the keyboard back), then return from the expansion, and
    /// only then close the box.
    /// Answers whether this press was spent on the page.
    pub(crate) fn escape(&mut self) -> bool {
        if self.options {
            self.close_options();
            return true;
        }
        if self.picker {
            self.picker = false;
            return true;
        }
        if self.expanded {
            self.expanded = false;
            return true;
        }
        false
    }
}
/// The box's clocks and what moves them: the frame the window draws, the
/// visibility it has, and the reader's own selection, motion, treatment and
/// lettering. The window's frame hands [`AboutSession::tick`] the time, its
/// visibility observer asks [`AboutSession::hide`] or [`AboutSession::show`], and
/// the page's keys call the rest.
impl AboutSession {
    /// Moves the box's clocks on by `seconds` of the window's time, for the open
    /// `open` names, with `heard` the second the box's song has presented when
    /// one is playing. The scene clock runs while the box is not a still
    /// ([`Self::still`]), and the module clock while music would play; neither
    /// runs while the window is hidden or when the tick belongs to an open that
    /// has closed.
    ///
    /// A song that is playing is the clock the picture follows: while the music
    /// runs the box reads the seconds the device has presented rather than its
    /// own frames, so the picture and the score are one phase and the animation
    /// counts on across the score's loops. A still freezes every pixel even with
    /// the sound on, and resuming — a press of Pause, or the host's reduced
    /// motion going off — plays against the audio position: the picture catches
    /// up with what the reader has been hearing. With the music off it resumes
    /// from the frame it held, because a still advanced no clock at all.
    ///
    /// Answers whether either clock moved: with motion held and music on only
    /// the module clock does, so the answer is a clock fact, not a promise that
    /// the picture changed ([`Self::asks_for_picture`] is that one).
    pub(crate) fn tick(&mut self, open: u64, seconds: f64, heard: Option<f64>, slow: bool) -> bool {
        if open != self.open || self.hidden {
            return false;
        }
        // B1's model keeps its own clock — the visible seconds this open has run
        // — because what it ages is the picture's, whatever the scene's clock
        // and the song's playhead do. A still runs none of it and drops the
        // pointer's response, so nothing answers a paused or reduced box.
        if self.still() {
            self.model.hold();
        } else {
            self.model.advance(seconds);
        }
        if let Some(heard) = heard {
            self.module_time.set(heard);
            if self.still() {
                return true;
            }
            // Under QA slow motion the picture runs on the scaled motion clock
            // while the sound stays at its own speed; the phase diverges until
            // slow mode exits, as the reference says it may.
            if slow {
                self.scene_time.advance(seconds);
            } else {
                self.scene_time.set(heard);
            }
            return true;
        }
        let mut moved = false;
        if !self.still() {
            self.scene_time.advance(seconds);
            moved = true;
        }
        if !self.music_off {
            self.module_time.advance(seconds);
            moved = true;
        }
        moved
    }

    /// Suspends both clocks: the window went away, was minimized or was wholly
    /// covered, so nothing on the stage is being looked at.
    pub(crate) fn hide(&mut self) {
        self.hidden = true;
    }

    /// The window is back for the open `open`. The clocks resume only when the
    /// open that asked for them is still this one, so a request left over from
    /// a box that has closed resumes nothing. Answers whether they resume.
    pub(crate) fn show(&mut self, open: u64) -> bool {
        if open != self.open {
            return false;
        }
        self.hidden = false;
        !self.still() || !self.music_off
    }

    /// The host's own reduced motion, read every frame: a box that opens under
    /// it opens on a composed still, and one whose reader turns it on mid-play
    /// drops what B1's model was carrying. Enabling it clears the history, so the
    /// still it leaves shows no trace of what moved.
    pub(crate) fn reduce_motion(&mut self, reduced: bool) {
        if reduced && !self.reduced {
            self.model.clear();
        }
        self.reduced = reduced;
    }

    /// Whether the box holds a still: the reader paused the motion, or the host
    /// asks for reduced motion. The music is not part of it — a score may play
    /// under a still picture — and neither is the window being hidden, which
    /// suspends the clocks rather than holding a frame of them.
    pub(crate) fn still(&self) -> bool {
        self.paused || self.reduced
    }

    /// Whether the stage asks for a picture this frame: its look or its box moved
    /// (`stale`), or the scene clock ran (`clocked`).
    ///
    /// A still asks for the last two only. While it holds, the only clock running
    /// is the song's, and a song does not change the picture — so a paused or
    /// reduced box paints once, when it opens or when the look moves, and never
    /// once a second with the score.
    pub(crate) fn asks_for_picture(&self, clocked: bool, stale: bool) -> bool {
        stale || (clocked && !self.still())
    }

    /// One presented frame with the pointer over the art at `at`, or over nothing
    /// when it is outside the stage or over a surface the page opened: the window
    /// normalizes the pointer through the box the stage painted the art in. A call
    /// is one frame, so the response is sampled once a frame whatever the events
    /// that frame carried.
    pub(crate) fn point_at(&mut self, at: Option<super::model::Point>) {
        self.model.point_at(at);
    }

    /// The geometry the scene on the stage has drawn this frame, in the scene's
    /// own stable order, handed to B1's model so a committed switch can carry it
    /// into the next drawing. The window calls this once a presented frame, after
    /// the clock has moved and before the frame is asked for, so the tips a switch
    /// takes are the ones the reader is looking at.
    ///
    /// Deep Packet is the one scene presenting geometry so far — the tips of its
    /// twenty packets, which is the source of the one worked transition — so every
    /// other scene presents nothing and a switch leaves no residue behind it.
    pub(crate) fn present(&mut self) {
        // Baseline mode asks nothing of the geometry, so a box without B1
        // builds no tip list on any tick.
        if !self.model.generative() {
            return;
        }
        let tips = match self.scene {
            Scene::DeepPacket => super::render::packet::tips(self.scene_time.seconds() as f32),
            _ => Vec::new(),
        };
        self.model.present(&tips);
    }

    /// Selects `scene`. A new picture starts both clocks from zero; selecting
    /// the scene already on the stage is a no-op, so pressing its own number
    /// never restarts it. Pause, treatment, palette and lettering are the
    /// reader's and survive either way, and so is the age of any residue a
    /// previous switch carried: a quick switch takes no batch and resets no
    /// age. Answers whether the picture changed.
    pub(crate) fn select(&mut self, scene: Scene) -> bool {
        if scene == self.scene {
            return false;
        }
        // The scene leaving the stage is what B1's model counts a visit on, and
        // from what its last frame presented a committed switch takes residue.
        self.model.leave(self.scene);
        self.scene = scene;
        self.scene_time.restart();
        self.module_time.restart();
        true
    }

    /// Moves to the next scene in display order, or the previous one: what the
    /// arrows and the wrap the picker walks share.
    pub(crate) fn skip(&mut self, forward: bool) -> bool {
        self.select(self.scene.step(forward))
    }

    /// Turns the drawing's motion on or off. The music is not touched: a song
    /// already playing carries on through a motion pause.
    pub(crate) fn toggle_motion(&mut self) {
        self.paused = !self.paused;
    }

    /// Plays the box's music at `volume` percent, clamped to the loudest this
    /// process plays at.
    pub(crate) fn set_volume(&mut self, volume: u8) {
        self.volume = volume.min(MAX_VOLUME);
    }

    /// Moves the volume one [`VOLUME_STEP`] up or down, and no further than
    /// either end of its range.
    pub(crate) fn step_volume(&mut self, up: bool) {
        let stepped = if up {
            self.volume.saturating_add(VOLUME_STEP)
        } else {
            self.volume.saturating_sub(VOLUME_STEP)
        };
        self.set_volume(stepped);
    }

    /// The reader asked for sound: the box clears whatever it last said about
    /// the music stopping, and the song plays from the instant the picture
    /// shows.
    pub(crate) fn start_music(&mut self) {
        self.music_off = false;
        self.stopped = None;
    }

    /// The music is off, by the reader's choice or on its own: the picture keeps
    /// the phase it was showing, so the animation clock rebases on the second the
    /// box last heard. A paused picture keeps the instant the reader paused on.
    pub(crate) fn stop_music(&mut self, heard: Option<f64>) {
        self.music_off = true;
        // A still — the reader's pause or the host's reduced motion — keeps the
        // displayed phase: a stop does not jump the picture to the playhead.
        if self.still() {
            return;
        }
        if let Some(heard) = heard {
            self.scene_time.set(heard);
        }
    }

    /// The sound stopped by itself, and the box says why: consent goes with it,
    /// and nothing is retried until the reader asks again.
    pub(crate) fn music_stopped(&mut self, reason: Stopped, heard: Option<f64>) {
        // A reader who already turned the music off chose the stop; a fault
        // arriving after that is not news to put in the footer.
        let told = self.music_off;
        self.stop_music(heard);
        if !told {
            self.stopped = Some(reason);
        }
    }

    /// Swaps the treatment, Vector for Pixel and back, keeping the instant the
    /// drawing has reached.
    pub(crate) fn toggle_style(&mut self) {
        self.draw_as(match self.style {
            Style::Vector => Style::Pixel,
            Style::Pixel => Style::Vector,
        });
    }

    /// Draws the stage in `style`, keeping the instant it has reached and every
    /// other choice of the reader's.
    pub(crate) fn draw_as(&mut self, style: Style) {
        self.style = style;
    }

    /// Draws the stage in `palette`, keeping the instant it has reached.
    pub(crate) fn show_palette(&mut self, palette: Palette) {
        self.palette = palette;
    }

    /// Hides or shows the decorative lettering, and nothing else: the drawing,
    /// the clock and the palette are the reader's as they were.
    pub(crate) fn toggle_lettering(&mut self) {
        self.lettering = !self.lettering;
    }

    /// Previews the artwork on a light or a dark panel, which changes the drawing
    /// and nothing else: the clock, the treatment, the palette and the document
    /// are the reader's as they were.
    pub(crate) fn preview_on(&mut self, ground: Ground) {
        self.ground = ground;
    }
}

/// The level `fraction` of the way along the volume row names, snapped to the
/// step the keyboard moves by and clamped to the loudest this process plays.
/// The row's own pointer reads it, so a drag lands on the same levels the keys
/// do.
pub(crate) fn volume_at(fraction: f32) -> u8 {
    let step = f32::from(VOLUME_STEP);
    let level = fraction.clamp(0., 1.) * f32::from(MAX_VOLUME) / step;
    ((level.round() * step) as u8).min(MAX_VOLUME)
}
