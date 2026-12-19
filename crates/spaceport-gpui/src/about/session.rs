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
//! Every open takes a fresh [`AboutSession::token`]. Work started under one
//! open carries the token it started with, so it can tell it is looking at a
//! session that has closed.

use super::demos::Demo;
use crate::i18n::fl;
use gpui::ScrollHandle;
use std::sync::atomic::{AtomicU64, Ordering};

/// Bumped by every open, so two opens of the box never share a token.
static OPENS: AtomicU64 = AtomicU64::new(0);

// keep-sorted start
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
    License,
    Notices,
    Ok,
    Options,
    Repository,
    Upstream,
    Website,
}

/// One scene of the stage: which still it shows and what the picker calls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scene {
    OuterTrack,
}

/// The two treatments the stage can draw in. Slice 1's still is Vector, and the
/// options offer Pixel only once the renderer lands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Style {
    #[default]
    Vector,
    Pixel,
}

/// How the box draws its document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// The 1.0 layout: a still in its own clipped stage, the transport under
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

/// The three palettes the display options offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Palette {
    #[default]
    FullColor,
    Mono,
    Tint,
}
// keep-sorted end

impl Control {
    /// Every control the transport row draws, in the order it draws them.
    pub(crate) const ALL: [Self; 7] = [
        Self::Previous,
        Self::Picker,
        Self::Next,
        Self::Pause,
        Self::Options,
        Self::Expand,
        Self::Music,
    ];

    /// Whether the stage can honour this control. Only expansion and the
    /// display options surface need no renderer, so only they are offered: a
    /// play button over a still, or a music toggle that cannot play, would be a
    /// control that lies about what pressing it does. Slice 2 flips the rest on.
    pub(crate) fn enabled(self) -> bool {
        matches!(self, Self::Options | Self::Expand)
    }
}

impl Field {
    /// The debug selector of the control this stop holds, so the painter can
    /// ring it and a test can find it.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Copy => "about-version",
            Self::Expand => "about-expand",
            Self::License => "about-license",
            Self::Notices => "about-notices",
            Self::Ok => "about-close",
            Self::Options => "about-display-options",
            Self::Repository => "about-repository",
            Self::Upstream => "about-upstream-repository",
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
            Self::Copy | Self::Expand | Self::Ok | Self::Options => None,
        }
    }

    /// Every stop of the page's keyboard, in the order Tab walks them: the
    /// transport's two live controls, the copy affordance, every link and OK.
    /// The controls the still cannot honour keep no stop, because a stop that
    /// does nothing is a stop that lies.
    pub(crate) const ALL: [Self; 9] = [
        Self::Options,
        Self::Expand,
        Self::Copy,
        Self::Repository,
        Self::Website,
        Self::Upstream,
        Self::License,
        Self::Notices,
        Self::Ok,
    ];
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

impl Scene {
    /// Every scene the picker can land on, in display order.
    pub(crate) const ALL: [Self; 1] = [Self::OuterTrack];

    /// The scene's place in the picker's numbering, from one.
    pub(crate) fn slot(self) -> u8 {
        match self {
            Self::OuterTrack => 1,
        }
    }

    /// The scene's name. Demo data: the same word in every language, like the
    /// greetz' tool names.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::OuterTrack => "Outer Track", // i18n: data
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
    /// Whether the stage fills the box for a closer look at the still.
    pub(crate) expanded: bool,
    /// The stop of the page's keyboard that holds it.
    pub(crate) focused: Field,
    /// Whether the still draws its decorative lettering.
    pub(crate) lettering: bool,
    /// Whether the Music control reads off. Sound is slice 5's; nothing plays.
    pub(crate) music_off: bool,
    /// The token this open holds; see [`Self::token`].
    open: u64,
    /// Whether the display options surface is open.
    pub(crate) options: bool,
    /// The palette the display options name.
    pub(crate) palette: Palette,
    /// Whether the reader paused the still. Nothing moves either way; this only
    /// records the intent slice 2's renderer resumes from.
    pub(crate) paused: bool,
    /// The reading area's own scroll position. It lives here rather than in the
    /// element so an expansion, which takes the document off the panel, comes
    /// back to the row the reader left it on.
    pub(crate) reading: ScrollHandle,
    /// How the box draws its document.
    pub(crate) route: Route,
    /// The still the stage shows.
    pub(crate) scene: Scene,
    /// The treatment the stage draws in.
    pub(crate) style: Style,
}

impl Default for AboutSession {
    fn default() -> Self {
        Self {
            copy: Copy::Idle,
            demo: Demo::Starfield,
            expanded: false,
            focused: Field::Ok,
            lettering: true,
            music_off: true,
            open: 0,
            options: false,
            palette: Palette::default(),
            paused: false,
            reading: ScrollHandle::default(),
            route: Route::Document,
            scene: Scene::OuterTrack,
            style: Style::default(),
        }
    }
}

impl AboutSession {
    /// The session one open of the box starts with: the route the development
    /// switch asked for, the demo it pinned, and the reference's defaults —
    /// Vector, the host theme, Full color, lettering on and sound off.
    pub(super) fn open(classic: bool, demo: Demo, focused: Field) -> Self {
        Self {
            demo,
            focused,
            open: OPENS.fetch_add(1, Ordering::Relaxed) + 1,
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

    /// The still the transport's picker names, in the words it names it: the
    /// slot, the scene, and the fact that what the stage shows does not move.
    pub(crate) fn still_label(&self) -> String {
        fl!(
            "about-transport-still",
            slot = format!("{:02}", self.scene.slot()),
            total = format!("{:02}", Scene::ALL.len()),
            scene = self.scene.name()
        )
    }

    /// The control the keyboard holds, when the transport holds it.
    pub(crate) fn focused_control(&self) -> Option<Control> {
        match self.focused {
            Field::Expand => Some(Control::Expand),
            Field::Options => Some(Control::Options),
            _ => None,
        }
    }

    /// The stop Tab takes after this one, and Shift-Tab the one before. With
    /// the box expanded the document is out of reach, so only the transport and
    /// OK keep a stop.
    pub(crate) fn step(&self, back: bool) -> Field {
        let stops: Vec<Field> = if self.expanded {
            vec![Field::Options, Field::Expand, Field::Ok]
        } else {
            Field::ALL.to_vec()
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
    /// as it goes keeps one surface over the artwork at a time.
    pub(crate) fn toggle_expanded(&mut self) {
        self.expanded = !self.expanded;
        self.options = false;
    }

    /// Opens the display options over the artwork, or dismisses them.
    pub(crate) fn toggle_options(&mut self) {
        self.options = !self.options;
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

    /// The Escape stack, in the reference's order: dismiss the options, then
    /// return from the expansion, and only then close the box. Answers whether
    /// this press was spent on the page.
    pub(crate) fn escape(&mut self) -> bool {
        if self.options {
            self.options = false;
            return true;
        }
        if self.expanded {
            self.expanded = false;
            return true;
        }
        false
    }
}
