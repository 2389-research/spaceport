//! The two hues the handoff authored for each of the studies, and the side of
//! the panel each pair was authored for.
//!
//! Every study's colours were already picked: the handoff's review pages carry
//! a `palette` table and a `colorsFor(i, light)` resolver that reads four values
//! out of it — `[dark primary, light primary, dark muted, light muted]` — and
//! hands the browser's painter two inks. Those are the values here, ported and
//! nothing else: no colour in this table was chosen for Spaceport.
//!
//! The "muted" ink is a second hue rather than a dimmed primary, so a study is
//! a duotone — cyan over amber, coral over cream — not a rainbow. The side is
//! the one the handoff drew for a panel near the sidebar's own background:
//! [`Palette::of_panel`] takes the nearer of the two, so a light theme gets the
//! variant authored for a light panel on any desktop. A user theme's panel can
//! sit far from both of the backgrounds the handoff drew on, and an authored
//! ink need not read there; [`Palette::of_panel`] lifts that ink's lightness
//! until it does, so the table stays the handoff's while the drawing stays
//! legible.

use super::study::Study;
use spaceport_settings::contrast;

/// The contrast every ink keeps against the panel it is drawn on: the WCAG
/// minimum for meaningful graphics, the standard setting's 3:1 whatever the
/// contrast setting asks of the chrome's own marks.
const RESCUE: f32 = 3.;

/// The two inks one palette pair names: the figure itself, and the second hue
/// its framing marks take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair {
    pub primary: u32,
    pub muted: u32,
}

/// One study's own colours, in the variant the handoff authored for a dark panel
/// and the variant it authored for a light one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub dark: Pair,
    pub light: Pair,
}

/// The panel the handoff drew a study's dark side on: its default dark theme's
/// sidebar background.
const DARK_PANEL: u32 = 0x1c1c22;

/// The panel it drew a study's light side on: the light theme's sidebar
/// background.
const LIGHT_PANEL: u32 = 0xe6e8ee;

/// Which of a study's two variants a panel takes: the one the handoff drew for
/// a panel of that light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Dark,
    Light,
}

impl Palette {
    /// The side authored for a panel of `panel`'s colour: the light side's when
    /// that panel is nearer the light side's own background, the dark side's
    /// otherwise. Both backgrounds sit far apart, so the nearer one is a
    /// choice, not a threshold.
    fn side(self, panel: u32) -> Side {
        let panel = contrast::luminance(panel);
        let dark = contrast::luminance(DARK_PANEL);
        let light = contrast::luminance(LIGHT_PANEL);
        if (panel - light).abs() < (panel - dark).abs() {
            Side::Light
        } else {
            Side::Dark
        }
    }

    /// The two inks to draw a study in on a panel of `panel`'s colour: the side
    /// the panel takes, each ink lifted to [`RESCUE`] against that panel when
    /// the authored colour would not read there, keeping its hue. The handoff
    /// drew its variants on panels of its own, so a panel far from both of them
    /// — a user theme's mid grey — can leave an ink short; an ink that already
    /// reads keeps the handoff's value. A panel the handoff drew on, and every
    /// bundled theme's, is drawn exactly as authored; a panel a side's ink falls
    /// short on takes the rescue, whichever side it is nearer.
    pub fn of_panel(self, panel: u32) -> Pair {
        let pair = match self.side(panel) {
            Side::Dark => self.dark,
            Side::Light => self.light,
        };
        Pair {
            primary: contrast::ink(pair.primary, &[panel], RESCUE),
            muted: contrast::ink(pair.muted, &[panel], RESCUE),
        }
    }
}

/// The ten Alien Instruments studies' palettes, in the family's own order:
/// Phase Lock, Xenotype, Fold Engine, Rosetta, Intercept, Flux Stack, Sideband,
/// Hypercage, Mind Map and Strata.
const ALIEN: [Palette; 10] = [
    Palette {
        dark: Pair {
            primary: 0x64fff0,
            muted: 0xffb272,
        },
        light: Pair {
            primary: 0x006c77,
            muted: 0xaa4708,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xbaf982,
            muted: 0x65e8f5,
        },
        light: Pair {
            primary: 0x386614,
            muted: 0x006790,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffad50,
            muted: 0xffede1,
        },
        light: Pair {
            primary: 0xa44300,
            muted: 0x484651,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xf8cd70,
            muted: 0xff7966,
        },
        light: Pair {
            primary: 0x925300,
            muted: 0xaf2d30,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x86beff,
            muted: 0xff8469,
        },
        light: Pair {
            primary: 0x1348a1,
            muted: 0xa12a14,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x7eeaff,
            muted: 0xb99aff,
        },
        light: Pair {
            primary: 0x0455a3,
            muted: 0x6729a0,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xff80ad,
            muted: 0x7be8fe,
        },
        light: Pair {
            primary: 0xa31b5d,
            muted: 0x006193,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xc0a5ff,
            muted: 0x84fff1,
        },
        light: Pair {
            primary: 0x662ab3,
            muted: 0x00716b,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x60f7c1,
            muted: 0xffc984,
        },
        light: Pair {
            primary: 0x036a50,
            muted: 0x985204,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xff795c,
            muted: 0xffde8d,
        },
        light: Pair {
            primary: 0xa02e11,
            muted: 0x705200,
        },
    },
];

/// The sixteen Exo Array studies' palettes, in the family's own order:
/// Wayfinder, Vigil, Occultation, Parallax, Facsimile, Splice, Colony,
/// Peristalsis, Switchyard, Lexicon, Cymatics, Vector Hive, Shipwright, Flux
/// Bridge, Knot Lab and Cleavage.
const EXO: [Palette; 16] = [
    Palette {
        dark: Pair {
            primary: 0x61fbe0,
            muted: 0xffa34f,
        },
        light: Pair {
            primary: 0x006257,
            muted: 0x994012,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffa755,
            muted: 0x6defff,
        },
        light: Pair {
            primary: 0x994009,
            muted: 0x00678c,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xf5dc7e,
            muted: 0xff7378,
        },
        light: Pair {
            primary: 0x885007,
            muted: 0xaa3037,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x94acff,
            muted: 0xf581e5,
        },
        light: Pair {
            primary: 0x3937a5,
            muted: 0x902374,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x9ef2ff,
            muted: 0xff977a,
        },
        light: Pair {
            primary: 0x046487,
            muted: 0xa33824,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xf49eff,
            muted: 0x82ffe4,
        },
        light: Pair {
            primary: 0x7d268d,
            muted: 0x006459,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xd1fc77,
            muted: 0x76deff,
        },
        light: Pair {
            primary: 0x4e6a00,
            muted: 0x12608a,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xff7fa4,
            muted: 0xffd883,
        },
        light: Pair {
            primary: 0xa11e57,
            muted: 0x815116,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x65eaff,
            muted: 0xff916c,
        },
        light: Pair {
            primary: 0x006f8f,
            muted: 0x9c421b,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffd871,
            muted: 0xfb8661,
        },
        light: Pair {
            primary: 0x8e5400,
            muted: 0xa63919,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xa796ff,
            muted: 0x6bffe1,
        },
        light: Pair {
            primary: 0x4833af,
            muted: 0x027361,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xff9650,
            muted: 0xffe691,
        },
        light: Pair {
            primary: 0x903701,
            muted: 0x675416,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x86e1ff,
            muted: 0xffae56,
        },
        light: Pair {
            primary: 0x02578b,
            muted: 0x98480e,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xff7890,
            muted: 0x99e4ff,
        },
        light: Pair {
            primary: 0xa51d3b,
            muted: 0x09608c,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x88ffc7,
            muted: 0xc09aff,
        },
        light: Pair {
            primary: 0x006a44,
            muted: 0x743295,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x8facff,
            muted: 0xffb361,
        },
        light: Pair {
            primary: 0x3945a6,
            muted: 0x99421a,
        },
    },
];

/// The Far Reach's twenty palettes, in the family's own order — Pelagia,
/// Tempest, Snowpack, Roost, Fenlight, Hotwork, Brocade, Grist, Rinse,
/// Resonance, Carillon, Stacks, Bunting, Stillwater, Concourse, Regatta,
/// Buoyancy, Seine, Auger and Pennon.
const FAR_REACH: [Palette; 20] = [
    Palette {
        dark: Pair {
            primary: 0xa6bfff,
            muted: 0x84ffde,
        },
        light: Pair {
            primary: 0x283364,
            muted: 0x004535,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffb780,
            muted: 0xa2ecff,
        },
        light: Pair {
            primary: 0x642713,
            muted: 0x003e54,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x93e3ff,
            muted: 0xffcf95,
        },
        light: Pair {
            primary: 0x004160,
            muted: 0x643000,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffcb83,
            muted: 0xd2acff,
        },
        light: Pair {
            primary: 0x5e3000,
            muted: 0x512470,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xb9ff88,
            muted: 0xfff099,
        },
        light: Pair {
            primary: 0x294500,
            muted: 0x543a00,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffab78,
            muted: 0x91ebff,
        },
        light: Pair {
            primary: 0x672700,
            muted: 0x003a55,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffabbf,
            muted: 0x8cffee,
        },
        light: Pair {
            primary: 0x751a35,
            muted: 0x00443c,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffdf8f,
            muted: 0xa3c6ff,
        },
        light: Pair {
            primary: 0x5e3100,
            muted: 0x233670,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x8ffbec,
            muted: 0xffb0d1,
        },
        light: Pair {
            primary: 0x00443e,
            muted: 0x701935,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xe4a7ff,
            muted: 0x8bfbff,
        },
        light: Pair {
            primary: 0x552169,
            muted: 0x00414c,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffda8a,
            muted: 0x9bf5ff,
        },
        light: Pair {
            primary: 0x603100,
            muted: 0x003c4b,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xa7ceff,
            muted: 0xffb38a,
        },
        light: Pair {
            primary: 0x233b67,
            muted: 0x652900,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xff99bc,
            muted: 0xffe990,
        },
        light: Pair {
            primary: 0x701238,
            muted: 0x583900,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x84ffdf,
            muted: 0xffab94,
        },
        light: Pair {
            primary: 0x004537,
            muted: 0x712319,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xc4bdff,
            muted: 0xffd08a,
        },
        light: Pair {
            primary: 0x42296b,
            muted: 0x633100,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x97dcff,
            muted: 0xffc592,
        },
        light: Pair {
            primary: 0x004063,
            muted: 0x652a00,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffae97,
            muted: 0xabdeff,
        },
        light: Pair {
            primary: 0x6e2317,
            muted: 0x173b5a,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x86f8ff,
            muted: 0xf6bbff,
        },
        light: Pair {
            primary: 0x004050,
            muted: 0x622063,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffcc7c,
            muted: 0x95e6ff,
        },
        light: Pair {
            primary: 0x603100,
            muted: 0x003d53,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffaabd,
            muted: 0xa2ffec,
        },
        light: Pair {
            primary: 0x701639,
            muted: 0x004435,
        },
    },
];

/// The ten Night Shift studies' palettes, in the family's own order: Rainfall,
/// Nightline, Shoal, Dunnage, Landfall, Muster, Brood, Dispatch, Orchard and
/// Galley.
const NIGHT_SHIFT: [Palette; 10] = [
    Palette {
        dark: Pair {
            primary: 0x9bccff,
            muted: 0xffd682,
        },
        light: Pair {
            primary: 0x00366a,
            muted: 0x5b3200,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffbe86,
            muted: 0x93f3ff,
        },
        light: Pair {
            primary: 0x612507,
            muted: 0x003f4c,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x7ef5e0,
            muted: 0xffa0cf,
        },
        light: Pair {
            primary: 0x004535,
            muted: 0x722041,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x97ccff,
            muted: 0xffbb7b,
        },
        light: Pair {
            primary: 0x003d73,
            muted: 0x602905,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x88e1fc,
            muted: 0xffee9c,
        },
        light: Pair {
            primary: 0x003967,
            muted: 0x593100,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffe785,
            muted: 0xa6beff,
        },
        light: Pair {
            primary: 0x553500,
            muted: 0x223976,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffadcc,
            muted: 0xbfff77,
        },
        light: Pair {
            primary: 0x721943,
            muted: 0x304305,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffe0a0,
            muted: 0xffa39d,
        },
        light: Pair {
            primary: 0x5a3400,
            muted: 0x732325,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xb6fa92,
            muted: 0xffa8c2,
        },
        light: Pair {
            primary: 0x174813,
            muted: 0x6b1734,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffd389,
            muted: 0x84f4da,
        },
        light: Pair {
            primary: 0x613100,
            muted: 0x00443c,
        },
    },
];

/// The Duty Cycle's ten, in the handoff's own order — Branchia, Detent, Caduceus,
/// Dunnage, Sounding, Muster, Brood, Selvage, Umbra, Assay.
const DUTY_CYCLE: [Palette; 10] = [
    Palette {
        dark: Pair {
            primary: 0x78ffdd,
            muted: 0xffa2ab,
        },
        light: Pair {
            primary: 0x00433e,
            muted: 0x761736,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffc66b,
            muted: 0x85f3ff,
        },
        light: Pair {
            primary: 0x602900,
            muted: 0x004358,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xe2afff,
            muted: 0x85f9ed,
        },
        light: Pair {
            primary: 0x541972,
            muted: 0x00433a,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x97ccff,
            muted: 0xffbb7b,
        },
        light: Pair {
            primary: 0x003d73,
            muted: 0x602905,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xa4ff96,
            muted: 0x8bbfff,
        },
        light: Pair {
            primary: 0x154411,
            muted: 0x213575,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffe785,
            muted: 0xa6beff,
        },
        light: Pair {
            primary: 0x553500,
            muted: 0x223976,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffadcc,
            muted: 0xbfff77,
        },
        light: Pair {
            primary: 0x721943,
            muted: 0x304305,
        },
    },
    Palette {
        dark: Pair {
            primary: 0x84ddff,
            muted: 0xffad70,
        },
        light: Pair {
            primary: 0x004364,
            muted: 0x6a2d0b,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xffac83,
            muted: 0xfff29a,
        },
        light: Pair {
            primary: 0x73280c,
            muted: 0x523900,
        },
    },
    Palette {
        dark: Pair {
            primary: 0xc6b0ff,
            muted: 0x79faff,
        },
        light: Pair {
            primary: 0x491372,
            muted: 0x004354,
        },
    },
];

/// The ten Nearfield studies' palettes, in the family's own order: Keel,
/// Sounder, Cantor, Flashover, Transfer, Chit, Pinion, Caldera, Cascade and
/// Ward.
const NEARFIELD: [Palette; 10] = [
    // Keel
    Palette {
        dark: Pair {
            primary: 0xffbf6d,
            muted: 0x7eeaff,
        },
        light: Pair {
            primary: 0x602900,
            muted: 0x003f57,
        },
    },
    // Sounder
    Palette {
        dark: Pair {
            primary: 0x69f5df,
            muted: 0xffd888,
        },
        light: Pair {
            primary: 0x00483e,
            muted: 0x5d3200,
        },
    },
    // Cantor
    Palette {
        dark: Pair {
            primary: 0xe0aaff,
            muted: 0x7bfff1,
        },
        light: Pair {
            primary: 0x542067,
            muted: 0x004438,
        },
    },
    // Flashover
    Palette {
        dark: Pair {
            primary: 0xa2baff,
            muted: 0xff9e98,
        },
        light: Pair {
            primary: 0x2a346a,
            muted: 0x712324,
        },
    },
    // Transfer
    Palette {
        dark: Pair {
            primary: 0xff997b,
            muted: 0xfff1ad,
        },
        light: Pair {
            primary: 0x6c2412,
            muted: 0x4f3700,
        },
    },
    // Chit
    Palette {
        dark: Pair {
            primary: 0xf7dd99,
            muted: 0x9ee4fd,
        },
        light: Pair {
            primary: 0x583900,
            muted: 0x003b56,
        },
    },
    // Pinion
    Palette {
        dark: Pair {
            primary: 0xa6faa1,
            muted: 0xffbb80,
        },
        light: Pair {
            primary: 0x22461a,
            muted: 0x632900,
        },
    },
    // Caldera
    Palette {
        dark: Pair {
            primary: 0xa1caff,
            muted: 0xffa8dd,
        },
        light: Pair {
            primary: 0x1b365f,
            muted: 0x60234c,
        },
    },
    // Cascade
    Palette {
        dark: Pair {
            primary: 0xffb989,
            muted: 0x89f8ed,
        },
        light: Pair {
            primary: 0x5e2b00,
            muted: 0x003e44,
        },
    },
    // Ward
    Palette {
        dark: Pair {
            primary: 0xfc8fae,
            muted: 0xc4edff,
        },
        light: Pair {
            primary: 0x692233,
            muted: 0x003a52,
        },
    },
];

/// The colours the handoff authored for `study`.
pub fn of(study: Study) -> Palette {
    match study {
        Study::Alien(index) => ALIEN[index],
        Study::DutyCycle(index) => DUTY_CYCLE[index],
        Study::Exo(index) => EXO[index],
        Study::FarReach(index) => FAR_REACH[index],
        Study::NightShift(index) => NIGHT_SHIFT[index],
        Study::Nearfield(index) => NEARFIELD[index],
    }
}

#[cfg(test)]
mod tests;
