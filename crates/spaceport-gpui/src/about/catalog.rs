//! The ten scenes the stage draws, typed: what each one is called, the slug a
//! QA pin names it by, the module that goes with it and the tempo it runs at.
//!
//! The kit's `spec/scenes.json` is compiled in verbatim and is the one source
//! of these facts; the enum carries them in display order so the picker, the
//! score and the drawings can read a scene without a lookup at run time. Three
//! of a scene's identifiers are deliberately different numbers, and this module
//! never lets one stand in for another:
//!
//! - the **picker number** is the scene's place in the menu, from one, which is
//!   what the reader sees (`01 Outer Track`);
//! - the **renderer id** is field.c's `switch` arm that draws it, which is the
//!   family of inks and the base row of the Pixel plate;
//! - the **module** is the tracker file the scene was written with, which
//!   names no picture at all.
//!
//! The spec lists its ten scenes in picker order while scene 01 is drawn by
//! renderer 9 — the spec's one wrap, `(picker + 8) % 10`, which
//! [`Scene::renderer`] carries from the file rather than recomputing.
//!
//! The legacy five of [`super::demos`] sit beside this catalog rather than
//! under it: they are demos of the overlay the box drew before the 1.0 layout,
//! not scenes of the pool the stage walks.

use serde::Deserialize;

/// The kit's `spec/scenes.json`, compiled in verbatim. The table below is what
/// the stage reads, so no scene costs a parse at run time; this copy is what
/// the tests hold that table to.
#[allow(
    dead_code,
    reason = "2026-12-19: compiled in for the tests that hold the table to the spec"
)]
pub(in crate::about) const SPEC: &str = include_str!("scenes.json");

// In picker order: the menu's numbering, the score's tracks and the stills all
// read this order, so the list is display order rather than alphabetical.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scene {
    OuterTrack,
    LastExit,
    ChromeRelay,
    BadSector,
    SeaOfRam,
    BurnRate,
    LiquidSignal,
    SpriteRider,
    DeepPacket,
    BounceTest,
}

/// What the catalog says about one scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SceneEntry {
    /// The tempo the scene's score runs at, in beats a minute.
    pub(crate) bpm: f32,
    /// The tracker module the scene was written with, by asset path.
    pub(crate) module: &'static str,
    /// The name the picker lists, which is data in every language: the scenes
    /// are titles, like the greetz' tool names.
    pub(crate) name: &'static str,
    /// The renderer id field.c draws the scene at.
    pub(crate) renderer: usize,
    /// The slug a QA pin names the scene by.
    pub(crate) slug: &'static str,
}

/// The ten entries, in picker order, as the kit's spec lists them.
const ENTRIES: [SceneEntry; 10] = [
    SceneEntry {
        bpm: 116.,
        module: "music/10.mod",
        name: "Outer Track", // i18n: data
        renderer: 9,
        slug: "outer-track",
    },
    SceneEntry {
        bpm: 132.,
        module: "music/01.mod",
        name: "Last Exit", // i18n: data
        renderer: 0,
        slug: "last-exit",
    },
    SceneEntry {
        bpm: 145.,
        module: "music/02.mod",
        name: "Chrome Relay", // i18n: data
        renderer: 1,
        slug: "chrome-relay",
    },
    SceneEntry {
        bpm: 158.,
        module: "music/03.mod",
        name: "Bad Sector", // i18n: data
        renderer: 2,
        slug: "bad-sector",
    },
    SceneEntry {
        bpm: 120.,
        module: "music/04.mod",
        name: "Sea of RAM", // i18n: data
        renderer: 3,
        slug: "sea-of-ram",
    },
    SceneEntry {
        bpm: 150.,
        module: "music/05.mod",
        name: "Burn Rate", // i18n: data
        renderer: 4,
        slug: "burn-rate",
    },
    SceneEntry {
        bpm: 128.,
        module: "music/06.mod",
        name: "Liquid Signal", // i18n: data
        renderer: 5,
        slug: "liquid-signal",
    },
    SceneEntry {
        bpm: 162.,
        module: "music/07.mod",
        name: "Sprite Rider", // i18n: data
        renderer: 6,
        slug: "sprite-rider",
    },
    SceneEntry {
        bpm: 140.,
        module: "music/08.mod",
        name: "Deep Packet", // i18n: data
        renderer: 7,
        slug: "deep-packet",
    },
    SceneEntry {
        bpm: 125.,
        module: "music/09.mod",
        name: "Bounce Test", // i18n: data
        renderer: 8,
        slug: "bounce-test",
    },
];

/// The ten scores, compiled in, in picker order: the module each scene plays,
/// as the bytes the box ships. `01.mod` plays display `02`, because the kit
/// numbers its files and its scenes apart; [`Scene::module`] carries the spec's
/// own name for each one, and the test that decodes them holds this table to the
/// loop lengths `render/score.json` gives the same picker.
const SCORES: [&[u8]; 10] = [
    // 01 Outer Track
    include_bytes!("../../../../assets/about/music/10.mod"),
    // 02 Last Exit
    include_bytes!("../../../../assets/about/music/01.mod"),
    // 03 Chrome Relay
    include_bytes!("../../../../assets/about/music/02.mod"),
    // 04 Bad Sector
    include_bytes!("../../../../assets/about/music/03.mod"),
    // 05 Sea of RAM
    include_bytes!("../../../../assets/about/music/04.mod"),
    // 06 Burn Rate
    include_bytes!("../../../../assets/about/music/05.mod"),
    // 07 Liquid Signal
    include_bytes!("../../../../assets/about/music/06.mod"),
    // 08 Sprite Rider
    include_bytes!("../../../../assets/about/music/07.mod"),
    // 09 Deep Packet
    include_bytes!("../../../../assets/about/music/08.mod"),
    // 10 Bounce Test
    include_bytes!("../../../../assets/about/music/09.mod"),
];

impl Scene {
    /// Every scene the picker can land on, in display order.
    pub(crate) const ALL: [Self; 10] = [
        Self::OuterTrack,
        Self::LastExit,
        Self::ChromeRelay,
        Self::BadSector,
        Self::SeaOfRam,
        Self::BurnRate,
        Self::LiquidSignal,
        Self::SpriteRider,
        Self::DeepPacket,
        Self::BounceTest,
    ];

    /// The scene the catalog opens on when a pin names nothing: the first in
    /// display order, so a QA session that mistyped its pin is reproducible.
    pub(crate) const FIRST: Self = Self::OuterTrack;

    /// The scene `slug` names, as the QA pins spell it: trimmed, and in any
    /// case.
    pub(crate) fn named(slug: &str) -> Option<Self> {
        let slug = slug.trim().to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|scene| scene.slug() == slug.as_str())
    }

    /// The scene's own entry in the spec.
    pub(crate) fn entry(self) -> &'static SceneEntry {
        match ENTRIES.get(self.slot() as usize - 1) {
            Some(entry) => entry,
            // The slot is the enum's own place in `ALL`, so this is a defect in
            // the table rather than a state the stage can reach; the first
            // entry keeps the picture on screen.
            None => &ENTRIES[0],
        }
    }

    /// The scene's place in the picker's numbering, from one.
    pub(crate) fn slot(self) -> u8 {
        Self::ALL
            .iter()
            .position(|scene| *scene == self)
            .map_or(1, |at| at as u8 + 1)
    }

    /// The name the picker lists.
    pub(crate) fn name(self) -> &'static str {
        self.entry().name
    }

    /// The slug a QA pin names the scene by.
    pub(crate) fn slug(self) -> &'static str {
        self.entry().slug
    }

    /// The tracker module written with the scene, by asset path: what the score
    /// the box ships is named after. The spec's own name, held to the bytes by
    /// the test that decodes them.
    #[cfg(test)]
    pub(crate) fn module(self) -> &'static str {
        self.entry().module
    }

    /// The scene's score, the module's own bytes compiled in: what
    /// [`crate::about::music`] decodes once the reader asks for sound, and
    /// nothing before.
    pub(crate) fn score(self) -> &'static [u8] {
        SCORES[self.slot() as usize - 1]
    }

    /// The tempo the scene's score runs at.
    pub(crate) fn bpm(self) -> f32 {
        self.entry().bpm
    }

    /// The renderer id field.c draws the scene at.
    pub(crate) fn renderer(self) -> usize {
        self.entry().renderer
    }

    /// The scene after this one in display order, wrapping: what Next lands on,
    /// so the menu never falls off either end.
    pub(crate) fn step(self, forward: bool) -> Self {
        let at = self.slot() as usize - 1;
        let count = Self::ALL.len();
        Self::ALL[if forward {
            (at + 1) % count
        } else {
            (at + count - 1) % count
        }]
    }
}

/// One scene of the kit's spec, as the file spells it: the tests read the
/// compiled-in file through this and hold [`ENTRIES`] to it.
#[allow(
    dead_code,
    reason = "2026-12-19: the spec's own shape, read by the tests that pin the table"
)]
#[derive(Debug, Deserialize)]
pub(in crate::about) struct SpecTrack {
    pub(in crate::about) bpm: f32,
    pub(in crate::about) module: String,
    pub(in crate::about) name: String,
    pub(in crate::about) picker: usize,
    pub(in crate::about) renderer_id: usize,
    pub(in crate::about) slug: String,
}

#[allow(
    dead_code,
    reason = "2026-12-19: the spec's own shape, read by the tests that pin the table"
)]
impl SpecTrack {
    /// The scenes `json` lists, in the order it lists them.
    pub(in crate::about) fn parse(json: &str) -> Result<Vec<Self>, serde_json::Error> {
        serde_json::from_str(json)
    }
}
