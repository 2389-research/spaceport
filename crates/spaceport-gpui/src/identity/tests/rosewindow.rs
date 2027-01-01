// ABOUTME: Pins Rose Window (PRD §39): the 370 × 111 stained-glass plate, its sectors, facets, spokes, boss and folded rosette.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::rosewindow;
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

/// One owner at treatment 14, with the owner's accepted slot and code.
pub(super) fn rosewindow_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(rosewindow::TREATMENT).unwrap())
}

/// The plate's material on the always-deep glass (Atlas `newInk` `k = 13`:
/// `dark` is true in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(wash), field, theme)
}

/// Four points pushed into a shape signature, bit for bit.
fn push_points(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits: the sectors' two facets, their quads and
/// triangles, the leadwork spokes at the density's reach, the boss radius and
/// the folded tab's own spokes and cut discs. Two fixtures that drew the same
/// design would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    values.push(u32::from(rosewindow::sectors(form)));
    for facet in rosewindow::facets(form) {
        values.push(u32::from(facet.j));
        values.push(u32::from(facet.q));
        values.extend([facet.z.to_bits(), facet.i.to_bits()]);
        push_points(&mut values, &rosewindow::quad(facet));
        push_points(&mut values, &rosewindow::triangle(facet));
    }
    let (low, high) = match density {
        Density::Expanded => (rosewindow::SPOKE_LOW, rosewindow::SPOKE_HIGH),
        Density::Tab => (rosewindow::SPOKE_LOW, rosewindow::TAB_SPOKE_REACH),
    };
    push_points(
        &mut values,
        &rosewindow::spokes(form, low, high, 0., rosewindow::CENTRE),
    );
    values.push(rosewindow::boss_radius(cut).to_bits());
    if density == Density::Tab {
        push_points(
            &mut values,
            &rosewindow::spokes(
                form,
                rosewindow::TAB_SPOKE_LOW,
                rosewindow::TAB_SPOKE_HIGH,
                rosewindow::TAB_SPOKE_START,
                rosewindow::CENTRE,
            ),
        );
        let (fill, stroke) = {
            let theme = Theme::builtin("Default").expect("the default theme");
            let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
            rosewindow::tab_spoke_inks(cut, reading)
        };
        values.extend([fill, stroke]);
        values.push(u32::from(rosewindow::clamped_cut(cut) == 1));
        values.push(u32::from(rosewindow::clamped_cut(cut) == 2));
        values.push(u32::from(rosewindow::clamped_cut(cut) == 3));
    }
    values
}

#[test]
fn the_rosewindow_sheet_fixture_is_row_one_at_treatment_fourteen() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 14 prints P = 42310 (PRD §11 table, §39), so P = [4, 2, 3, 1,
    // 0] and R = 0 reads F = 4, C = 0, E = 4 with D = 2663065186 (PRD §39).
    let treatment = Treatment::new(14).unwrap();
    assert_eq!(permutation::permutation(treatment), [4, 2, 3, 1, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "42310");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 2_663_065_186,
            dye: 0,
            form: 4,
            index: 4,
        }
    );
    // F = 4 is six sectors and C = 0 the 4-unit boss.
    assert_eq!(rosewindow::sectors(inputs.form), 6);
    assert_eq!(rosewindow::boss_radius(inputs.cut), 4.);
    assert_eq!(rosewindow::facets(inputs.form).len(), 12);
    assert_eq!(rosewindow::phase_at(0.), 0.);
}

#[test]
fn the_rosewindow_plate_pins_the_370_by_111_plate() {
    let expanded = rosewindow::EXPANDED;
    assert_eq!(expanded.width, 370.);
    assert_eq!(expanded.height, 111.);
    assert_eq!((expanded.narrowest, expanded.widest), (370., 370.));
    // The Atlas rounded nose: 56 px on the leading corners, 5 px trailing.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (56., 5., 5.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, rosewindow::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(rosewindow::V_PAD, 12.);
    assert_eq!(rosewindow::CANVAS_WIDTH, 380.);
    assert_eq!(rosewindow::CANVAS_HEIGHT, 108.);
    assert_eq!(rosewindow::PLATE_WIDTH, 370.);
    assert_eq!(rosewindow::PLATE_HEIGHT, 111.);
    // The Atlas draws the project `8.4cqw` on the 370 px plate (31.08 px)
    // against the host `4.3cqw` (15.91 px), 1.9535 times the body.
    assert_eq!(rosewindow::PROJECT_SCALE, 1.9535);
    assert!((rosewindow::PROJECT_SCALE - 8.4 / 4.3).abs() < 1e-4);
    let host: f32 = 370. * 0.043;
    let project: f32 = 370. * 0.084;
    assert!((host - 15.91).abs() < 1e-3, "{host}");
    assert!((project - 31.08).abs() < 1e-3, "{project}");
    assert!((rosewindow::PROJECT_SCALE - project / host).abs() < 1e-4);
}

#[test]
fn the_rosewindow_lead_and_trail_pin_the_room() {
    // The text column starts at 33% of the plate and keeps 12 px at its
    // trailing edge: 370 − 122.1 − 12 = 235.9 px.
    assert!((rosewindow::TEXT_LEAD - 122.1).abs() < 1e-4);
    assert!((rosewindow::TEXT_LEAD - 370. * 0.33).abs() < 1e-4);
    assert_eq!(rosewindow::TEXT_TRAIL, 12.);
    let room = 370. - rosewindow::TEXT_LEAD - rosewindow::TEXT_TRAIL;
    assert!((room - 235.9).abs() < 1e-3, "{room}");
    assert_eq!(rosewindow::TEXT_TRAIL, rosewindow::V_PAD);
}

#[test]
fn the_folded_tab_keeps_the_rosette_box_and_scale() {
    let tab = rosewindow::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::RoseWindow.metrics(Density::Tab), rosewindow::TAB);
    // The folded rosette is the sheet scaled 0.24 and shifted 5 units left, so
    // the rosette's centre lands at (12.48, 12.96) in the 26 px box.
    assert_eq!(rosewindow::TAB_BOX, 26.);
    assert_eq!(rosewindow::TAB_SCALE, 0.24);
    let frame = rosewindow::Frame::tab(tab);
    assert!((frame.ux - 0.24).abs() < 1e-6);
    assert!((frame.uy - 0.24).abs() < 1e-6);
    assert!((frame.x - -1.2).abs() < 1e-5, "{}", frame.x);
    assert_eq!(frame.y, 0.);
    let (x, y) = frame.point(rosewindow::CENTRE.0, rosewindow::CENTRE.1);
    assert!((x - 12.48).abs() < 1e-4, "{x}");
    assert!((y - 12.96).abs() < 1e-4, "{y}");
    // The disc's radius scales to 12 px, inside the 26 px box.
    let (edge, _) = frame.point(
        rosewindow::CENTRE.0 + rosewindow::DISC_RADIUS,
        rosewindow::CENTRE.1,
    );
    assert!((edge - x - 12.).abs() < 1e-3, "{edge}");
}

#[test]
fn the_tables_pin_the_sectors_and_bosses() {
    // The sheet's sector counts and boss radii, verbatim from PRD §39.
    assert_eq!(rosewindow::SECTORS, [5, 8, 4, 13, 6]);
    assert_eq!(rosewindow::BOSS_RADII, [4., 14., 17., 6.]);
    for form in 0..5u8 {
        assert_eq!(
            rosewindow::sectors(form),
            rosewindow::SECTORS[usize::from(form)]
        );
        assert_eq!(
            rosewindow::facets(form).len(),
            usize::from(rosewindow::SECTORS[usize::from(form)]) * 2
        );
    }
    for cut in 0..4u8 {
        assert_eq!(
            rosewindow::boss_radius(cut),
            rosewindow::BOSS_RADII[usize::from(cut)]
        );
    }
    assert_eq!(rosewindow::HOLLOW_OPENING, 9.);
    assert_eq!(rosewindow::OUTER_BAND, 41.);
    assert_eq!(rosewindow::OUTER_BAND_STROKE, 6.);
    // The folded tab's own boss, disc and band.
    assert_eq!(rosewindow::TAB_BOSS, 15.);
    assert_eq!(rosewindow::TAB_BOSS_STROKE, 2.);
    assert_eq!(rosewindow::TAB_DISC, 19.);
    assert_eq!(rosewindow::TAB_DISC_STROKE, 3.);
    assert_eq!(rosewindow::TAB_OPENING, 9.);
    assert_eq!(rosewindow::TAB_BAND, 44.);
    assert_eq!(rosewindow::TAB_BAND_STROKE, 8.);
    // Past the sheet's five forms and four cuts the first is read.
    assert_eq!(rosewindow::clamped_form(5), 0);
    assert_eq!(rosewindow::sectors(5), rosewindow::sectors(0));
    assert_eq!(rosewindow::clamped_cut(4), 0);
    assert_eq!(rosewindow::boss_radius(9), rosewindow::boss_radius(0));
}

#[test]
fn the_facets_pin_the_sector_split() {
    // PRD §39: F's sectors, each shifted by F·0.2, split into the z − PI/n and
    // z + PI/n halves.
    for form in 0..5u8 {
        let count = f32::from(rosewindow::sectors(form));
        let turn = std::f32::consts::TAU / count;
        let half = std::f32::consts::PI / count;
        let drawn = rosewindow::facets(form);
        assert_eq!(drawn.len(), 2 * usize::from(rosewindow::sectors(form)));
        for (index, facet) in drawn.iter().enumerate() {
            let j = index / 2;
            let q = (index % 2) as u8;
            assert_eq!(usize::from(facet.j), j);
            assert_eq!(facet.q, q);
            let z = j as f32 * turn + f32::from(form) * 0.2;
            assert!((facet.z - z).abs() < 1e-5, "form {form}: {facet:?}");
            let i = if q == 1 { z + half } else { z - half };
            assert!((facet.i - i).abs() < 1e-5, "form {form}: {facet:?}");
        }
    }
    // The pinned fixture 01: F = 4 (six sectors, shifted 0.8 rad), its first
    // facet's quad and triangle at the sheet's radii.
    let first = rosewindow::facets(4)[0];
    assert_eq!(first.q, 0);
    assert!((first.z - 0.8).abs() < 1e-5);
    let half = std::f32::consts::PI / 6.;
    assert!((first.i - (0.8 - half)).abs() < 1e-5);
    let quad = rosewindow::quad(first);
    let at = |radius: f32, angle: f32| {
        (
            rosewindow::CENTRE.0 + radius * angle.cos(),
            rosewindow::CENTRE.1 + radius * angle.sin(),
        )
    };
    let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4;
    assert!(near(quad[0], at(8., first.z)));
    assert!(near(quad[1], at(29., first.i)));
    assert!(near(quad[2], at(47., first.z)));
    assert!(near(quad[3], at(24., first.z)));
    let triangle = rosewindow::triangle(first);
    assert!(near(triangle[0], at(29., first.i)));
    assert!(near(triangle[1], at(47., first.z)));
    assert!(near(triangle[2], at(47., first.i)));
}

#[test]
fn the_spokes_pin_the_leadwork_at_both_reaches() {
    // The expanded spokes: 2n points from angle zero, alternating the 21-unit
    // reach and the 10-unit one (the Atlas j%2 ? lo : hi starts on hi).
    for form in 0..5u8 {
        let count = usize::from(rosewindow::sectors(form));
        let leads = rosewindow::spokes(
            form,
            rosewindow::SPOKE_LOW,
            rosewindow::SPOKE_HIGH,
            0.,
            rosewindow::CENTRE,
        );
        assert_eq!(leads.len(), 2 * count);
        let step = std::f32::consts::PI / count as f32;
        for (k, &(x, y)) in leads.iter().enumerate() {
            let radius = if k % 2 == 0 {
                rosewindow::SPOKE_HIGH
            } else {
                rosewindow::SPOKE_LOW
            };
            let (dx, dy) = (x - rosewindow::CENTRE.0, y - rosewindow::CENTRE.1);
            assert!(
                (dx * dx + dy * dy - radius * radius).abs() < 1e-2,
                "form {form} spoke {k}: {radius}"
            );
            let angle = k as f32 * step;
            assert!((x - (rosewindow::CENTRE.0 + radius * angle.cos())).abs() < 1e-4);
            assert!((y - (rosewindow::CENTRE.1 + radius * angle.sin())).abs() < 1e-4);
        }
        // The folded tab's own spokes: 14 and 38 units from −PI/2.
        let own = rosewindow::spokes(
            form,
            rosewindow::TAB_SPOKE_LOW,
            rosewindow::TAB_SPOKE_HIGH,
            rosewindow::TAB_SPOKE_START,
            rosewindow::CENTRE,
        );
        assert_eq!(own.len(), 2 * count);
        let (x, y) = own[0];
        assert!((x - rosewindow::CENTRE.0).abs() < 1e-4);
        assert!((y - (rosewindow::CENTRE.1 - rosewindow::TAB_SPOKE_HIGH)).abs() < 1e-3);
        // The folded tab's general spokes reach 28 units, not 21.
        let folded = rosewindow::spokes(
            form,
            rosewindow::SPOKE_LOW,
            rosewindow::TAB_SPOKE_REACH,
            0.,
            rosewindow::CENTRE,
        );
        assert!((folded[0].0 - (rosewindow::CENTRE.0 + rosewindow::TAB_SPOKE_REACH)).abs() < 1e-3);
    }
}

#[test]
fn the_rosette_stays_inside_the_disc_and_the_plate() {
    // Every facet point and spoke stays inside the 50-unit disc, and the disc
    // itself sits inside the plate's 56 px rounded nose and the canvas.
    for form in 0..5u8 {
        for facet in rosewindow::facets(form) {
            for (x, y) in rosewindow::quad(facet)
                .into_iter()
                .chain(rosewindow::triangle(facet))
            {
                let (dx, dy) = (x - rosewindow::CENTRE.0, y - rosewindow::CENTRE.1);
                let radius = (dx * dx + dy * dy).sqrt();
                assert!(radius <= rosewindow::DISC_RADIUS, "{radius}");
            }
        }
        for (x, y) in rosewindow::spokes(
            form,
            rosewindow::SPOKE_LOW,
            rosewindow::SPOKE_HIGH,
            0.,
            rosewindow::CENTRE,
        ) {
            let (dx, dy) = (x - rosewindow::CENTRE.0, y - rosewindow::CENTRE.1);
            assert!((dx * dx + dy * dy).sqrt() <= rosewindow::DISC_RADIUS);
        }
    }
    // The disc fits the 380 × 108 canvas: 57 ± 50 and 54 ± 50.
    assert!(rosewindow::CENTRE.0 - rosewindow::DISC_RADIUS >= 0.);
    assert!(rosewindow::CENTRE.0 + rosewindow::DISC_RADIUS <= rosewindow::CANVAS_WIDTH);
    assert!(rosewindow::CENTRE.1 - rosewindow::DISC_RADIUS >= 0.);
    assert!(rosewindow::CENTRE.1 + rosewindow::DISC_RADIUS <= rosewindow::CANVAS_HEIGHT);
    // In the plate's pixels the disc's ellipse sits inside the 56 px nose: the
    // far corner from the lip's arc centre is at most the nose's radius.
    let ux = rosewindow::PLATE_WIDTH / rosewindow::CANVAS_WIDTH;
    let uy = rosewindow::PLATE_HEIGHT / rosewindow::CANVAS_HEIGHT;
    let (cx, cy) = (rosewindow::CENTRE.0 * ux, rosewindow::CENTRE.1 * uy);
    let (rx, ry) = (rosewindow::DISC_RADIUS * ux, rosewindow::DISC_RADIUS * uy);
    let nose = rosewindow::EXPANDED.corners_left;
    let lip = (nose, nose);
    let reach = ((lip.0 - cx).powi(2) + (lip.1 - cy).powi(2)).sqrt() + rx.max(ry);
    assert!(
        reach <= nose,
        "the disc {reach} px from the lip against {nose}"
    );
    assert!(cx + rx <= rosewindow::PLATE_WIDTH);
    assert!(cy + ry <= rosewindow::PLATE_HEIGHT);
}

#[test]
fn the_facet_brightness_fades_at_07_rad_a_second() {
    assert_eq!(rosewindow::FACET_RATE, 0.7);
    assert_eq!(rosewindow::FACET_BASE, 0.55);
    assert_eq!(rosewindow::FACET_AMPLITUDE, 0.42);
    // A plate that may not animate stands at the rest frame.
    assert_eq!(rosewindow::phase(false), 0.);
    assert_eq!(rosewindow::phase_at(0.), 0.);
    assert!(
        (rosewindow::phase_at(1.) - 0.7).abs() < 1e-5,
        "{}",
        rosewindow::phase_at(1.)
    );
    let period = std::f64::consts::TAU / rosewindow::FACET_RATE;
    assert!(rosewindow::phase_at(period).abs() < 1e-4);
    assert!((rosewindow::phase_at(1. + period) - rosewindow::phase_at(1.)).abs() < 1e-4);
    // A huge elapsed time is reduced in f64 first, so it stays inside one turn.
    for elapsed in [1_000_003., 86_400. * 30.] {
        let phase = rosewindow::phase_at(elapsed);
        assert!(
            (0. ..std::f32::consts::TAU).contains(&phase),
            "{elapsed}: {phase}"
        );
    }
    let running = rosewindow::phase(true);
    assert!((0. ..std::f32::consts::TAU).contains(&running), "{running}");
    // The brightness share stays between 0.13 and 0.97, and at phase zero it
    // is the Atlas's 0.55 + 0.42·sin(z).
    let mut lowest = f32::INFINITY;
    let mut highest = f32::NEG_INFINITY;
    for form in 0..5u8 {
        for facet in rosewindow::facets(form) {
            for step in 0..=200 {
                let phase = std::f32::consts::TAU * step as f32 / 200.;
                let share = rosewindow::brightness(phase, facet.z);
                lowest = lowest.min(share);
                highest = highest.max(share);
                assert!((0.13 - 1e-3..=0.97 + 1e-3).contains(&share), "{share}");
            }
            assert!(
                (rosewindow::brightness(0., facet.z) - (0.55 + 0.42 * facet.z.sin())).abs() < 1e-5
            );
        }
    }
    assert!((lowest - 0.13).abs() < 1e-3, "{lowest}");
    assert!((highest - 0.97).abs() < 1e-3, "{highest}");
}

#[test]
fn the_facet_inks_pin_both_halves() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(rosewindow::DEEP_SHARE, 0.68);
    assert_eq!(rosewindow::LIGHT_SHARE, 0.77);
    assert_eq!(
        rosewindow::deep(reading),
        palette::blend(reading.mark, 0x000000, 0.68)
    );
    assert_eq!(
        rosewindow::light(reading),
        palette::blend(reading.mark, 0xffffff, 0.77)
    );
    // q = 0 takes the second ink on its quad and the dye on its triangle; q = 1
    // the blend of the two inks at its brightness and the light ink.
    // The companion ink is the reading's second ink held at the graphic floor
    // over the dark glass, which the shared model nudged against a stock this
    // plate never paints a label on.
    let second = rosewindow::companion(reading);
    assert_eq!(
        second,
        spaceport_settings::contrast::ink_on_chrome(
            reading.contour,
            [reading.ground; 3],
            palette::GRAPHIC_CONTRAST
        )
    );
    assert!(spaceport_settings::contrast::ratio(second, reading.ground) >= 3.);
    let facets = rosewindow::facets(4);
    let low = facets[0];
    let high = facets[1];
    assert_eq!((low.q, high.q), (0, 1));
    assert_eq!(
        rosewindow::facet_ink(low, 0., reading),
        (second, reading.mark)
    );
    let share = rosewindow::brightness(0., high.z);
    let held = spaceport_settings::contrast::ink_on_chrome(
        palette::blend(reading.mark, second, share),
        [reading.ground; 3],
        palette::GRAPHIC_CONTRAST,
    );
    assert_eq!(
        rosewindow::facet_ink(high, 0., reading),
        (held, rosewindow::light(reading))
    );
    // The q = 1 blend moves with the clock; the q = 0 inks do not.
    assert_ne!(
        rosewindow::facet_ink(high, 0., reading).0,
        rosewindow::facet_ink(high, 1.3, reading).0
    );
    assert_eq!(
        rosewindow::facet_ink(low, 0., reading),
        rosewindow::facet_ink(low, 1.3, reading)
    );
}

#[test]
fn the_tab_polarity_follows_the_cut_parity() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let (light, deep) = (rosewindow::light(reading), rosewindow::deep(reading));
    assert_eq!(rosewindow::tab_spoke_inks(0, reading), (deep, light));
    assert_eq!(rosewindow::tab_spoke_inks(1, reading), (light, deep));
    assert_eq!(rosewindow::tab_spoke_inks(2, reading), (deep, light));
    assert_eq!(rosewindow::tab_spoke_inks(3, reading), (light, deep));
    // Past the sheet's four cuts the first is read.
    assert_eq!(rosewindow::tab_spoke_inks(4, reading), (deep, light));
}

#[test]
fn rosewindow_is_style_fourteen_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 14 is Rose Window; 13 is Truss, 15 is Cassette, 16 is Primary,
    // 20 is Afterimage, 21 is Interchange, 22 is Flyback, 23 is Contact Sheet,
    // 24 is Patchbay, and 17 is International, 18 is Broadside and 19 is not drawn yet.
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(21).unwrap()), Style::Interchange);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(
        Style::RoseWindow.metrics(Density::Expanded),
        rosewindow::EXPANDED
    );
    assert_eq!(Style::RoseWindow.stub(), 0.);
    assert_eq!(Style::RoseWindow.project_size(16.), 16. * 1.9535);
    assert_eq!(Style::RoseWindow.lead(), rosewindow::TEXT_LEAD);
    assert_eq!(Style::RoseWindow.trail(), rosewindow::TEXT_TRAIL);
    assert_eq!(Style::RoseWindow.pad(), rosewindow::V_PAD);
}

#[test]
fn the_rosewindow_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = rosewindow_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 370.);
    assert_eq!(expanded.rect.height(), 111.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - rosewindow::TEXT_LEAD - rosewindow::TEXT_TRAIL;
    assert!((text_room - 235.9).abs() < 0.01, "{text_room}");
    // The mask is the whole plate inside its 1 px border: the rosette's canvas
    // covers the plate.
    assert_eq!(expanded.mask, rosewindow::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + rosewindow::BORDER);
    assert_eq!(expanded.mask.width(), 370. - 2. * rosewindow::BORDER);
    // The folded tab keeps the 26 px rosette box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, rosewindow::tab_box(tab.rect, rosewindow::TAB));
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
    let identity = rosewindow_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - rosewindow::TEXT_LEAD - rosewindow::TEXT_TRAIL;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the lead leaves"
    );
    let heading = rosewindow_identity("Sidebar rewrite and review");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(
        advance(
            Role::Project,
            project,
            rosewindow::PROJECT_SCALE * TEXT_SIZE
        ) <= text_room + 1e-3
    );
    let long = rosewindow_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(
        Role::Project,
        project,
        rosewindow::PROJECT_SCALE * TEXT_SIZE,
    );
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
    let cjk = rosewindow_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, rosewindow::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    let content = measure::body_height(rosewindow::PROJECT_SCALE * big)
        + measure::body_height(big)
        + rosewindow::EXPANDED.gap;
    assert!(
        grown.rect.height() >= content + 2. * rosewindow::V_PAD - 1e-3,
        "the grown plate {} is under {}",
        grown.rect.height(),
        content + 2. * rosewindow::V_PAD
    );
    assert!(grown.rect.height() > rosewindow::EXPANDED.height);
}

#[test]
fn rosewindow_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = rosewindow_identity("Sidebar rewrite");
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
fn equal_cuts_and_forms_are_different_rosewindows() {
    // Equal cuts with different forms draw different sector counts and faceting,
    // and equal forms with different cuts draw different bosses and tab discs.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a rosette");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a rosette");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a boss");
        let folded: std::collections::BTreeSet<Vec<u32>> =
            (0..4u8).map(|cut| shape(form, cut, Density::Tab)).collect();
        assert_eq!(folded.len(), 4, "folded F = {form} repeats a boss");
    }
}
