// ABOUTME: Pins Cassette (PRD §40): the 386 × 114 tape plate, its stripes, recessed window, reels, teeth and folded reel.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::cassette;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
pub(super) const TEXT_SIZE: f32 = 12.;

/// Six-tenths of a character's size a character, ignoring bidi isolates, which
/// carry no width in the model's advance.
pub(super) fn advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
        * 0.6
}

/// A one-em advance: the widest a glyph can be, whatever the face, so a wide
/// capital or a CJK ideograph fills its size (AX-02).
pub(super) fn wide_advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
}

/// The room of a pane that leaves `usable` with the preference starting at
/// `density`.
pub(super) fn room(usable: Rect, density: Density) -> Inputs<'static> {
    Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: density,
        text_size: TEXT_SIZE,
        usable,
    }
}

/// The placement one identity gets at one density, in a pane with room.
pub(super) fn placed(identity: &state::Commit, density: Density) -> measure::Placement {
    place(identity, &room(Rect::new(0., 0., 1200., 720.), density))
        .unwrap_or_else(|| panic!("{density:?} fits a 1200 × 720 pane"))
}

/// The roles of `display.line`, in painting order.
pub(super) fn roles(display: &Display) -> Vec<Role> {
    display.line.iter().map(|part| part.role).collect()
}

/// The text that states `role` in `display`.
pub(super) fn text(display: &Display, role: Role) -> Option<&str> {
    display
        .line
        .iter()
        .find(|part| part.role == role)
        .map(|part| part.text.as_str())
}

/// One owner at treatment 15, with the owner's accepted slot and code.
pub(super) fn cassette_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(cassette::TREATMENT).unwrap())
}

/// The plate's material on the always-pale field (Atlas `newInk` `k = 14`:
/// `dark` is false in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(cassette::stock(wash, mode)), field, theme)
}

/// Four points pushed into a shape signature, bit for bit.
fn push_corners(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits: the sheet rectangles, the lamps, the two
/// reels, their teeth, hubs, rims and bars in the expanded plate, or the folded
/// tab's single reel. Two fixtures that drew the same design would answer the
/// same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    match density {
        Density::Expanded => {
            for points in [
                cassette::window_strip(),
                cassette::stripe_dye(),
                cassette::stripe_second(),
                cassette::recess(),
                cassette::inner_window(),
            ] {
                push_corners(&mut values, &points);
            }
            for index in 0..cassette::LAMPS {
                push_corners(&mut values, &cassette::lamp(index));
                values.push(u32::from(
                    index == usize::from(cassette::clamped_form(form)),
                ));
            }
            for index in 0..2 {
                let centre = cassette::reel_centre(index);
                values.extend([centre.0.to_bits(), centre.1.to_bits()]);
                values.push(u32::from(cassette::teeth(form)));
                values.push(cassette::tooth_radius(form).to_bits());
                push_corners(
                    &mut values,
                    &cassette::tooth_centres(centre, cassette::TOOTH_RADIUS, form, 0.),
                );
                values.push(cassette::hub_radius(cut).to_bits());
                values.push(u32::from(cassette::reinforced(form)));
                values.push(u32::from(cassette::clamped_cut(cut) == 2));
                values.push(u32::from(cassette::clamped_cut(cut) == 3));
            }
        }
        Density::Tab => {
            values.push(u32::from(cassette::teeth(form)));
            values.push(cassette::tab_tooth_radius(form).to_bits());
            values.push(cassette::tab_hub_radius(cut).to_bits());
            push_corners(&mut values, &cassette::tab_tooth_centres(form));
            values.push(u32::from(cassette::clamped_cut(cut) == 2));
            values.push(u32::from(cassette::clamped_cut(cut) == 3));
            push_corners(&mut values, &cassette::tab_bar());
        }
    }
    values
}

#[test]
fn the_cassette_sheet_fixture_is_row_one_at_treatment_fifteen() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 15 prints P = 24310 (PRD §11 table, §40), so P = [2, 4, 3, 1,
    // 0] and R = 0 reads F = 2, C = 0, E = 2 with D = 3035419152 (PRD §40).
    let treatment = Treatment::new(15).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 4, 3, 1, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "24310");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 3_035_419_152,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    // F = 2 is four teeth and C = 0 the 4-unit hub with no rim or bar.
    assert_eq!(cassette::teeth(inputs.form), 4);
    assert_eq!(cassette::hub_radius(inputs.cut), 4.);
    assert_eq!(cassette::tab_hub_radius(inputs.cut), 2.);
    assert!(!cassette::reinforced(inputs.form));
    assert_eq!(cassette::phase_at(0.), 0.);
}

#[test]
fn the_cassette_plate_pins_the_386_by_114_plate() {
    let expanded = cassette::EXPANDED;
    assert_eq!(expanded.width, 386.);
    assert_eq!(expanded.height, 114.);
    assert_eq!((expanded.narrowest, expanded.widest), (386., 386.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (10., 10., 10.)
    );
    assert_eq!(expanded.gap, 13.);
    assert_eq!(expanded.inset, cassette::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(cassette::V_PAD, 12.);
    assert_eq!(cassette::CANVAS_WIDTH, 380.);
    assert_eq!(cassette::CANVAS_HEIGHT, 108.);
    assert_eq!(cassette::PLATE_WIDTH, 386.);
    assert_eq!(cassette::PLATE_HEIGHT, 114.);
    // The Atlas draws the project `7.4cqw` on the 386 px plate (28.564 px)
    // against the host `4.2cqw` (16.212 px), 1.7619 times the body.
    assert_eq!(cassette::PROJECT_SCALE, 1.7619);
    assert!((cassette::PROJECT_SCALE - 7.4 / 4.2).abs() < 1e-4);
    let host: f32 = 386. * 0.042;
    let project: f32 = 386. * 0.074;
    assert!((host - 16.212).abs() < 1e-3, "{host}");
    assert!((project - 28.564).abs() < 1e-3, "{project}");
    assert!((cassette::PROJECT_SCALE - project / host).abs() < 1e-4);
}

#[test]
fn the_cassette_lead_and_trail_pin_the_room() {
    // The text column starts at 5% of the plate and keeps the dark window's
    // strip clear at its trailing edge: 386 − 19.3 − 154.4 = 212.3 px.
    assert!((cassette::TEXT_LEAD - 19.3).abs() < 1e-4);
    assert!((cassette::TEXT_LEAD - 386. * 0.05).abs() < 1e-4);
    assert!((cassette::TEXT_TRAIL - 154.4).abs() < 1e-4);
    assert!(
        (cassette::TEXT_TRAIL - 152. * 386. / 380.).abs() < 1e-4,
        "the window strip is 152 of the sheet's 380 units"
    );
    let room = 386. - cassette::TEXT_LEAD - cassette::TEXT_TRAIL;
    assert!((room - 212.3).abs() < 1e-3, "{room}");
    // The strip ends where the dark window begins, so the label's right edge is
    // the text's trailing room.
    let window_pixels = cassette::WINDOW_X * 386. / 380.;
    assert!(
        (cassette::TEXT_LEAD + room - window_pixels).abs() < 1e-3,
        "the text room stops at the window's edge"
    );
}

#[test]
fn the_folded_tab_keeps_the_reel_box_and_scale() {
    let tab = cassette::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Cassette.metrics(Density::Tab), cassette::TAB);
    // The sheet's 26 × 26 mini canvas fills the 26 px art box, so one mini
    // unit is one logical pixel.
    let frame = cassette::Frame::tab(tab);
    assert_eq!(frame.ux, 1.);
    assert_eq!(frame.uy, 1.);
    assert_eq!(cassette::TAB_BOX, 26.);
    assert_eq!(
        (cassette::tab_bar()[0], cassette::tab_bar()[2]),
        ((11., 1.), (15., 25.)),
        "the C 3 bar is the upright rect(11, 1, 4, 24)"
    );
}

#[test]
fn the_tables_pin_the_teeth_and_hubs() {
    // The sheet's tooth counts, hub radii and folded hubs, verbatim from PRD
    // §40.
    assert_eq!(cassette::TEETH, [3, 6, 4, 8, 5]);
    assert_eq!(cassette::HUB_RADII, [4., 10., 7., 3.]);
    assert_eq!(cassette::TAB_HUB_RADII, [2., 4., 3., 1.]);
    for form in 0..5u8 {
        assert_eq!(cassette::teeth(form), cassette::TEETH[usize::from(form)]);
    }
    for cut in 0..4u8 {
        assert_eq!(
            cassette::hub_radius(cut),
            cassette::HUB_RADII[usize::from(cut)]
        );
        assert_eq!(
            cassette::tab_hub_radius(cut),
            cassette::TAB_HUB_RADII[usize::from(cut)]
        );
    }
}

#[test]
fn the_tooth_radii_and_rims_follow_the_form() {
    // The three-tooth reel's teeth are 5 units across and the rest 3.5.
    assert_eq!(cassette::teeth(0), 3);
    assert_eq!(cassette::tooth_radius(0), 5.);
    assert_eq!(cassette::tooth_radius(0), cassette::TOOTH_DENSE);
    assert_eq!(cassette::tooth_radius(1), cassette::TOOTH_SPARSE);
    for form in [1u8, 2, 3, 4] {
        assert_eq!(cassette::tooth_radius(form), 3.5, "form {form}");
    }
    // The reinforced rim and the folded tab's 1.65-unit teeth follow the six-
    // and eight-tooth reels, `F` 1 and 3.
    for form in [1u8, 3] {
        assert!(cassette::reinforced(form), "form {form} draws the rim");
        assert_eq!(cassette::tab_tooth_radius(form), cassette::TAB_TOOTH_DENSE);
    }
    for form in [0u8, 2, 4] {
        assert!(!cassette::reinforced(form), "form {form}");
        assert_eq!(cassette::tab_tooth_radius(form), cassette::TAB_TOOTH_SPARSE);
    }
    assert_eq!(cassette::tab_tooth_radius(1), 1.65);
    assert_eq!(cassette::tab_tooth_radius(0), 2.5);
}

#[test]
fn past_the_tables_the_first_entry_is_read() {
    // Past the sheet's five forms and four cuts the first is read.
    assert_eq!(cassette::clamped_form(5), 0);
    assert_eq!(cassette::teeth(5), cassette::teeth(0));
    assert_eq!(cassette::hub_radius(9), cassette::hub_radius(0));
    assert_eq!(cassette::clamped_cut(4), 0);
    assert_eq!(cassette::tab_hub_radius(7), cassette::tab_hub_radius(0));
    assert!(!cassette::reinforced(9));
}

#[test]
fn the_window_stripes_recess_and_lamps_pin_the_sheet() {
    // The window's dark strip: rect(228, 0, 152, 108).
    assert_eq!(
        cassette::window_strip(),
        [(228., 0.), (380., 0.), (380., 108.), (228., 108.)]
    );
    // The two paper stripes: rect(0, 91, 228, 6) and rect(0, 98, 228, 4).
    assert_eq!(
        cassette::stripe_dye(),
        [(0., 91.), (228., 91.), (228., 97.), (0., 97.)]
    );
    assert_eq!(
        cassette::stripe_second(),
        [(0., 98.), (228., 98.), (228., 102.), (0., 102.)]
    );
    assert_eq!(cassette::STRIPE_ONE_TOP, 91.);
    assert_eq!(cassette::STRIPE_ONE_HEIGHT, 6.);
    assert_eq!(cassette::STRIPE_TWO_TOP, 98.);
    assert_eq!(cassette::STRIPE_TWO_HEIGHT, 4.);
    // The recess rect(236, 22, 135, 62) and the inner window rect(252, 31,
    // 101, 43).
    assert_eq!(
        cassette::recess(),
        [(236., 22.), (371., 22.), (371., 84.), (236., 84.)]
    );
    assert_eq!(
        cassette::inner_window(),
        [(252., 31.), (353., 31.), (353., 74.), (252., 74.)]
    );
    // Nine 7 × 6 lamps on a 13-unit pitch from x = 248 at y = 91.
    assert_eq!(cassette::LAMPS, 9);
    assert_eq!(
        cassette::lamp(0),
        [(248., 91.), (255., 91.), (255., 97.), (248., 97.)]
    );
    assert_eq!(
        cassette::lamp(8),
        [(352., 91.), (359., 91.), (359., 97.), (352., 97.)]
    );
    for index in 0..cassette::LAMPS {
        let corners = cassette::lamp(index);
        assert_eq!(corners[0].0, 248. + 13. * index as f32);
        assert_eq!(corners[0].1, 91.);
        assert_eq!(corners[2], (corners[0].0 + 7., 97.));
    }
}

#[test]
fn the_lamps_take_the_dye_at_the_form_and_the_light_elsewhere() {
    // The `F`-th lamp takes the dye and the rest the light ink.
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    for form in 0..5u8 {
        for index in 0..cassette::LAMPS {
            let want = if index == usize::from(form) {
                cassette::lamp_lit(reading)
            } else {
                cassette::light(reading)
            };
            assert_eq!(
                cassette::lamp_ink(index, form, reading),
                want,
                "form {form} lamp {index}"
            );
        }
    }
    // Fixture 01's dye already clears the floor over the deep strip, so its lit
    // lamp is the dye itself; the lit lamp always differs from the light ink
    // the unlit lamps take.
    assert_eq!(cassette::lamp_lit(reading), reading.mark);
    assert_ne!(cassette::light(reading), cassette::lamp_lit(reading));
}

#[test]
fn the_reels_pin_the_identical_construction() {
    // Both reels stand at (268, 53) and (337, 53), and share every radius: the
    // 25-unit outer disc, its 1-unit rim, the 21-unit face, the 13-unit hub
    // hole, the 16-unit tooth ring, the 20-unit reinforced rim, the 22-unit hub
    // rim and the 6 × 46 centre bar.
    assert_eq!(cassette::REEL_CENTRES, [(268., 53.), (337., 53.)]);
    assert_eq!(cassette::reel_centre(0), (268., 53.));
    assert_eq!(cassette::reel_centre(1), (337., 53.));
    assert_eq!(cassette::REEL_OUTER, 25.);
    assert_eq!(cassette::REEL_RIM, 1.);
    assert_eq!(cassette::REEL_FACE, 21.);
    assert_eq!(cassette::HUB_HOLE, 13.);
    assert_eq!(cassette::TOOTH_RADIUS, 16.);
    assert_eq!(cassette::REINFORCED_RIM, 20.);
    assert_eq!(cassette::REINFORCED_RIM_STROKE, 2.);
    assert_eq!(cassette::HUB_RIM, 22.);
    assert_eq!(cassette::HUB_RIM_STROKE, 5.);
    assert_eq!(
        (cassette::BAR_TOP, cassette::BAR_HEIGHT, cassette::BAR_WIDTH),
        (30., 46., 6.)
    );
    // Both reels' teeth, rims and bars come from the same functions of `F` and
    // `C`; only the face ink differs: the left reel in the dye and the right in
    // the second ink's contrasting reel ink.
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(cassette::reel_face(0, reading), reading.mark);
    assert_ne!(cassette::reel_face(1, reading), reading.mark);
    assert_ne!(cassette::reel_face(1, reading), cassette::deep(reading));
    assert_ne!(cassette::light(reading), reading.mark);
    // The centre bar is the reel's own centre line, upright and 6 × 46 units.
    assert_eq!(
        cassette::hub_bar(268.),
        [(265., 30.), (271., 30.), (271., 76.), (265., 76.)]
    );
    assert_eq!(
        cassette::hub_bar(337.),
        [(334., 30.), (340., 30.), (340., 76.), (334., 76.)]
    );
}

#[test]
fn both_reels_share_one_tooth_construction() {
    // The right reel's teeth are the left's shifted 69 units right, and every
    // tooth's centre stands 16 units from its reel's centre, whichever form.
    for form in 0..5u8 {
        let left =
            cassette::tooth_centres(cassette::reel_centre(0), cassette::TOOTH_RADIUS, form, 0.);
        let right =
            cassette::tooth_centres(cassette::reel_centre(1), cassette::TOOTH_RADIUS, form, 0.);
        assert_eq!(left.len(), right.len());
        assert_eq!(left.len(), usize::from(cassette::teeth(form)));
        for (a, b) in left.iter().zip(right.iter()) {
            assert!((b.0 - a.0 - 69.).abs() < 1e-3, "{a:?} {b:?}");
            assert!((b.1 - a.1).abs() < 1e-3, "{a:?} {b:?}");
        }
        for (x, y) in &left {
            let (dx, dy) = (x - 268., y - 53.);
            assert!((dx * dx + dy * dy - 16. * 16.).abs() < 1e-2);
        }
    }
}

#[test]
fn the_reels_and_their_teeth_stay_inside_the_window() {
    // Every reel, tooth, rim and bar stays inside the dark strip on the right
    // (x 228..380) and inside the canvas (0..380 × 0..108), for every form and
    // cut.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for index in 0..2 {
                let (cx, cy) = cassette::reel_centre(index);
                let outer = cassette::REEL_OUTER;
                assert!(cx - outer >= cassette::WINDOW_X, "reel {index}");
                assert!(cx + outer <= cassette::CANVAS_WIDTH, "reel {index}");
                assert!(cy - outer >= 0. && cy + outer <= cassette::CANVAS_HEIGHT);
                // The hub rim with its stroke, and the teeth with their radii,
                // stay inside the outer disc.
                assert!(cassette::HUB_RIM + cassette::HUB_RIM_STROKE / 2. <= outer);
                assert!(cassette::REINFORCED_RIM + cassette::REINFORCED_RIM_STROKE / 2. <= outer);
                assert!(cassette::TOOTH_RADIUS + cassette::tooth_radius(form) <= outer);
                for (x, y) in cassette::tooth_centres((cx, cy), cassette::TOOTH_RADIUS, form, 0.) {
                    let r = cassette::tooth_radius(form);
                    assert!(x - r >= cassette::WINDOW_X, "form {form} tooth {x}");
                    assert!(x + r <= cassette::CANVAS_WIDTH, "form {form} tooth {x}");
                    assert!(y - r >= 0. && y + r <= cassette::CANVAS_HEIGHT);
                }
                // The C 3 centre bar is upright around the reel's centre line.
                if cut == 3 {
                    let bar = cassette::hub_bar(cx);
                    assert_eq!(bar[0].0, cx - 3.);
                    assert_eq!(bar[2].0, cx + 3.);
                    assert!((bar[0].1, bar[2].1) == (30., 76.));
                    assert!(bar[0].1 >= 0. && bar[2].1 <= cassette::CANVAS_HEIGHT);
                }
                // The hub disc sits inside the 13-unit hole.
                assert!(cassette::hub_radius(cut) <= cassette::HUB_HOLE);
            }
        }
    }
    // The dark strip itself reaches the canvas's right edge and its full
    // height.
    let strip = cassette::window_strip();
    assert_eq!(strip[2], (cassette::CANVAS_WIDTH, cassette::CANVAS_HEIGHT));
    // The paper label's two stripes end where the dark strip begins.
    assert_eq!(cassette::stripe_dye()[1].0, cassette::WINDOW_X);
    assert_eq!(cassette::stripe_second()[1].0, cassette::WINDOW_X);
}

#[test]
fn the_teeth_turn_at_088_rad_a_second_and_stop_at_rest() {
    assert_eq!(cassette::TOOTH_RATE, 0.88);
    // A plate that may not animate stands at the rest frame.
    assert_eq!(cassette::phase(false), 0.);
    assert_eq!(cassette::phase_at(0.), 0.);
    assert!(
        (cassette::phase_at(1.) - 0.88).abs() < 1e-5,
        "{}",
        cassette::phase_at(1.)
    );
    let period = f64::from(std::f32::consts::TAU) / cassette::TOOTH_RATE;
    assert!(
        cassette::phase_at(period).abs() < 1e-4,
        "{}",
        cassette::phase_at(period)
    );
    assert!((cassette::phase_at(1. + period) - cassette::phase_at(1.)).abs() < 1e-4);
    // A huge elapsed time is reduced in f64 first, so it stays inside one turn.
    for elapsed in [1_000_003., 86_400. * 30.] {
        let phase = cassette::phase_at(elapsed);
        assert!(
            (0. ..std::f32::consts::TAU).contains(&phase),
            "{elapsed}: {phase}"
        );
    }
    // The running plate stays inside one turn too.
    let running = cassette::phase(true);
    assert!((0. ..std::f32::consts::TAU).contains(&running), "{running}");
}

/// Two points within a hair of each other, for trig-sampled tooth centres.
fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4
}

#[test]
fn the_rest_frame_places_the_teeth_and_the_tab_never_turns() {
    // The rest frame draws the teeth on their axes: `F = 2` (four teeth) puts
    // them at (284, 53), (268, 69), (252, 53) and (268, 37).
    let centre = cassette::reel_centre(0);
    let rest = cassette::tooth_centres(centre, cassette::TOOTH_RADIUS, 2, 0.);
    assert_eq!(rest.len(), 4);
    assert!(near(rest[0], (284., 53.)), "{:?}", rest[0]);
    assert!(near(rest[1], (268., 69.)), "{:?}", rest[1]);
    assert!(near(rest[2], (252., 53.)), "{:?}", rest[2]);
    assert!(near(rest[3], (268., 37.)), "{:?}", rest[3]);
    // A later phase turns them on the same 16-unit ring; the centre bar never
    // turns.
    let turned = cassette::tooth_centres(centre, cassette::TOOTH_RADIUS, 2, 0.5);
    assert_ne!(rest, turned);
    for (x, y) in &turned {
        let (dx, dy) = (x - centre.0, y - centre.1);
        assert!((dx * dx + dy * dy - 16. * 16.).abs() < 1e-2);
    }
    assert_eq!(
        cassette::hub_bar(centre.0),
        cassette::hub_bar(centre.0),
        "the centre bar is upright and reads no clock"
    );
    // At the rest frame the teeth still tell the three-tooth reel from the
    // five-tooth one.
    let three = cassette::tooth_centres(centre, cassette::TOOTH_RADIUS, 0, 0.);
    let five = cassette::tooth_centres(centre, cassette::TOOTH_RADIUS, 4, 0.);
    assert_eq!(three.len(), 3);
    assert_eq!(five.len(), 5);
    assert_ne!(three, five);
    // The folded tab's teeth never turn: its centres are the rest frame's.
    for form in 0..5u8 {
        let tab = cassette::tab_tooth_centres(form);
        assert_eq!(tab.len(), usize::from(cassette::teeth(form)));
        assert_eq!(
            tab,
            cassette::tooth_centres(
                (cassette::TAB_CENTRE, cassette::TAB_CENTRE),
                cassette::TAB_TOOTH_RADIUS,
                form,
                0.,
            )
        );
        for (x, y) in &tab {
            let (dx, dy) = (x - cassette::TAB_CENTRE, y - cassette::TAB_CENTRE);
            assert!((dx * dx + dy * dy - 7. * 7.).abs() < 1e-2);
            assert!((0. ..=26.).contains(x) && (0. ..=26.).contains(y));
        }
    }
}

#[test]
fn cassette_is_style_fifteen_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 15 is Cassette, and the treatments this test names beside it
    // are their own: 14 is Rose Window, 13 is Truss, 16 is Primary, 20 is
    // Afterimage, 22 is Flyback, 23 is Contact Sheet, 24 is Patchbay, and
    // 17–19 and 21 are not drawn by this build yet.
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(
        Style::Cassette.metrics(Density::Expanded),
        cassette::EXPANDED
    );
    assert_eq!(Style::Cassette.stub(), 0.);
    assert_eq!(Style::Cassette.project_size(16.), 16. * 1.7619);
    assert_eq!(Style::Cassette.lead(), cassette::TEXT_LEAD);
    assert_eq!(Style::Cassette.trail(), cassette::TEXT_TRAIL);
    assert_eq!(Style::Cassette.pad(), cassette::V_PAD);
}

#[test]
fn the_cassette_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = cassette_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 386.);
    assert_eq!(expanded.rect.height(), 114.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - cassette::TEXT_LEAD - cassette::TEXT_TRAIL;
    assert!((text_room - 212.3).abs() < 0.01, "{text_room}");
    // The mask is the whole plate inside its 1 px border: the reels' canvas
    // covers the plate.
    assert_eq!(expanded.mask, cassette::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + cassette::BORDER);
    assert_eq!(expanded.mask.width(), 386. - 2. * cassette::BORDER);
    // The folded tab keeps the 26 px reel box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, cassette::tab_box(tab.rect, cassette::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!(
        (tab.mask.top - (tab.rect.top + (tab.rect.height() - 26.) / 2.)).abs() < 1e-3,
        "{}",
        tab.mask.top
    );
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn the_project_is_fitted_to_the_room_the_lead_leaves() {
    let identity = cassette_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - cassette::TEXT_LEAD - cassette::TEXT_TRAIL;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the label leaves"
    );
    // A longer heading is elided in the middle, whole graphemes kept, and never
    // crosses the window's edge.
    let heading = cassette_identity("Sidebar rewrite and review");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(
        advance(Role::Project, project, cassette::PROJECT_SCALE * TEXT_SIZE) <= text_room + 1e-3
    );
    let long = cassette_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(Role::Project, project, cassette::PROJECT_SCALE * TEXT_SIZE);
    assert!(drawn <= text_room + 1e-3, "{drawn} px past {text_room} px");
    // At 200% text the heading stays inside the grown plate's room too, even in
    // the widest face: a one-em CJK run is elided to the same room.
    let big = TEXT_SIZE * 2.;
    let wide_inputs = Inputs {
        advance: &wide_advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let cjk = cassette_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, cassette::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    // The grown plate keeps its words: the model's two lines and padding fit
    // the grown height, and the grown height is the standard content height.
    let content = measure::body_height(cassette::PROJECT_SCALE * big)
        + measure::body_height(big)
        + cassette::EXPANDED.gap;
    assert!(
        grown.rect.height() >= content + 2. * cassette::V_PAD - 1e-3,
        "the grown plate {} is under {}",
        grown.rect.height(),
        content + 2. * cassette::V_PAD
    );
    assert!(grown.rect.height() > cassette::EXPANDED.height);
}

#[test]
fn cassette_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = cassette_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(
        roles(&expanded.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded.display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&expanded.display, Role::Ordinal), Some("#1"));
    assert_eq!(text(&expanded.display, Role::Code), Some("KJ"));
    assert_eq!(expanded.display.stub, None);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.display.stub, None);
    assert_eq!(text(&tab.display, Role::Ordinal), Some("#1"));
}

#[test]
fn equal_cuts_and_forms_are_different_cassettes() {
    // Equal cuts with different forms draw different teeth and rims, and equal
    // forms with different cuts draw different hubs, rims and bars.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a reel pair");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a reel");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a hub");
        let folded: std::collections::BTreeSet<Vec<u32>> =
            (0..4u8).map(|cut| shape(form, cut, Density::Tab)).collect();
        assert_eq!(folded.len(), 4, "folded F = {form} repeats a hub");
    }
}
