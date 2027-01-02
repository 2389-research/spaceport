// ABOUTME: Pins Two Pass (Atlas volumeArt ix = 18, treatment 34): the 375 × 106 two-ink plate, its halftone, knockout stripes and folded discs.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::twopass;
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

/// One owner at treatment 34, with the owner's accepted slot and code.
pub(super) fn twopass_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(twopass::TREATMENT).unwrap())
}

/// The plate's material on the Atlas light study's paper (`volumeInk`
/// `k = 33`: `luminance(#fff1df) > .32`, so `dark` is false in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(twopass::stock(wash, mode, field)), field, theme)
}

/// The tint hue the wash and ink use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    twopass::hue(tint, theme)
}

/// Two points within a hair of each other, for trig-sampled geometry.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
}

/// One plate's pattern and geometry as plain bits at `phase`: the dyed disc,
/// every halftone dot in the Atlas's grid order and every knockout stripe, or
/// the folded tab's discs and lines. Two fixtures that drew the same design
/// would answer the same signature; at another phase only the stripes move.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, phase: f32) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            values.extend([
                twopass::DISC_CENTRE.0.to_bits(),
                twopass::DISC_CENTRE.1.to_bits(),
                twopass::DISC_RADIUS.to_bits(),
            ]);
            for dot in twopass::screen_dots(form) {
                values.extend([
                    dot.centre.0.to_bits(),
                    dot.centre.1.to_bits(),
                    dot.radius.to_bits(),
                ]);
            }
            for (from, to) in twopass::stripe_segments(form, cut, phase) {
                values.extend([
                    from.0.to_bits(),
                    from.1.to_bits(),
                    to.0.to_bits(),
                    to.1.to_bits(),
                ]);
            }
        }
        Density::Tab => {
            let (first, second) = twopass::tab_disc_centres(form);
            values.extend([
                first.0.to_bits(),
                first.1.to_bits(),
                second.0.to_bits(),
                second.1.to_bits(),
                twopass::TAB_DISC_RADIUS.to_bits(),
            ]);
            for (from, to) in twopass::tab_lines(form, cut) {
                values.extend([
                    from.0.to_bits(),
                    from.1.to_bits(),
                    to.0.to_bits(),
                    to.1.to_bits(),
                ]);
            }
        }
    }
    values
}

/// The halftone's constants and the graduated radius bounds.
fn check_screen_constants() -> (f32, f32) {
    assert_eq!(twopass::SCREEN_CENTRE, (89., 50.));
    assert_eq!(twopass::SCREEN_RADIUS, 52.);
    assert_eq!(twopass::SCREEN_PERIOD, 4.);
    assert_eq!(twopass::SCREEN_ANGLE_BASE, 0.27);
    assert_eq!(twopass::SCREEN_ANGLE_STEP, 0.34);
    assert_eq!(twopass::SCREEN_DOT_RADIUS_BASE, 0.27);
    assert_eq!(twopass::SCREEN_DOT_RADIUS_GROWTH, 0.24);
    assert_eq!(twopass::SCREEN_DOT_COUNT, 517);
    let min_radius: f32 = 4. * (0.27 + 0.24 * (4. / 52. / 2.));
    let max_radius: f32 = 4. * (0.27 + 0.24 * (100. / 52. / 2.));
    assert!((min_radius - 1.1169231).abs() < 1e-5);
    assert!((max_radius - 2.0030769).abs() < 1e-5);
    (min_radius, max_radius)
}

/// One form's 517 halftone dots: all inside the 52-unit screen, with radii
/// graduated between the pinned bounds.
fn check_screen_form(form: u8, min_radius: f32, max_radius: f32) {
    let angle = 0.27 + 0.34 * f32::from(form);
    assert_eq!(twopass::screen_angle(form), angle);
    let dots = twopass::screen_dots(form);
    assert_eq!(dots.len(), 517, "form {form}");
    let mut smallest = f32::MAX;
    let mut largest = 0_f32;
    for dot in &dots {
        let reach = (dot.centre.0 - 89.).hypot(dot.centre.1 - 50.);
        assert!(reach < 52. + 1e-3, "form {form}: dot at {reach}");
        assert!(dot.radius >= min_radius - 1e-5);
        assert!(dot.radius <= max_radius + 1e-5);
        smallest = smallest.min(dot.radius);
        largest = largest.max(dot.radius);
    }
    assert!((smallest - min_radius).abs() < 1e-5);
    assert!((largest - max_radius).abs() < 1e-5);
}

/// The halftone's pinned dots for `F = 0` (0.27 radians) and `F = 4` (1.63
/// radians): the first grid point `(-48, -16)` and the last `(48, 16)`.
fn check_screen_fixture_dots() {
    let dots = twopass::screen_dots(0);
    let first = dots[0];
    let last = dots[dots.len() - 1];
    assert!(
        near(first.centre, (47.007, 21.777)),
        "first dot {:?}",
        first.centre
    );
    assert!((first.radius - 4. * (0.27 + 0.24 * (36. / 52. / 2.))).abs() < 1e-5);
    assert!(
        near(last.centre, (130.993, 78.223)),
        "last dot {:?}",
        last.centre
    );
    assert!((last.radius - 4. * (0.27 + 0.24 * (68. / 52. / 2.))).abs() < 1e-5);
    let dots = twopass::screen_dots(4);
    assert!((twopass::screen_angle(4) - 1.63).abs() < 1e-6);
    assert!(near(dots[0].centre, (107.812, 3.031)));
    assert!(near(dots[dots.len() - 1].centre, (70.188, 96.969)));
}

/// The halftone's screen grid for every form, plus its pinned fixture dots.
fn check_screen_grid() {
    let (min_radius, max_radius) = check_screen_constants();
    for form in 0..5u8 {
        check_screen_form(form, min_radius, max_radius);
    }
    check_screen_fixture_dots();
}

/// The knockout stripes' constants, their offset table and their angles.
fn check_stripe_constants() {
    assert_eq!(twopass::STRIPE_X_BASE, 53.);
    assert_eq!(twopass::STRIPE_Y, 54.);
    assert_eq!(twopass::STRIPE_SWING, 6.);
    assert_eq!(twopass::STRIPE_RADIUS, 46.);
    assert_eq!(twopass::STRIPE_ANGLE_STEP, 0.65);
    assert_eq!(twopass::STRIPE_PITCHES, [5., 8., 12., 4.]);
    assert_eq!(twopass::STRIPE_WIDTH, 1.7);
    assert_eq!(twopass::STRIPE_START, -42.);
    assert_eq!(twopass::STRIPE_LIMIT, 43.);
    assert_eq!(twopass::STRIPE_RATE, 0.84);
    // The offsets step from -42 while j < 43: 17, 11, 8 and 22 lines, the last
    // at 38, 38, 42 and 42.
    let counts = [17, 11, 8, 22];
    let lasts = [38., 38., 42., 42.];
    for cut in 0..4u8 {
        let offsets = twopass::stripe_offsets(cut);
        let pitch = [5., 8., 12., 4.][usize::from(cut)];
        assert_eq!(twopass::stripe_pitch(cut), pitch);
        assert_eq!(offsets.len(), counts[usize::from(cut)], "cut {cut}");
        assert_eq!(offsets[0], -42.);
        assert_eq!(*offsets.last().expect("a stripe"), lasts[usize::from(cut)]);
        for pair in offsets.windows(2) {
            assert!((pair[1] - pair[0] - pitch).abs() < 1e-5);
        }
    }
    for form in 0..5u8 {
        assert_eq!(twopass::stripe_angle(form), 0.65 * f32::from(form));
    }
}

/// The stripes at rest and swung: the 46-unit circle, the ±6 swing, the
/// 0.84 rad/s phase and every endpoint on the circle.
fn check_stripe_motion() {
    // At rest the circle sits at x = 53 and swings ±6 units with 0.84 rad/s.
    assert_eq!(twopass::stripe_x(0.), 53.);
    assert!((twopass::stripe_x(std::f32::consts::FRAC_PI_2) - 59.).abs() < 1e-5);
    assert!((twopass::stripe_x(-std::f32::consts::FRAC_PI_2) - 47.).abs() < 1e-5);
    assert_eq!(twopass::phase_at(0.), 0.);
    let quarter = twopass::phase_at(std::f64::consts::FRAC_PI_2 / 0.84);
    assert!((quarter - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
    // Every stripe's endpoints sit on its 46-unit circle, and a phase shift
    // moves only the circle's x.
    for cut in 0..4u8 {
        for (from, to) in twopass::stripe_segments(4, cut, 0.) {
            assert!((from.0 - 53.).hypot(from.1 - 54.) <= 46. + 1e-3);
            assert!((to.0 - 53.).hypot(to.1 - 54.) <= 46. + 1e-3);
        }
    }
    let left = twopass::stripe_segments(4, 0, 0.);
    let right = twopass::stripe_segments(4, 0, std::f32::consts::FRAC_PI_2);
    for (rest, swung) in left.iter().zip(right.iter()) {
        assert!((swung.0.0 - rest.0.0 - 6.).abs() < 1e-4);
        assert!((swung.1.0 - rest.1.0 - 6.).abs() < 1e-4);
        assert!((swung.0.1 - rest.0.1).abs() < 1e-4);
        assert!((swung.1.1 - rest.1.1).abs() < 1e-4);
    }
}

/// Fixture 01's C = 0 rest frame: F = 4 rotates the stripes by 2.6 radians and
/// the first j = -42 line runs from (98.661, 48.426) to (79.318, 16.272).
fn check_stripe_fixture() {
    let rest = twopass::stripe_segments(4, 0, 0.);
    assert_eq!(rest.len(), 17);
    assert!(near(rest[0].0, (98.661, 48.426)), "{:?}", rest[0]);
    assert!(near(rest[0].1, (79.318, 16.272)), "{:?}", rest[0]);
    assert!(near(rest[16].0, (33.802, 95.802)), "{:?}", rest[16]);
    assert!(near(rest[16].1, (7.075, 51.376)), "{:?}", rest[16]);
}

/// The knockout stripes: their 46-unit circle, swing, pitches, rotation and
/// paper width.
fn check_stripe_geometry() {
    check_stripe_constants();
    check_stripe_fixture();
    check_stripe_motion();
}

/// The folded tab's constants and its offset tables.
fn check_tab_constants() {
    assert_eq!(twopass::TAB_CENTRE, 14.);
    assert_eq!(twopass::TAB_OFFSET, 5.);
    assert_eq!(twopass::TAB_DISC_RADIUS, 9.);
    assert_eq!(twopass::TAB_ANGLE_STEP, 0.65);
    assert_eq!(twopass::TAB_PITCHES, [4., 6., 9., 3.]);
    assert_eq!(twopass::TAB_LINE_START, -9.);
    assert_eq!(twopass::TAB_LINE_LIMIT, 9.);
    assert_eq!(twopass::TAB_LINE_TOP, -7.);
    assert_eq!(twopass::TAB_LINE_BOTTOM, 8.);
    assert_eq!(twopass::TAB_LINE_WIDTH, 1.4);
    let counts = [5, 4, 3, 7];
    let lasts = [7., 9., 9., 9.];
    for cut in 0..4u8 {
        let offsets = twopass::tab_offsets(cut);
        let pitch = [4., 6., 9., 3.][usize::from(cut)];
        assert_eq!(twopass::tab_pitch(cut), pitch);
        assert_eq!(offsets.len(), counts[usize::from(cut)], "cut {cut}");
        assert_eq!(offsets[0], -9.);
        assert_eq!(*offsets.last().expect("a line"), lasts[usize::from(cut)]);
        for pair in offsets.windows(2) {
            assert!((pair[1] - pair[0] - pitch).abs() < 1e-5);
        }
    }
}

/// The folded tab's two 9-unit discs for every form: rotated by `0.65F`, 10
/// units apart, wholly inside the 28-unit mini canvas.
fn check_tab_discs() {
    for form in 0..5u8 {
        assert_eq!(twopass::tab_angle(form), 0.65 * f32::from(form));
        let (first, second) = twopass::tab_disc_centres(form);
        // The two centres stay 10 units apart, so the offset is readable at
        // every rotation.
        assert!(((first.0 - second.0).hypot(first.1 - second.1) - 10.).abs() < 1e-4);
        for centre in [first, second] {
            assert!((1. ..=27.).contains(&centre.0), "form {form}");
            assert!((1. ..=27.).contains(&centre.1), "form {form}");
            for (x, y) in twopass::circle_points(centre, 9.) {
                assert!(
                    (-1e-3..=28. + 1e-3).contains(&x) && (-1e-3..=28. + 1e-3).contains(&y),
                    "form {form}: the disc leaves the 28-unit canvas at ({x}, {y})"
                );
            }
        }
    }
}

/// Every folded line keeps its 15-unit local length and stays inside 0..28.
fn check_tab_lines() {
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for (from, to) in twopass::tab_lines(form, cut) {
                assert!(((to.0 - from.0).hypot(to.1 - from.1) - 15.).abs() < 1e-3);
                for (x, y) in [from, to] {
                    assert!((0. ..=28.).contains(&x) && (0. ..=28.).contains(&y));
                }
            }
        }
    }
}

/// Fixture 01's F = 4 tab: the local (-5, 0) disc centre lands at (18.284,
/// 11.422) and the (5, 0) centre at (9.716, 16.578); the first C = 0 line runs
/// from (25.321, 15.359) to (17.588, 2.505).
fn check_tab_fixture() {
    let (first, second) = twopass::tab_disc_centres(4);
    assert!(near(first, (18.284, 11.422)), "{first:?}");
    assert!(near(second, (9.716, 16.578)), "{second:?}");
    let lines = twopass::tab_lines(4, 0);
    assert_eq!(lines.len(), 5);
    assert!(near(lines[0].0, (25.321, 15.359)));
    assert!(near(lines[0].1, (17.588, 2.505)));
}

/// The folded tab's two 9-unit discs, its rotation and its paper lines.
fn check_tab_geometry() {
    check_tab_constants();
    check_tab_discs();
    check_tab_lines();
    check_tab_fixture();
}

#[test]
fn the_twopass_fixture_is_row_one_at_treatment_thirty_four() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 34 prints P = 42130, so P = [4, 2, 1, 3, 0] and R = 0 reads
    // F = 4, C = 0, E = 4 with D = 1006236775.
    let treatment = Treatment::new(34).unwrap();
    assert_eq!(permutation::permutation(treatment), [4, 2, 1, 3, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "42130");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_006_236_775,
            dye: 0,
            form: 4,
            index: 4,
        }
    );
    // F = 4 rotates both screens: the halftone by 1.63 radians and the stripes
    // and folded tab by 2.6 radians.
    assert_eq!(twopass::screen_angle(inputs.form), 1.63);
    assert_eq!(twopass::stripe_angle(inputs.form), 2.6);
    assert_eq!(twopass::tab_angle(inputs.form), 2.6);
    check_screen_grid();
    check_stripe_geometry();
    check_tab_geometry();
    assert_eq!(twopass::TREATMENT, 34);
}

#[test]
fn the_twopass_plate_pins_the_375_by_106_plate_and_square_corners() {
    let expanded = twopass::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (375., 106.));
    assert_eq!((expanded.narrowest, expanded.widest), (375., 375.));
    // Atlas `.folio.t33 { border-radius: 0 }`: square expanded corners.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, twopass::LINE_GAP);
    assert_eq!(expanded.gap, 12.);
    assert_eq!(
        (twopass::MONO_BASELINE - twopass::PROJECT_BASELINE - twopass::HOST_LINE),
        expanded.gap
    );
    assert_eq!(
        (
            twopass::PROJECT_BASELINE,
            twopass::MONO_BASELINE,
            twopass::HOST_LINE
        ),
        (53., 81., 16.)
    );
    assert_eq!(expanded.inset, twopass::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(twopass::V_PAD, 12.);
    assert_eq!(twopass::CANVAS_WIDTH, 375.);
    assert_eq!(twopass::CANVAS_HEIGHT, 106.);
    assert_eq!(twopass::PLATE_WIDTH, 375.);
    assert_eq!(twopass::PLATE_HEIGHT, 106.);
    // The Atlas draws the project at 32 px and the host line at 16 px: twice
    // the body.
    assert!((twopass::PROJECT_SCALE - 32. / 16.).abs() < 1e-6);
    assert_eq!(twopass::PROJECT_SCALE, 2.);
}

#[test]
fn the_twopass_text_field_pins_the_atlas_origins_and_190_column() {
    assert_eq!(twopass::TEXT_LEAD, 151.);
    assert_eq!(twopass::MONO_LEAD, 153.);
    assert_eq!(twopass::MONO_INDENT, 2.);
    assert_eq!(twopass::NAME_MAX, 190.);
    assert_eq!(twopass::TEXT_TRAIL, 34.);
    assert_eq!(
        twopass::TEXT_LEAD + twopass::NAME_MAX + twopass::TEXT_TRAIL,
        twopass::PLATE_WIDTH
    );
    assert_eq!(
        twopass::PLATE_WIDTH - twopass::TEXT_LEAD - twopass::TEXT_TRAIL,
        twopass::NAME_MAX
    );
    assert_eq!(twopass::BORDER, 1.);
}

#[test]
fn the_folded_ink_discs_keep_the_26_px_art_box_and_square_corners() {
    let tab = twopass::TAB;
    assert_eq!((tab.width, tab.height), (148., 32.));
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // Atlas `.folio.mini:is(…, .t33) { border-radius: 0 }`: square tab corners.
    assert_eq!(
        (
            tab.corners_left,
            tab.corners_right,
            tab.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::TwoPass.metrics(Density::Tab), tab);
    assert_eq!(twopass::MINI_BOX, 28.);
    let frame = twopass::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
}

#[test]
fn the_twopass_placements_pin_the_plate_and_art_boxes() {
    let identity = twopass_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 375.);
    assert_eq!(expanded.rect.height(), 106.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    assert_eq!(expanded.mask, twopass::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!(expanded.mask.width(), 373.);
    assert_eq!(expanded.mask.height(), 104.);
    let room = expanded.rect.width() - twopass::TEXT_LEAD - twopass::TEXT_TRAIL;
    assert_eq!(room, twopass::NAME_MAX);
    // The folded tab keeps the 26 px art box at the leading inset.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, twopass::tab_box(tab.rect, twopass::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    let frame = twopass::Frame::expanded(expanded.rect);
    assert_eq!(frame.x, expanded.rect.left);
    assert_eq!(frame.y, expanded.rect.top);
    assert_eq!(frame.u, 1.);
    // A plate grown for larger text centres the 106-unit canvas vertically.
    let grown = twopass::Frame::expanded(Rect::new(0., 0., 375., 132.));
    assert_eq!(grown.y, 13.);
}

#[test]
fn the_project_is_fitted_to_the_atlas_190_column() {
    let identity = twopass_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.display.project.as_deref(), Some("agent-tubes"));
    let heading = twopass_identity("Sidebar rewrite and verification sweep");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(!project.is_empty(), "{project:?}");
    // The host line is fitted inside the same 190-unit room, never dropping
    // the ordinal or the code.
    assert_eq!(text(&elided.display, Role::Ordinal), Some("#1"));
    assert_eq!(text(&elided.display, Role::Code), Some("KJ"));
}

#[test]
fn twopass_is_style_thirty_four_and_pins_the_sibling_fallbacks() {
    // Treatment 34 is Two Pass; 33 is Palace, 35 is Raster Rush, 36 is
    // WindowShade, 32 is Cut & Paste, 30 is Fair Isle, 31 is Float and 29 is
    // Gold Seam; 37 and 38 keep the fallback and 39 is Tracker.
    assert_eq!(Style::of(Treatment::new(34).unwrap()), Style::TwoPass);
    assert_eq!(Style::of(Treatment::new(33).unwrap()), Style::Palace);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::new(32).unwrap()), Style::CutPaste);
    assert_eq!(Style::of(Treatment::new(31).unwrap()), Style::Float);
    assert_eq!(Style::of(Treatment::new(30).unwrap()), Style::FairIsle);
    assert_eq!(Style::of(Treatment::new(29).unwrap()), Style::GoldSeam);
    assert_eq!(Style::of(Treatment::new(28).unwrap()), Style::Bower);
    assert_eq!(Style::of(Treatment::new(27).unwrap()), Style::Breakwater);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
    assert_eq!(Style::TwoPass.metrics(Density::Expanded), twopass::EXPANDED);
    assert_eq!(Style::TwoPass.metrics(Density::Tab), twopass::TAB);
    assert_eq!(Style::TwoPass.stub(), 0.);
    assert!((Style::TwoPass.project_size(15.) - 30.).abs() < 1e-4);
    assert_eq!(Style::TwoPass.project_size(12.), 24.);
    assert_eq!(Style::TwoPass.lead(), twopass::TEXT_LEAD);
    assert_eq!(Style::TwoPass.trail(), twopass::TEXT_TRAIL);
    assert_eq!(Style::TwoPass.pad(), twopass::V_PAD);
}

#[test]
fn out_of_range_forms_and_cuts_clamp_to_the_first_design() {
    assert_eq!(twopass::clamped_form(5), 0);
    assert_eq!(twopass::clamped_form(u8::MAX), 0);
    assert_eq!(twopass::clamped_cut(4), 0);
    assert_eq!(twopass::clamped_cut(u8::MAX), 0);
    assert_eq!(twopass::screen_angle(u8::MAX), twopass::screen_angle(0));
    assert_eq!(twopass::screen_dots(u8::MAX), twopass::screen_dots(0));
    assert_eq!(twopass::stripe_angle(u8::MAX), 0.);
    assert_eq!(twopass::stripe_pitch(u8::MAX), 5.);
    assert_eq!(twopass::stripe_offsets(u8::MAX), twopass::stripe_offsets(0));
    assert_eq!(
        twopass::stripe_segments(u8::MAX, u8::MAX, 0.),
        twopass::stripe_segments(0, 0, 0.)
    );
    assert_eq!(twopass::tab_angle(u8::MAX), 0.);
    assert_eq!(twopass::tab_pitch(u8::MAX), 4.);
    assert_eq!(twopass::tab_offsets(u8::MAX), twopass::tab_offsets(0));
    assert_eq!(
        twopass::tab_disc_centres(u8::MAX),
        twopass::tab_disc_centres(0)
    );
    assert_eq!(
        twopass::tab_lines(u8::MAX, u8::MAX),
        twopass::tab_lines(0, 0)
    );
    assert_eq!(twopass::screen_dots(0).len(), twopass::SCREEN_DOT_COUNT);
}
