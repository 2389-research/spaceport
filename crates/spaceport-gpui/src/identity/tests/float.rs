// ABOUTME: Pins Float (Atlas volumeArt ix = 15, PRD §56): the 346 × 92 glass plate, lens, dimples, glint, bubbles and folded tab.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas volume study's own.
use super::*;

use crate::identity::float;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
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

/// One identity's placement at `density`, in a pane with room.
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

/// One owner at treatment 31, with the owner's accepted slot and code.
pub(super) fn float_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(float::TREATMENT).unwrap())
}

/// The tint hue the plate's study stops use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    float::hue(tint, theme)
}

/// The plate's material on the Atlas pale study's paper: the `volumeInk` `k =
/// 30` stock (nudged on a dark theme), then the reading's floors over it.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(
        Some(float::stock(wash, mode, field, crate::caption::dark(theme))),
        field,
        theme,
    )
}

/// Two points within a hair of each other, for trig-sampled polygons.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One plate's geometry as plain bits: the dimples, rim, glint and bubbles at
/// one density. Two fixtures that drew the same design would answer the same
/// shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for dimple in float::expanded_dimples(form) {
                values.extend([
                    dimple.centre.0.to_bits(),
                    dimple.centre.1.to_bits(),
                    dimple.radius.to_bits(),
                    dimple.stroke.to_bits(),
                ]);
            }
            values.push(match float::rim_style(cut) {
                float::RimStyle::Clear => 0,
                float::RimStyle::Dark => 1,
                float::RimStyle::Light => 2,
                float::RimStyle::HeavyDark => 3,
            });
            let glint = float::glint_centre(cut);
            values.extend([glint.0.to_bits(), glint.1.to_bits()]);
            values.extend(
                float::glint_intersection(cut)
                    .into_iter()
                    .flat_map(|(from, to)| [from.to_bits(), to.to_bits()]),
            );
            for bubble in float::bubbles_at(0.) {
                values.extend([bubble.x.to_bits(), bubble.y.to_bits(), bubble.r.to_bits()]);
            }
        }
        Density::Tab => {
            for dimple in float::tab_dimples(form) {
                values.extend([
                    dimple.centre.0.to_bits(),
                    dimple.centre.1.to_bits(),
                    dimple.radius.to_bits(),
                    dimple.stroke.to_bits(),
                ]);
            }
            values.push(match float::tab_rim(cut) {
                float::TabRim::Clear => 0,
                float::TabRim::DarkRing => 1,
                float::TabRim::LightRing => 2,
                float::TabRim::DarkDisc => 3,
            });
            values.push(u32::from(float::tab_dimple_fill_light(cut)));
            let glint = float::tab_glint_centre(cut);
            values.extend([glint.0.to_bits(), glint.1.to_bits()]);
        }
    }
    values
}

#[test]
fn the_float_sheet_fixture_is_row_one_at_treatment_thirty_one() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 31 prints P = 13420 (PRD §56), so P = [1, 3, 4, 2, 0] and
    // R = 0 reads F = 1, C = 0, E = 1 with D = 3643628804.
    let treatment = Treatment::new(31).unwrap();
    assert_eq!(permutation::permutation(treatment), [1, 3, 4, 2, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "13420");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 3_643_628_804,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
    // F = 1 places 1 + 1 = 2 dimples on radius 15 at 9 units; C = 0 draws no
    // rim and the glint at (66, 46).
    assert_eq!(float::clamped_form(inputs.form), 1);
    assert_eq!(float::clamped_cut(inputs.cut), 0);
    assert_eq!(float::expanded_dimples(inputs.form).len(), 2);
    assert_eq!(float::rim_style(inputs.cut), float::RimStyle::Clear);
    assert_eq!(float::rim_width(inputs.cut), None);
    assert!(near(float::glint_centre(inputs.cut), (66., 46.)));
}

#[test]
fn the_float_plate_pins_the_346_by_92_plate() {
    let expanded = float::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (346., 92.));
    assert_eq!((expanded.narrowest, expanded.widest), (346., 346.));
    // The Atlas `.folio.t30 { border-radius: 60px }` pill.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (60., 60., 60.)
    );
    assert_eq!(expanded.gap, float::LINE_GAP);
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, float::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(float::CORNER_RADIUS, 60.);
    assert_eq!(float::V_PAD, 12.);
    assert_eq!(float::PLATE_WIDTH, 346.);
    assert_eq!(float::PLATE_HEIGHT, 92.);
    assert_eq!(float::CANVAS_WIDTH, 346.);
    assert_eq!(float::CANVAS_HEIGHT, 92.);
    // The Atlas draws the project name at 28 px against the 16 px host line,
    // 1.75 times the body.
    assert_eq!(float::PROJECT_SIZE, 28.);
    assert_eq!(float::DETAIL_SIZE, 16.);
    assert_eq!(float::PROJECT_SCALE, 1.75);
    assert_eq!(Style::of(Treatment::new(31).unwrap()), Style::Float);
    assert_eq!(Style::Float.metrics(Density::Expanded), float::EXPANDED);
    assert_eq!(Style::Float.metrics(Density::Tab), float::TAB);
    assert_eq!(Style::Float.lead(), float::TEXT_LEAD);
    assert_eq!(Style::Float.trail(), float::TEXT_TRAIL);
    assert_eq!(Style::Float.pad(), float::V_PAD);
    assert_eq!(Style::Float.project_size(16.), 28.);
    assert_eq!(Style::Float.stub(), 0.);
}

#[test]
fn the_float_lead_and_trail_pin_the_text_field() {
    // The text column starts at x = 103, the project gets the Atlas's 202-unit
    // column, and the plate keeps 41 px clear at its trailing edge.
    assert_eq!(float::TEXT_LEAD, 103.);
    assert_eq!(float::NAME_MAX, 202.);
    assert_eq!(float::TEXT_TRAIL, 41.);
    assert_eq!(float::HOST_LEAD, 2.);
    assert_eq!(float::BASELINE_SPAN, 26.);
    assert_eq!(float::LINE_GAP, 26. - 16.);
    assert_eq!(
        float::TEXT_LEAD + float::NAME_MAX + float::TEXT_TRAIL,
        float::PLATE_WIDTH
    );
    let room = float::PLATE_WIDTH - float::TEXT_LEAD - float::TEXT_TRAIL;
    assert_eq!(room, float::NAME_MAX);
}

#[test]
fn the_folded_tab_keeps_the_lens_box_and_pill_corners() {
    let tab = float::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // The Atlas `.folio.mini:is(.t21,.t19,.30)` 26 px pill and 5 px leading
    // inset, which our one-inset tab shares.
    assert_eq!(tab.corners_left, 26.);
    assert_eq!(tab.corners_right, 26.);
    assert_eq!(tab.corners_bottom_right, 26.);
    assert_eq!(float::TAB_CORNER, 26.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (5., 26., 7.));
    assert_eq!(float::TAB_INSET, 5.);
    assert_eq!(float::MINI_BOX, 28.);
    let frame = float::Frame::tab(tab);
    let unit = 26. / 28.;
    assert!((frame.u - unit).abs() < 1e-6);
    assert!(near(frame.point(14., 14.), (13., 13.)));
}

#[test]
#[allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    reason = "2027-01-01: pins one Atlas case table exhaustively in a single test"
)]
fn the_lens_rims_and_glint_follow_the_four_cuts() {
    // The rim at radius 33: clear, dark (6), light (6) or heavy dark (15).
    assert_eq!(float::LENS_RIM_RADIUS, 33.);
    assert_eq!(float::RIM_STROKE, 6.);
    assert_eq!(float::RIM_HEAVY, 15.);
    assert_eq!(float::rim_style(0), float::RimStyle::Clear);
    assert_eq!(float::rim_style(1), float::RimStyle::Dark);
    assert_eq!(float::rim_style(2), float::RimStyle::Light);
    assert_eq!(float::rim_style(3), float::RimStyle::HeavyDark);
    assert_eq!(float::rim_style(9), float::RimStyle::Clear);
    assert_eq!(float::rim_width(0), None);
    assert_eq!(float::rim_width(1), Some(6.));
    assert_eq!(float::rim_width(2), Some(6.));
    assert_eq!(float::rim_width(3), Some(15.));
    assert_eq!(float::rim_is_light(0), None);
    assert_eq!(float::rim_is_light(1), Some(false));
    assert_eq!(float::rim_is_light(2), Some(true));
    assert_eq!(float::rim_is_light(3), Some(false));
    // The glint's quarter turns: 18 units about (48, 46) at 1.57C.
    assert_eq!(float::GLINT_ORBIT, 18.);
    assert_eq!(float::GLINT_QUARTER, 1.57);
    let centres: Vec<(f32, f32)> = (0..4u8).map(float::glint_centre).collect();
    for (got, want) in centres
        .iter()
        .zip([(66., 46.), (48., 64.), (30., 46.), (48., 28.)])
    {
        assert!(near(*got, want), "{got:?} against {want:?}");
    }
    // The ellipse is 21 × 12, turned -0.15 radians, filled L → transparent
    // over y = 11..38. C = 1 places it entirely below the transparent foot, so
    // its gradient lights nothing; the other cuts overlap the band.
    assert_eq!(float::GLINT_RX, 21.);
    assert_eq!(float::GLINT_RY, 12.);
    assert_eq!(float::GLINT_ROTATION, -0.15);
    assert_eq!(float::GLINT_TOP, 11.);
    assert_eq!(float::GLINT_BOTTOM, 38.);
    assert_eq!(float::glint_outline(0).len(), float::ELLIPSE_SAMPLES);
    assert!(float::glint_intersection(0).is_some());
    assert_eq!(float::glint_intersection(1), None);
    assert!(float::glint_intersection(2).is_some());
    assert!(float::glint_intersection(3).is_some());
    for cut in 0..4u8 {
        if let Some((from, to)) = float::glint_intersection(cut) {
            assert!(from >= float::GLINT_TOP && to <= float::GLINT_BOTTOM);
            assert!(to > from);
        }
    }
}

#[test]
fn the_folded_tab_rims_glint_and_dimple_polarity_follow_the_cuts() {
    // The mini lens at (14, 14) has radius 13 and the gradient over y = 1..28.
    assert_eq!(float::TAB_CENTRE, (14., 14.));
    assert_eq!(float::TAB_LENS_RADIUS, 13.);
    assert_eq!(float::TAB_GRADIENT_TOP, 1.);
    assert_eq!(float::TAB_GRADIENT_BOTTOM, 28.);
    assert_eq!(float::tab_rim(0), float::TabRim::Clear);
    assert_eq!(float::tab_rim(1), float::TabRim::DarkRing);
    assert_eq!(float::tab_rim(2), float::TabRim::LightRing);
    assert_eq!(float::tab_rim(3), float::TabRim::DarkDisc);
    assert_eq!(float::tab_rim(9), float::TabRim::Clear);
    assert_eq!(float::TAB_RIM_RADIUS, 12.);
    assert_eq!(float::TAB_RIM_STROKE, 3.);
    assert_eq!(float::TAB_DISC_RADIUS, 9.);
    // The glint sits on radius 9 at 1.57C, 3 units wide.
    assert_eq!(float::TAB_GLINT_ORBIT, 9.);
    assert_eq!(float::TAB_GLINT_RADIUS, 3.);
    for (cut, want) in [
        (0u8, (23., 14.)),
        (1, (14., 23.)),
        (2, (5., 14.)),
        (3, (14., 5.)),
    ] {
        assert!(
            near(float::tab_glint_centre(cut), want),
            "cut {cut}: {:?}",
            float::tab_glint_centre(cut)
        );
    }
    // C = 3 inverts the dimple fill on the dark lens; the other cuts keep D
    // fill with an L ring.
    assert!(float::tab_dimple_fill_light(3));
    for cut in [0u8, 1, 2, 9] {
        assert!(!float::tab_dimple_fill_light(cut));
    }
}

#[test]
#[allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    reason = "2027-01-01: pins one Atlas case table exhaustively in a single test"
)]
fn the_dimples_are_one_large_or_one_plus_f_around_the_lens() {
    // F = 0 centres one 13-unit dimple; F = 1…4 places 1 + F 9-unit dimples on
    // radius 15 about (48, 46).
    assert_eq!(float::LENS_CENTRE, (48., 46.));
    assert_eq!(float::DIMPLE_CENTRE_RADIUS, 13.);
    assert_eq!(float::DIMPLE_ORBIT, 15.);
    assert_eq!(float::DIMPLE_RADIUS, 9.);
    assert_eq!(float::DIMPLE_STROKE, 1.2);
    let centred = float::expanded_dimples(0);
    assert_eq!(centred.len(), 1);
    assert_eq!(centred[0].centre, (48., 46.));
    assert_eq!(centred[0].radius, 13.);
    assert_eq!(centred[0].stroke, 1.2);
    for form in 1..5u8 {
        let dimples = float::expanded_dimples(form);
        assert_eq!(dimples.len(), usize::from(form) + 1);
        for (index, dimple) in dimples.iter().enumerate() {
            assert!((dimple.radius - 9.).abs() < 1e-6);
            assert!((dimple.stroke - 1.2).abs() < 1e-6);
            let dx = dimple.centre.0 - float::LENS_CENTRE.0;
            let dy = dimple.centre.1 - float::LENS_CENTRE.1;
            assert!((dx.hypot(dy) - 15.).abs() < 1e-4);
            let angle = std::f32::consts::TAU * index as f32 / dimples.len() as f32;
            assert!((dimple.centre.0 - (48. + 15. * angle.cos())).abs() < 1e-4);
            assert!((dimple.centre.1 - (46. + 15. * angle.sin())).abs() < 1e-4);
        }
    }
    assert_eq!(float::expanded_dimples(9).len(), 1);
    // The folded tab keeps one centred 5.5-unit dimple or 1 + F 3.55-unit
    // dimples on radius 6.
    assert_eq!(float::TAB_DIMPLE_CENTRE_RADIUS, 5.5);
    assert_eq!(float::TAB_DIMPLE_ORBIT, 6.);
    assert_eq!(float::TAB_DIMPLE_RADIUS, 3.55);
    let tab_centred = float::tab_dimples(0);
    assert_eq!(tab_centred.len(), 1);
    assert_eq!(tab_centred[0].centre, (14., 14.));
    assert_eq!(tab_centred[0].radius, 5.5);
    assert_eq!(tab_centred[0].stroke, 1.2);
    for form in 1..5u8 {
        let dimples = float::tab_dimples(form);
        assert_eq!(dimples.len(), usize::from(form) + 1);
        for dimple in &dimples {
            assert!((dimple.radius - 3.55).abs() < 1e-6);
            assert!((dimple.stroke - 0.95).abs() < 1e-6);
            let dx = dimple.centre.0 - float::TAB_CENTRE.0;
            let dy = dimple.centre.1 - float::TAB_CENTRE.1;
            assert!((dx.hypot(dy) - 6.).abs() < 1e-4);
        }
    }
}

#[test]
fn the_bubbles_rise_only_on_the_expanded_plate() {
    // y = 71 - ((8t + 13i) mod 52), x = 69 + 3 sin(3i + t), r = 1.2 + 0.35i,
    // in the light ink at 132/255 alpha.
    assert_eq!(float::BUBBLES, 5);
    assert_eq!(float::BUBBLE_ALPHA, 0x84);
    let rest = float::bubbles_at(0.);
    assert_eq!(rest.len(), 5);
    for (index, bubble) in rest.iter().enumerate() {
        let i = index as f64;
        assert!((bubble.x - (69. + 3. * (3. * i).sin() as f32)).abs() < 1e-4);
        assert!((bubble.y - (71. - (13. * i).rem_euclid(52.)) as f32).abs() < 1e-4);
        assert!((bubble.r - (1.2 + 0.35 * index as f32)).abs() < 1e-4);
    }
    // One second on, every bubble has moved and its radius is unchanged.
    let moving = float::bubbles_at(1.);
    for (rest, moving) in rest.iter().zip(&moving) {
        assert_eq!(rest.r, moving.r);
        assert_ne!(rest.x, moving.x);
        assert_ne!(rest.y, moving.y);
    }
    // The column stays inside its own 52-unit loop and the plate's width.
    for step in 0..200 {
        for bubble in float::bubbles_at(f64::from(step) * 0.37) {
            assert!(
                (float::BUBBLE_TOP - float::BUBBLE_DROP..=float::BUBBLE_TOP)
                    .contains(&f64::from(bubble.y))
            );
            assert!(
                (float::BUBBLE_X - float::BUBBLE_SWAY..=float::BUBBLE_X + float::BUBBLE_SWAY)
                    .contains(&bubble.x)
            );
            assert!(bubble.r > 1. && bubble.r < 3.);
        }
    }
    // Only the expanded plate reads the clock; the rest frame and the folded
    // tab stand at t = 0.
    assert_eq!(float::rise(false, Density::Expanded), 0.);
    assert_eq!(float::rise(true, Density::Tab), 0.);
    assert_eq!(float::rise(false, Density::Tab), 0.);
    assert!(float::rise(true, Density::Expanded) >= 0.);
}

#[test]
#[allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    reason = "2027-01-01: pins one Atlas case table exhaustively in a single test"
)]
fn the_gradients_pin_their_stops_and_segments() {
    let light = 0xE6F4FF;
    let accent = 0xFF5B23;
    let companion = 0x2763F4;
    let deep = 0x102C46;
    let plate = float::plate_stops(light, companion, deep);
    assert_eq!(plate.len(), 5);
    assert_eq!(
        plate,
        [
            float::stop(light, 0xff),
            float::stop(light, 0x33),
            float::stop(companion, 0x3a),
            float::stop(deep, 0x32),
            float::stop(light, 0x66),
        ]
    );
    assert_eq!(
        float::outer_stops(light, accent, deep),
        [
            float::stop(light, 0xff),
            float::stop(accent, 0xff),
            float::stop(deep, 0xff),
            float::stop(accent, 0xff),
        ]
    );
    assert_eq!(
        float::inner_stops(light, accent, deep),
        [
            float::stop(deep, 0xff),
            float::stop(accent, 0xff),
            float::stop(accent, 0xff),
            float::stop(light, 0xff),
        ]
    );
    assert_eq!(
        float::dimple_stops(light, companion, deep),
        [
            float::stop(light, 0xff),
            float::stop(companion, 0xff),
            float::stop(deep, 0xff),
        ]
    );
    assert_eq!(
        float::glint_stops(light),
        [float::stop(light, 0xff), float::stop(light, 0x00)]
    );
    assert_eq!(
        float::tab_stops(light, accent, companion),
        [
            float::stop(light, 0xff),
            float::stop(accent, 0xff),
            float::stop(companion, 0xff),
        ]
    );
    // Even stops, sampled exactly at each stop and halfway between.
    assert_eq!(
        float::gradient_at(&plate, 0., 92., 0.),
        float::stop(light, 0xff)
    );
    assert_eq!(
        float::gradient_at(&plate, 0., 92., 92.),
        float::stop(light, 0x66)
    );
    assert_eq!(
        float::gradient_at(&plate, 0., 92., 23.),
        float::stop(light, 0x33)
    );
    assert_eq!(
        float::gradient_at(&plate, 0., 92., 46.),
        float::stop(companion, 0x3a)
    );
    assert_eq!(
        float::gradient_at(&plate, 0., 92., 69.),
        float::stop(deep, 0x32)
    );
    let mid = float::gradient_at(&plate, 0., 92., 11.5);
    assert_eq!(mid.colour, palette::blend(light, light, 0.5));
    assert_eq!(mid.alpha, 0x99);
    // Out of range clamps as a canvas gradient does.
    assert_eq!(
        float::gradient_at(&plate, 0., 92., -10.),
        float::stop(light, 0xff)
    );
    assert_eq!(
        float::gradient_at(&plate, 0., 92., 200.),
        float::stop(light, 0x66)
    );
    // A circle accepts only the stop segments it crosses.
    let outer = float::circle_bands(46., 40., 2., 87., 4);
    assert_eq!(outer.len(), 3);
    assert!(outer.iter().all(|(from, to)| to > from));
    let inner = float::circle_bands(46., 36., 10., 82., 4);
    assert_eq!(inner.len(), 3);
    let tab = float::circle_bands(14., 13., 1., 28., 3);
    assert_eq!(tab.len(), 2);
    assert_eq!(float::stop_segments(0., 92., 5).len(), 4);
    // The Atlas suffix builder yields GPUI's RRGGBBAA.
    assert_eq!(float::with_alpha(0xE6F4FF, 0x33), 0xE6F4_FF33);
    assert_eq!(float::with_alpha(0x2763F4, 0x3a), 0x2763_F43A);
    assert_eq!(float::with_alpha(0x102C46, 0x32), 0x102C_4632);
    assert_eq!(float::with_alpha(0x102C46, 0x6c), 0x102C_466C);
}

#[test]
#[allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    reason = "2027-01-01: pins one Atlas case table exhaustively in a single test"
)]
fn the_inks_follow_the_volume_ink_model() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dye = 0x00ED_4816;
    let hue = hue_of(Tint::Theme, &light);
    assert_eq!(float::STUDY_PAPER, 0x00E6_F4FF);
    assert_eq!(float::STUDY_INK, 0x0010_2C46);
    assert_eq!(float::STUDY_A, 0x00FF_5B23);
    assert_eq!(float::STUDY_B, 0x0027_63F4);
    assert_eq!(float::STUDY_Y, 0x0065_DCFC);
    assert!(luminance(float::STUDY_PAPER) > 0.5);
    assert!(!float::study_is_dark());
    assert!(float::THEME_NUDGE_LIST.contains(&30));
    assert_eq!(float::PAPER_DYE_SHARE, 0.18);
    assert_eq!(float::INK_DYE_SHARE, 0.11);
    assert_eq!(float::SOFT_SHARE, 0.52);
    assert_eq!(float::A_SHARE, 0.14);
    assert_eq!(float::B_SHARE, 0.22);
    assert_eq!(float::Y_SHARE, 0.45);
    assert_eq!(float::MODE_STOCK_SHARE, 0.86);
    // k = 30 is in the Atlas theme-nudge list: the paper mixes the dye 18%,
    // then a dark theme nudges it 6.2% toward black.
    assert_eq!(
        float::paper(dye, false),
        palette::blend(float::STUDY_PAPER, dye, 0.18)
    );
    assert_eq!(
        float::paper(dye, true),
        palette::blend(float::paper(dye, false), 0x000000, 0.062)
    );
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, dye);
    assert_eq!(
        float::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        float::study_ink(reading, ColorMode::Full, hue),
        palette::blend(float::STUDY_INK, dye, 0.11)
    );
    assert_eq!(
        float::accent_ink(reading, ColorMode::Full, hue),
        palette::blend(dye, float::STUDY_A, 0.14)
    );
    assert_eq!(
        float::companion_ink(reading, ColorMode::Full, hue),
        palette::blend(float::soft(reading), float::STUDY_B, 0.22)
    );
    assert_eq!(
        float::accent_y(reading, ColorMode::Full, hue),
        palette::blend(reading.contour, float::STUDY_Y, 0.45)
    );
    // The painted stops hold the graphic floor over the plate.
    for (name, raw, held) in [
        (
            "deep",
            float::study_ink(reading, ColorMode::Full, hue),
            float::deep_ink(reading, ColorMode::Full, hue),
        ),
        (
            "accent",
            float::accent_ink(reading, ColorMode::Full, hue),
            float::accent_fill(reading, ColorMode::Full, hue),
        ),
        (
            "companion",
            float::companion_ink(reading, ColorMode::Full, hue),
            float::companion_fill(reading, ColorMode::Full, hue),
        ),
    ] {
        assert_eq!(
            held,
            float::held(raw, reading, palette::GRAPHIC_CONTRAST),
            "{name}"
        );
        assert!(
            ratio(held, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: {held:06x} on {:06x}",
            reading.ground
        );
    }
    // The centre disc picks D at 113/255 when the Atlas accent is dark, and L
    // at 142/255 otherwise.
    assert_eq!(float::CENTRE_ALPHA_DEEP, 0x71);
    assert_eq!(float::CENTRE_ALPHA_LIGHT, 0x8e);
    let (colour, alpha) = float::centre_ink(reading, ColorMode::Full, hue);
    if float::centre_is_deep(reading, ColorMode::Full, hue) {
        assert_eq!(colour, float::deep_ink(reading, ColorMode::Full, hue));
        assert_eq!(alpha, 0x71);
    } else {
        assert_eq!(colour, reading.ground);
        assert_eq!(alpha, 0x8e);
    }
    // Both themes share the raw study stop and differ in the nudged paper.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_ne!(dark_reading.ground, light_reading.ground);
    assert!(
        luminance(dark_reading.ground) > 0.5,
        "{:06x}",
        dark_reading.ground
    );
    assert_ne!(dark_reading.text, light_reading.text);
}

#[test]
fn the_stock_follows_the_field_the_colour_mode_and_the_theme() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let light_theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let wash = Wash::of(
        0,
        ColorMode::Full,
        Field::Pale,
        Tint::Theme,
        theme.primary(),
    )
    .expect("a wash for dye 0");
    let full = float::stock(
        wash,
        ColorMode::Full,
        Field::Pale,
        crate::caption::dark(&theme),
    );
    assert_eq!(
        full.ground,
        float::paper(wash.mark, crate::caption::dark(&theme))
    );
    assert_eq!(full.stock, full.ground);
    let light = float::stock(
        wash,
        ColorMode::Full,
        Field::Pale,
        crate::caption::dark(&light_theme),
    );
    assert_ne!(full.ground, light.ground, "the dark theme nudges the paper");
    // Mono and Tinted keep the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, theme.primary()).expect("a dye");
        let stocked = float::stock(wash, mode, Field::Pale, true);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 346., 92.);
    let expanded = float::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 344., 90.)
    );
    let tab = float::tab_box(rect, float::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + float::TAB.inset,
            20. + (92. - float::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    // The expanded frame is the plate's own 346 × 92 canvas at one unit per
    // pixel, so the lens sits at the Atlas's own coordinates.
    let frame = float::Frame::expanded(rect);
    assert_eq!(frame.u, 1.);
    assert_eq!(frame.point(48., 46.), (58., 66.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    // A grown plate keeps the sheet's own scale and centres it (AX-02).
    let grown = float::Frame::expanded(Rect::new(0., 0., 346., 132.));
    assert_eq!(grown.u, 1.);
    assert_eq!(grown.point(48., 46.), (48., 20. + 46.));
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let expanded = float::primitive_count(1, 0, Density::Expanded);
    assert_eq!(
        expanded, 25,
        "the pinned fixture 01: 4 plate bands, bevel, 3 + stroke outer, 3 inner, centre, glint, 2 × 3 dimples and 5 bubbles"
    );
    assert!(expanded <= float::MAX_PRIMITIVES);
    let tab = float::primitive_count(1, 0, Density::Tab);
    assert_eq!(tab, 2 + 1 + 2 * 2, "two lens bands, glint and two dimples");
    assert!(tab < expanded, "the tab paints less than the plate");
    // Every form and cut stays inside the bound; a rim adds one operation and
    // C = 1's glint loses one because the ellipse lies below the gradient.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            assert!(float::primitive_count(form, cut, Density::Expanded) <= float::MAX_PRIMITIVES);
            assert!(float::primitive_count(form, cut, Density::Tab) <= float::MAX_PRIMITIVES);
        }
    }
    assert!(float::primitive_count(4, 3, Density::Expanded) <= float::MAX_PRIMITIVES);
    assert_eq!(
        float::primitive_count(1, 1, Density::Expanded),
        float::primitive_count(1, 0, Density::Expanded)
    );
    assert!(
        float::primitive_count(1, 2, Density::Expanded)
            > float::primitive_count(1, 0, Density::Expanded)
    );
}

#[test]
fn float_is_style_thirty_one_and_pins_the_sibling_fallbacks() {
    // Treatment 31 is Float; 26 Herbarium, 27 Breakwater, 28 Bower, 29 Gold
    // Seam, 30 Fair Isle, 32 Cut & Paste, 33 Palace, 34 Two Pass and 35 Raster
    // Rush and 36 WindowShade are their own, 37 and 38 fall back to Callsign
    // and 39 is Tracker.
    assert_eq!(Style::of(Treatment::new(31).unwrap()), Style::Float);
    assert_eq!(Style::of(Treatment::new(28).unwrap()), Style::Bower);
    assert_eq!(Style::of(Treatment::new(27).unwrap()), Style::Breakwater);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
    assert_eq!(Style::of(Treatment::new(29).unwrap()), Style::GoldSeam);
    assert_eq!(Style::of(Treatment::new(30).unwrap()), Style::FairIsle);
    assert_eq!(Style::of(Treatment::new(32).unwrap()), Style::CutPaste);
    assert_eq!(Style::of(Treatment::new(33).unwrap()), Style::Palace);
    assert_eq!(Style::of(Treatment::new(34).unwrap()), Style::TwoPass);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
