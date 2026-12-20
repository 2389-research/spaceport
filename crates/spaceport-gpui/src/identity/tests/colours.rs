// ABOUTME: Pins the 20 session dyes, Callsign's ground and inks, and the Mono and Tinted stops.
// ABOUTME: Headless colour arithmetic: the theme's colours are arguments, so nothing reads a window.
use super::*;

use palette::{DYES, Field, Wash};
use spaceport_settings::{ColorMode, Tint};

/// A pale field, which is what a light theme's plate stands on.
const PALE: Field = Field::Pale;

/// A deep field, which is what a dark theme's plate stands on.
const DEEP: Field = Field::Deep;

/// The accent a theme tint means in these tests.
const ACCENT: u32 = 0x0082_7e91;

/// A hue that is neither black nor white, so both halves of a tinted ramp keep
/// their values.
const MID_HUE: u32 = 0x4544EE;

/// `base` mixed `over` into it by `percent`, rounding half up, computed here
/// from PRD VS-05 rather than from the palette, so a wrong constant cannot pass.
fn mixed(base: u32, over: u32, percent: u32) -> u32 {
    let channel = |shift: u32| {
        let base = u64::from((base >> shift) & 255);
        let over = u64::from((over >> shift) & 255);
        ((base * (100 - u64::from(percent)) + over * u64::from(percent) + 50) / 100) as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// The neutral grey whose tonal value is `tone`, as PRD VS-05 measures it.
fn grey(tone: f32) -> u32 {
    let value = (tone * 255.).round() as u32;
    (value << 16) | (value << 8) | value
}

/// Whether two colours are the same within `within` levels of every channel,
/// for an arithmetic that rounds one step differently than its derivation.
fn close(left: u32, right: u32, within: u32) -> bool {
    (0..3).all(|channel| {
        let shift = channel * 8;
        (left >> shift & 255).abs_diff(right >> shift & 255) <= within
    })
}

/// A colour as WCAG reads its relative luminance.
fn luminance(colour: u32) -> f32 {
    let linear = |shift: u32| {
        let value = ((colour >> shift) & 255) as f32 / 255.;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
}

/// The contrast between two colours, 1 for the same colour.
fn contrast(left: u32, right: u32) -> f32 {
    let (left, right) = (luminance(left), luminance(right));
    (left.max(right) + 0.05) / (left.min(right) + 0.05)
}

/// The wash for one dye in full colour, on a field.
fn full(dye: u8, field: Field) -> Wash {
    Wash::of(dye, ColorMode::Full, field, Tint::Theme, ACCENT).unwrap()
}

/// Every stop of a wash, so a test reads all of them and not a chosen few.
fn stops(wash: Wash) -> [u32; 5] {
    [wash.contour, wash.edge, wash.ground, wash.mark, wash.stock]
}

/// PRD §15 VS-04, typed out again here so a wrong byte in the table fails:
/// R is the index, so the order is the contract.
const VS04: [u32; 20] = [
    0xED4816, 0x4544EE, 0x008353, 0x009AC1, 0xC61676, //
    0x8D49DB, 0xBD8300, 0x0960A5, 0x77A719, 0xC03929, //
    0x148B83, 0xCF5AF3, 0xFB8B11, 0x48566E, 0xFA5383, //
    0x674937, 0x5B93FB, 0xAC1641, 0x00BA80, 0x55358C,
];

#[test]
fn the_twenty_dyes_are_the_published_table_at_every_index() {
    assert_eq!(DYES.len(), VS04.len());
    assert_eq!(DYES, VS04, "R is the index of the VS-04 row");
    for (dye, colour) in DYES.iter().enumerate() {
        assert_eq!(full(dye as u8, PALE).mark, *colour);
        assert_eq!(full(dye as u8, DEEP).mark, *colour);
    }
    assert!(Wash::of(20, ColorMode::Full, PALE, Tint::Theme, ACCENT).is_none());
    assert!(Wash::of(u8::MAX, ColorMode::Full, PALE, Tint::Theme, ACCENT).is_none());
}

#[test]
fn callsigns_ground_and_inks_are_the_mixes_vs_05_states() {
    let (white, black) = (0xffffff, 0x000000);
    for dye in 0..20u8 {
        let a = DYES[usize::from(dye)];
        let second = DYES[(usize::from(dye) + 7) % DYES.len()];
        let pale = full(dye, PALE);
        let deep = full(dye, DEEP);
        // The dye is on the mark in both fields.
        assert_eq!(pale.mark, a);
        assert_eq!(deep.mark, a);
        // The ground starts at 84% white on a pale field and 74% black on a deep
        // one, and the mask's stock steps it halfway toward that extreme.
        assert_eq!(pale.ground, mixed(a, white, 84));
        assert_eq!(deep.ground, mixed(a, black, 74));
        assert!(close(pale.stock, mixed(pale.ground, white, 50), 1));
        assert!(close(deep.stock, mixed(deep.ground, black, 50), 1));
        // The second ink, 65% of dye (R+7) % 20 into the dye, is a pale field's
        // edge and the outline it draws around the mark.
        assert_eq!(pale.edge, mixed(a, second, 65));
        assert_eq!(pale.contour, mixed(a, second, 65));
        // A deep field's edge is the pale ink, 52% white into the dye.
        assert_eq!(deep.edge, mixed(a, white, 52));
    }
    // The Callsign sheet's fixture is dye 0: #ED4816 on a #FCE2DA ground.
    assert_eq!(full(0, PALE).mark, 0xED4816);
    assert_eq!(full(0, PALE).ground, 0xFCE2DA);
    assert_eq!(full(0, DEEP).ground, 0x3E1306);
}

#[test]
fn the_mask_stock_never_eats_into_the_dyes_contrast() {
    // VS-06 adjusts the backing where blur is unavailable, and the mark must
    // still stand off it: the stock steps the ground toward the field's own
    // extreme, which is always away from the dye.
    for dye in 0..20u8 {
        let pale = full(dye, PALE);
        let deep = full(dye, DEEP);
        assert!(
            palette::tone(pale.stock) > palette::tone(pale.ground),
            "dye {dye}: a pale field's stock is lighter than its ground"
        );
        assert!(
            palette::tone(deep.stock) < palette::tone(deep.ground),
            "dye {dye}: a deep field's stock is darker than its ground"
        );
    }
}

/// The floor the fixed VS-05 grounds leave the mark over its plate and stock.
///
/// AX-02 asks 3:1 for essential graphics over the final composited surface and
/// says to adjust the backing, then the ink. With the PRD's own 84 % white /
/// 74 % black grounds the twenty dyes do not all reach it in every colour mode
/// — the worst measured is 1.63:1 (Tinted dye 17 on a deep field, where the
/// tint ramp's pivot puts the mark close to the ground) — so the 3:1 target is
/// a recorded conflict to decide on #1374, not something this test can assert
/// today. The floor sits just under today's worst: any dye, mode or field that
/// drops below it fails here.
const LEGIBILITY_FLOOR: f32 = 1.6;

#[test]
fn the_mark_stands_off_its_plate_in_every_dye_and_field() {
    // The measured pass both themes get: the dye against the ground, the dye
    // against the stock it is clipped to, and full colour's plate edge against
    // its ground. Every colour mode re-derives the same values, so the check
    // runs in all three, with a hue that keeps both halves of its ramp.
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let hue = match mode {
            ColorMode::Full => ACCENT,
            _ => MID_HUE,
        };
        for field in [PALE, DEEP] {
            assert_polarity(mode, field);
            for dye in 0..20u8 {
                let wash = Wash::of(dye, mode, field, Tint::Custom(hue), ACCENT).unwrap();
                for (what, against) in [("ground", wash.ground), ("stock", wash.stock)] {
                    let ratio = contrast(wash.mark, against);
                    assert!(
                        ratio >= LEGIBILITY_FLOOR,
                        "{mode:?} dye {dye} on {field:?}: mark against {what} is {ratio:.2}"
                    );
                }
                if mode == ColorMode::Full {
                    let ratio = contrast(wash.edge, wash.ground);
                    assert!(
                        ratio >= LEGIBILITY_FLOOR,
                        "dye {dye} on {field:?}: the plate's edge is {ratio:.2}"
                    );
                }
            }
        }
    }
}

/// A pale field draws its dye dark on a near-white plate and a deep field draws
/// it lit on a dark one, in every mode: the polarity never flips.
fn assert_polarity(mode: ColorMode, field: Field) {
    for dye in 0..20u8 {
        let wash = Wash::of(dye, mode, field, Tint::Custom(MID_HUE), ACCENT).unwrap();
        let polarity = match field {
            Field::Pale => palette::tone(wash.mark) < palette::tone(wash.ground),
            Field::Deep => palette::tone(wash.mark) > palette::tone(wash.ground),
        };
        assert!(polarity, "{mode:?} dye {dye} on {field:?}: polarity");
    }
}

#[test]
fn mono_uses_neutral_values_only() {
    for field in [PALE, DEEP] {
        for dye in 0..20u8 {
            let dyed = full(dye, field);
            let mono = Wash::of(
                dye,
                ColorMode::Monochrome,
                field,
                Tint::Custom(MID_HUE),
                ACCENT,
            )
            .unwrap();
            for colour in stops(mono) {
                let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
                assert_eq!(
                    (red, green, blue),
                    (red, red, red),
                    "dye {dye} on {field:?}: {colour:06x} carries a hue"
                );
            }
            // Mono moves colour, never value: each stop is the dyed design's own
            // tonal value.
            for (mono, dyed) in stops(mono).into_iter().zip(stops(dyed)) {
                assert!(
                    (palette::tone(mono) - palette::tone(dyed)).abs() < 0.003,
                    "dye {dye}: {mono:06x} moved off {dyed:06x}"
                );
            }
        }
    }
}

#[test]
fn tinted_maps_black_through_the_hue_at_the_chrome_pivot() {
    // VS-06: black through the hue at .48 to white. The ends stay black and
    // white, a value at the pivot lands on the hue, and a value a quarter of the
    // way up is half the hue mixed into black.
    let hue = 0x008353;
    assert_eq!(palette::tinted(0x000000, hue), 0x000000);
    assert_eq!(palette::tinted(0xffffff, hue), 0xffffff);
    assert!(
        close(palette::tinted(grey(0.48), hue), hue, 3),
        "the pivot is the hue"
    );
    assert!(close(
        palette::tinted(grey(0.24), hue),
        mixed(0x000000, hue, 50),
        3
    ));
    assert!(close(
        palette::tinted(grey(0.74), hue),
        mixed(hue, 0xffffff, 50),
        3
    ));
    // The ramp keeps the design's order, so a tint never invents a lighter mark.
    for step in 1..64 {
        let darker = palette::tinted(grey((step - 1) as f32 / 64.), hue);
        let lighter = palette::tinted(grey(step as f32 / 64.), hue);
        assert!(luminance(darker) <= luminance(lighter));
    }
}

#[test]
fn every_mode_rederives_the_same_stops() {
    // Per stop, Mono and Tinted are the dyed design's own tonal value through
    // that mode's rule, so a hole or a silhouette cannot move between modes.
    for field in [PALE, DEEP] {
        for dye in 0..20u8 {
            let dyed = full(dye, field);
            let mono = Wash::of(
                dye,
                ColorMode::Monochrome,
                field,
                Tint::Custom(MID_HUE),
                ACCENT,
            )
            .unwrap();
            let tinted =
                Wash::of(dye, ColorMode::Tinted, field, Tint::Custom(MID_HUE), ACCENT).unwrap();
            let (dyed, mono, tinted) = (stops(dyed), stops(mono), stops(tinted));
            for stop in 0..dyed.len() {
                assert_eq!(
                    mono[stop],
                    palette::neutral(dyed[stop]),
                    "dye {dye} on {field:?}"
                );
                assert_eq!(
                    tinted[stop],
                    palette::tinted(dyed[stop], MID_HUE),
                    "dye {dye} on {field:?}"
                );
            }
        }
    }
}

#[test]
fn extreme_tints_never_invert_the_marks_polarity() {
    // A tint runs black through the hue to white, so a hue that is itself black
    // or white collapses one half of the ramp — the PRD's rule taken literally.
    // What it may never do is put a pale field's dye above its ground: the dye
    // stays the darker part of a pale plate and the lighter part of a deep one,
    // which is the polarity VS-06 says to preserve.
    for hue in [0x000000, 0xffffff, MID_HUE, ACCENT] {
        for field in [PALE, DEEP] {
            for dye in 0..20u8 {
                let wash =
                    Wash::of(dye, ColorMode::Tinted, field, Tint::Custom(hue), ACCENT).unwrap();
                let (mark, ground) = (luminance(wash.mark), luminance(wash.ground));
                let ordered = match field {
                    Field::Pale => mark <= ground,
                    Field::Deep => mark >= ground,
                };
                assert!(ordered, "dye {dye} on {field:?} under {hue:06x}");
            }
        }
    }
}

#[test]
fn a_theme_tint_takes_the_accent_and_a_custom_one_its_own_colour() {
    let theme = Wash::of(3, ColorMode::Tinted, PALE, Tint::Theme, ACCENT).unwrap();
    let custom = Wash::of(3, ColorMode::Tinted, PALE, Tint::Custom(ACCENT), ACCENT).unwrap();
    assert_eq!(theme, custom);
    let other = Wash::of(3, ColorMode::Tinted, PALE, Tint::Custom(0xC61676), ACCENT).unwrap();
    assert_ne!(theme.mark, other.mark);
    // Full colour takes no tint at all: the dye is the session's own.
    assert_eq!(
        Wash::of(3, ColorMode::Full, PALE, Tint::Theme, ACCENT),
        Wash::of(3, ColorMode::Full, PALE, Tint::Custom(0x123456), ACCENT)
    );
    // The field is the field's: the same dye on either plate keeps its own.
    assert_ne!(full(3, PALE).ground, full(3, DEEP).ground);
    assert_eq!(Field::of(true), DEEP);
    assert_eq!(Field::of(false), PALE);
}
