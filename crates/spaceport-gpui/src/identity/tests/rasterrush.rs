// ABOUTME: Pins Raster Rush (Atlas volumeArt ix = 19, D3.35): the 404 × 117 demoscene plate, its sunset, sun, stars, ridge, grid, chrome host and folded sun.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::rasterrush;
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

/// One owner at treatment 35, with the owner's accepted slot and code.
pub(super) fn rasterrush_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(rasterrush::TREATMENT).unwrap())
}

/// The plate's material on the Atlas dark study's paper (Atlas `volumeInk`
/// `k = 34`: `luminance(#160f37) < .32`, so `dark` is true in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(rasterrush::stock(wash, mode, field)), field, theme)
}

/// The tint hue the wash and ink use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    rasterrush::hue(tint, theme)
}

/// Points pushed into a shape signature, bit for bit.
fn push_points(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits at rest: the slits, the seeded stars, the
/// ridge and the grid in the expanded plate, and the turned cuts in the folded
/// tab. Two fixtures that drew the same design would answer the same shape.
pub(super) fn shape_at(form: u8, cut: u8, detail: u32, density: Density) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut), detail];
    match density {
        Density::Expanded => {
            for slit in rasterrush::sun_slits(form, cut) {
                push_points(&mut values, &slit);
            }
            for star in rasterrush::stars(detail) {
                values.extend([star.x.to_bits(), star.y.to_bits(), star.r.to_bits()]);
            }
            push_points(&mut values, &rasterrush::terrain_points(form));
            for index in rasterrush::GRID_FIRST..=rasterrush::GRID_LAST {
                let (from, to) = rasterrush::grid_line(index);
                push_points(&mut values, &[from, to]);
            }
        }
        Density::Tab => {
            for slit in rasterrush::tab_slits(form, cut) {
                push_points(&mut values, &slit);
            }
        }
    }
    values
}

#[test]
fn the_rasterrush_fixture_is_row_one_at_treatment_thirty_five() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 35 prints P = 42130, so P = [4, 2, 1, 3, 0] and R = 0 reads
    // F = 4, C = 0, E = 4 with D = 957376538.
    let treatment = Treatment::new(35).unwrap();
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
            detail: 957_376_538,
            dye: 0,
            form: 4,
            index: 4,
        }
    );
    assert_eq!(rasterrush::TREATMENT, 35);
    // F = 4 draws 1 + F = 5 slits in the expanded sun and 5 cuts in the tab.
    assert_eq!(rasterrush::slit_count(inputs.form), 5);
    let slits = rasterrush::sun_slits(inputs.form, inputs.cut);
    assert_eq!(slits.len(), 5);
    assert_eq!(
        slits[0],
        [(271., 22.), (374., 22.), (374., 26.), (271., 26.)]
    );
    assert_eq!(slits[4][0], (271., 58.));
    assert!((slits[4][2].1 - 63.28).abs() < 1e-4, "{}", slits[4][2].1);
    let tab = rasterrush::tab_slits(inputs.form, inputs.cut);
    assert_eq!(tab.len(), 5);
    assert_eq!(tab[0], [(0., 6.), (28., 6.), (28., 8.35), (0., 8.35)]);
    // The ridge's first and last feet and two sampled weights.
    let terrain = rasterrush::terrain_points(inputs.form);
    assert_eq!(terrain.len(), 193);
    assert_eq!(terrain[0], (217., 100.));
    assert_eq!(terrain[192], (407., 100.));
    assert!((terrain[1].1 - 61.750665).abs() < 1e-3, "{}", terrain[1].1);
    assert!(
        (terrain[101].1 - 78.86011).abs() < 1e-3,
        "{}",
        terrain[101].1
    );
    // The star stream's first star for D = 957376538.
    let stars = rasterrush::stars(inputs.detail);
    assert_eq!(stars.len(), 55);
    assert!((stars[0].x - 316.0519).abs() < 1e-3, "{}", stars[0].x);
    assert!((stars[0].y - 14.406963).abs() < 1e-3, "{}", stars[0].y);
    assert!((stars[0].r - 0.430008).abs() < 1e-4, "{}", stars[0].r);
}

#[test]
fn the_rasterrush_plate_pins_the_404_by_117_plate_and_corners() {
    let expanded = rasterrush::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (404., 117.));
    assert_eq!((expanded.narrowest, expanded.widest), (404., 404.));
    // Atlas `.folio.t34 { border-radius: 5px }`: 5 px expanded corners.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (5., 5., 5.)
    );
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, rasterrush::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(rasterrush::V_PAD, 12.);
    assert_eq!(rasterrush::CANVAS_WIDTH, 404.);
    assert_eq!(rasterrush::CANVAS_HEIGHT, 117.);
    assert_eq!(rasterrush::PLATE_WIDTH, 404.);
    assert_eq!(rasterrush::PLATE_HEIGHT, 117.);
    assert_eq!(rasterrush::PROJECT_SCALE, 1.);
    assert!((rasterrush::HOST_SCALE - 65. / 14.).abs() < 1e-6);
    assert_eq!((rasterrush::HOST_SIZE, rasterrush::LINE_SIZE), (65., 14.));
    assert_eq!(rasterrush::HOST_MAX_WIDTH, 239.);
    assert_eq!(rasterrush::BORDER, 1.);
}

#[test]
fn the_rasterrush_strip_pins_the_204_by_21_plain_strip_and_199_room() {
    assert_eq!(
        (
            rasterrush::STRIP_LEFT,
            rasterrush::STRIP_TOP,
            rasterrush::STRIP_WIDTH,
            rasterrush::STRIP_HEIGHT
        ),
        (12., 65., 204., 21.)
    );
    assert_eq!(rasterrush::TEXT_LEAD, 17.);
    assert_eq!(rasterrush::NAME_MAX, 199.);
    assert_eq!(rasterrush::TEXT_TRAIL, 188.);
    assert_eq!(
        rasterrush::TEXT_LEAD + rasterrush::NAME_MAX + rasterrush::TEXT_TRAIL,
        rasterrush::PLATE_WIDTH
    );
    assert_eq!(rasterrush::SEPARATOR, "   ");
    // The standard plate stays 117 at the 12 px and 14 px bodies and grows
    // once the host's capitals outgrow it at 200% text.
    assert_eq!(rasterrush::plate_height(TEXT_SIZE), 117.);
    assert_eq!(rasterrush::plate_height(14.), 117.);
    assert!(rasterrush::plate_height(28.) > 117.);
}

#[test]
fn the_sun_and_sky_pin_the_atlas_geometry() {
    assert_eq!(rasterrush::SUN_CENTRE, (324., 58.));
    assert_eq!(rasterrush::SUN_RADIUS, 47.);
    assert_eq!(rasterrush::SUN_SLIT_CENTRE, (324., 54.));
    assert_eq!(rasterrush::SUN_CLIP, (265., 5., 110., 80.));
    assert_eq!(
        (
            rasterrush::SUN_GRADIENT_TOP,
            rasterrush::SUN_GRADIENT_BOTTOM
        ),
        (12., 94.)
    );
    assert_eq!(rasterrush::SUN_SAMPLES, 64);
    // C = 1 turns the first slit about (324, 54) by 45°.
    let turned = rasterrush::sun_slits(4, 1)[0][0];
    assert!((turned.0 - 309.1507).abs() < 1e-3, "{}", turned.0);
    assert!((turned.1 + 6.1041).abs() < 1e-3, "{}", turned.1);
    // The sky's four stops at thirds.
    assert_eq!(rasterrush::SKY_HEIGHT, 85.);
    assert!((rasterrush::SKY_STOP[1] - 85. / 3.).abs() < 1e-5);
    assert!((rasterrush::SKY_STOP[2] - 170. / 3.).abs() < 1e-5);
    assert_eq!(rasterrush::SKY_STOP[3], 85.);
    assert_eq!(rasterrush::SKY_STOP_ALPHA, 0x99);
}

#[test]
fn the_one_and_two_cut_discs_pin_all_four_angles() {
    // The issue asks to compare one-cut and two-cut discs at all four angles:
    // F = 0 draws one slit, F = 1 two, and C turns both about (324, 54) by
    // C·π/4. The first slit's leading corner pins each angle.
    let first_corners = [
        (271., 22.),
        (309.1507, -6.1041),
        (356., 1.),
        (384.104, 39.1503),
    ];
    for form in 0..=1u8 {
        assert_eq!(rasterrush::sun_slits(form, 0).len(), 1 + form as usize);
        let mut angles = std::collections::BTreeSet::new();
        for cut in 0..4u8 {
            let slits = rasterrush::sun_slits(form, cut);
            assert_eq!(slits.len(), 1 + form as usize);
            let corner = slits[0][0];
            let want = first_corners[usize::from(cut)];
            assert!(
                (corner.0 - want.0).abs() < 1e-3,
                "form {form} cut {cut}: {corner:?}"
            );
            assert!(
                (corner.1 - want.1).abs() < 1e-3,
                "form {form} cut {cut}: {corner:?}"
            );
            angles.insert(format!("{:.3},{:.3}", corner.0, corner.1));
        }
        assert_eq!(angles.len(), 4, "form {form} repeats an angle");
    }
    // The folded cuts use the same four angles about (14, 14).
    let tab_corners = [(0., 6.), (9.7574, -1.5564), (22., 0.), (29.5564, 9.7574)];
    for form in 0..=1u8 {
        let mut angles = std::collections::BTreeSet::new();
        for cut in 0..4u8 {
            let cuts = rasterrush::tab_slits(form, cut);
            assert_eq!(cuts.len(), 1 + form as usize);
            let corner = cuts[0][0];
            let want = tab_corners[usize::from(cut)];
            assert!(
                (corner.0 - want.0).abs() < 1e-3,
                "form {form} cut {cut}: {corner:?}"
            );
            assert!(
                (corner.1 - want.1).abs() < 1e-3,
                "form {form} cut {cut}: {corner:?}"
            );
            angles.insert(format!("{:.3},{:.3}", corner.0, corner.1));
        }
        assert_eq!(angles.len(), 4, "form {form} repeats a folded angle");
    }
}

#[test]
fn the_ridge_grid_and_scroll_pin_the_atlas_geometry() {
    assert_eq!(rasterrush::GRID_TOP, 83.);
    assert_eq!(rasterrush::GRID_FIRST, -9);
    assert_eq!(rasterrush::GRID_LAST, 9);
    assert_eq!(rasterrush::GRID_LINES, 19);
    assert_eq!(rasterrush::grid_line(0), ((201., 83.), (201., 117.)));
    assert_eq!(rasterrush::grid_line(-9), ((39., 83.), (-357., 117.)));
    assert_eq!(rasterrush::grid_line(9), ((363., 83.), (759., 117.)));
    assert_eq!(rasterrush::GRID_STROKE, 0.8);
    assert_eq!(rasterrush::GRID_ALPHA, 0xa4);
    assert_eq!(rasterrush::SCROLL_LINES, 8);
    assert_eq!(rasterrush::SCROLL_RATE, 0.96);
    assert_eq!(rasterrush::SCROLL_STROKE, 0.86);
    assert_eq!(rasterrush::SCROLL_ALPHA, 0xc4);
    // The terrain's wave at the first, fiftieth and last samples.
    let ridge = rasterrush::terrain_points(4);
    assert!((ridge[1].1 - 61.750665).abs() < 1e-3);
    assert!((ridge[51].1 - 75.70472).abs() < 1e-3);
    assert!((ridge[191].1 - 83.83419).abs() < 1e-3);
}

#[test]
fn the_chrome_host_pins_the_atlas_transform_and_maximum() {
    assert_eq!(rasterrush::CHROME_BASELINE, 60.);
    assert_eq!(rasterrush::SHADOW_BASELINE, 63.);
    assert_eq!(rasterrush::SHADOW_OFFSET_X, 3.);
    assert_eq!(rasterrush::HOST_SHEAR, -0.19);
    assert_eq!(rasterrush::host_origin(0., 60.), (16.6, 60.));
    assert!((rasterrush::host_origin(3., 63.).0 - 19.03).abs() < 1e-4);
    assert!((rasterrush::host_point(0., 60., 20., 10.).0 - 34.2).abs() < 1e-4);
    assert_eq!(rasterrush::host_fit(239.), 1.);
    assert!((rasterrush::host_fit(478.) - 0.5).abs() < 1e-6);
}

#[test]
fn the_chrome_gradient_pins_its_stops_bands_and_clamp() {
    assert_eq!(
        rasterrush::CHROME_FRACTIONS,
        [0., 0.25, 0.47, 0.495, 0.5, 0.8, 1.]
    );
    assert_eq!(
        (
            rasterrush::CHROME_TOP,
            rasterrush::CHROME_BOTTOM,
            rasterrush::CHROME_BANDS
        ),
        (8., 61., 13)
    );
    let stops = [1, 2, 3, 4, 5, 6, 7];
    assert_eq!(rasterrush::chrome_colour_at(0., stops), 1);
    assert_eq!(rasterrush::chrome_colour_at(61., stops), 7);
    assert_eq!(rasterrush::chrome_colour_at(200., stops), 7);
    let bands = rasterrush::chrome_bands(stops);
    assert_eq!(bands.len(), rasterrush::CHROME_BANDS);
    assert_eq!((bands[0].top, bands[0].bottom), (0., 8.));
    assert_eq!(bands[0].colour, 1);
    assert_eq!((bands[12].top, bands[12].bottom), (61., 117.));
    assert_eq!(bands[12].colour, 7);
    for pair in bands.windows(2) {
        assert!((pair[0].bottom - pair[1].top).abs() < 1e-6);
    }
    assert!(bands.iter().any(|band| (band.top - 32.91).abs() < 1e-4));
    assert!(bands.iter().any(|band| (band.bottom - 34.5).abs() < 1e-4));
    // A vertical two-stop gradient clamps outside its run.
    assert_eq!(rasterrush::disc_gradient_at(0., 12., 94., 10, 20), 10);
    assert_eq!(rasterrush::disc_gradient_at(200., 12., 94., 10, 20), 20);
    assert_eq!(rasterrush::disc_gradient_at(53., 12., 94., 10, 20), 15);
}

#[test]
fn the_star_field_follows_the_atlas_park_miller_sequence() {
    let detail = 957_376_538_u32;
    assert_eq!(rasterrush::GENERATOR_MULTIPLIER, 16_807);
    assert_eq!(rasterrush::GENERATOR_MODULUS, 2_147_483_647);
    assert_eq!(rasterrush::GENERATOR_SPAN, 2_147_483_646.);
    let field = rasterrush::stars(detail);
    let again = rasterrush::stars(detail);
    assert_eq!(field, again, "the star field is deterministic");
    assert_eq!(field.len(), rasterrush::STAR_COUNT);
    // The first three draws advance the stream for x, y and radius in order.
    let mut state = u64::from(detail);
    let mut next = || {
        state = (state * 16_807) % 2_147_483_647;
        ((state as f64 - 1.) / 2_147_483_646.) as f32
    };
    let (x, y, r) = (next() * 404., next() * 63., next() * 0.94);
    assert!((field[0].x - x).abs() < 1e-4);
    assert!((field[0].y - y).abs() < 1e-4);
    assert!((field[0].r - r).abs() < 1e-5);
    for star in &field {
        assert!((0. ..=404.).contains(&star.x));
        assert!((0. ..=63.).contains(&star.y));
        assert!((0. ..0.94).contains(&star.r));
    }
    assert_ne!(rasterrush::stars(detail + 1), field);
    assert_eq!(rasterrush::STAR_ALPHA, 0xbb);
    assert_eq!(rasterrush::paint_with_alpha(0xFFF8FB, 0xbb), 0xFFF8_FBBB);
    assert_eq!(rasterrush::opaque(0x160F37), 0x160F_37FF);
}

#[test]
fn the_folded_sun_keeps_the_26_px_art_box_and_five_px_corners() {
    let tab = rasterrush::TAB;
    assert_eq!((tab.width, tab.height), (148., 32.));
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // Atlas `.folio.mini { border-radius: 5px }`, which `.folio.t34` does not
    // override; `t34` is in neither the zero group nor the pill group.
    assert_eq!(
        (
            tab.corners_left,
            tab.corners_right,
            tab.corners_bottom_right
        ),
        (5., 5., 5.)
    );
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::RasterRush.metrics(Density::Tab), tab);
    assert_eq!(rasterrush::MINI_BOX, 28.);
    let frame = rasterrush::Frame::tab(tab);
    assert!((frame.ux - 26. / 28.).abs() < 1e-6);
    assert!((frame.uy - 26. / 28.).abs() < 1e-6);
    // The 13-unit sun and its gradient box (1, 27), sampled 32 times.
    assert_eq!(rasterrush::TAB_SUN_CENTRE, (14., 14.));
    assert_eq!(rasterrush::TAB_SUN_RADIUS, 13.);
    assert_eq!(rasterrush::TAB_SUN_GRADIENT_TOP, 1.);
    assert_eq!(rasterrush::TAB_SUN_GRADIENT_BOTTOM, 27.);
    assert_eq!(rasterrush::TAB_SUN_SAMPLES, 32);
    // The cuts are 28 wide at 2.35 high on a 4-unit pitch from y = −8.
    let cuts = rasterrush::tab_slits(4, 0);
    assert_eq!(cuts.len(), 5);
    assert_eq!(cuts[1][0], (0., 10.));
    assert!((cuts[4][0].1 - 22.).abs() < 1e-5);
    assert!((cuts[2][2].1 - 16.35).abs() < 1e-4);
    // A sector's mid height is the centroid radius at its mid angle.
    let mid = rasterrush::sector_mid_y((14., 14.), 13., 0, 4);
    assert!((mid - (14. + 13. * (2. / 3.) * 0.70710677)).abs() < 1e-3);
    // The folded tab turns its cuts too.
    let turned = rasterrush::tab_slits(4, 1)[0][0];
    assert!((turned.0 - 9.7574).abs() < 1e-3, "{}", turned.0);
    assert!((turned.1 + 1.5564).abs() < 1e-3, "{}", turned.1);
}

#[test]
fn the_rasterrush_placements_pin_the_plate_and_art_boxes() {
    let identity = rasterrush_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 404.);
    assert_eq!(expanded.rect.height(), 117.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    assert_eq!(expanded.mask, rasterrush::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!(expanded.mask.width(), 402.);
    let room = expanded.rect.width() - rasterrush::TEXT_LEAD - rasterrush::TEXT_TRAIL;
    assert_eq!(room, rasterrush::NAME_MAX);
    let frame = rasterrush::Frame::expanded(expanded.rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(
        frame.point(12., 65.),
        (expanded.rect.left + 12., expanded.rect.top + 65.)
    );
    // A grown plate stretches the sheet vertically with it.
    let grown = rasterrush::Frame::expanded(Rect::new(0., 0., 404., 234.));
    assert_eq!((grown.ux, grown.uy), (1., 2.));
    // The folded tab keeps the 26 px art box at the leading inset.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, rasterrush::tab_box(tab.rect, rasterrush::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn the_host_and_project_are_fitted_to_the_atlas_strip_and_max() {
    let identity = rasterrush_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.display.project.as_deref(), Some("agent-tubes"));
    let heading = rasterrush_identity("Sidebar rewrite and verification sweep");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(!project.is_empty(), "{project:?}");
    assert_eq!(text(&elided.display, Role::Ordinal), Some("#1"));
    assert_eq!(text(&elided.display, Role::Code), Some("KJ"));
    // A host past the Atlas 239 px maximum is elided rather than clipped.
    let long = commit(
        FIRST,
        "Sidebar rewrite",
        "an-exceptionally-long-host-name-that-must-fit-the-atlas-maximum",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(rasterrush::TREATMENT).unwrap());
    let fitted = placed(&long, Density::Expanded);
    let host = text(&fitted.display, Role::Host).expect("a host line");
    assert!(host.contains(spaceport_truncate::ELLIPSIS), "{host:?}");
    assert!(!host.is_empty(), "{host:?}");
    // The fitted host shaped at 65/14 of the body fits the 239 px maximum when
    // measured with the test advance.
    let width = advance(
        Role::Host,
        &display::isolate(host),
        rasterrush::host_size(TEXT_SIZE),
    );
    assert!(width <= rasterrush::HOST_MAX_WIDTH + 1.0, "{width}");
}

#[test]
fn rasterrush_is_style_thirty_five_and_pins_the_sibling_fallbacks() {
    // Treatment 35 is Raster Rush; 36 is WindowShade, 37 and 38 keep Callsign,
    // 39 is Tracker and 34 is not
    // Raster Rush (no off-by-one: the Atlas table puts Raster Rush at
    // volume[19], treatment 35, and Herbarium at 26). The issue's "26 → Raster
    // Rush" is a template slip; 26 stays Herbarium.
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_ne!(Style::of(Treatment::new(34).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::new(33).unwrap()), Style::Palace);
    assert_eq!(Style::of(Treatment::new(32).unwrap()), Style::CutPaste);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
    assert_eq!(
        Style::RasterRush.metrics(Density::Expanded),
        rasterrush::EXPANDED
    );
    assert_eq!(Style::RasterRush.metrics(Density::Tab), rasterrush::TAB);
    assert_eq!(Style::RasterRush.stub(), 0.);
    assert!((Style::RasterRush.project_size(15.) - 15.).abs() < 1e-4);
    assert_eq!(Style::RasterRush.lead(), rasterrush::TEXT_LEAD);
    assert_eq!(Style::RasterRush.trail(), rasterrush::TEXT_TRAIL);
    assert_eq!(Style::RasterRush.pad(), rasterrush::V_PAD);
}

#[test]
fn the_motion_geometry_pins_the_scrolling_lines_and_glint() {
    let rest = rasterrush::scroll_lines(0.);
    assert_eq!(rest.len(), 8);
    let expected = [
        83., 83.53125, 85.125, 87.78125, 91.5, 96.28125, 102.125, 109.03125,
    ];
    for (got, want) in rest.iter().zip(expected) {
        assert!((got - want).abs() < 1e-4, "{got} against {want}");
    }
    // .96 rows a second: one second moves the first line by .4896.
    assert!((rasterrush::scroll_line_y(0, 1.) - 83.4896).abs() < 1e-3);
    for y in rasterrush::scroll_lines(2.5) {
        assert!((83. ..=117.).contains(&y), "{y}");
    }
    // The wrap period is 8 / .96 seconds, and index 8 aliases index 0.
    let period = 8. / 0.96;
    for (a, b) in rasterrush::scroll_lines(period)
        .iter()
        .zip(rasterrush::scroll_lines(0.))
    {
        assert!((a - b).abs() < 1e-3, "{a} against {b}");
    }
    assert!((rasterrush::scroll_line_y(8, 1.) - rasterrush::scroll_line_y(0, 1.)).abs() < 1e-5);
    // The glint at rest: a four-point star at (245, 24), inner 1.7, outer 7.
    let glint = rasterrush::glint_points(0.);
    assert_eq!(glint.len(), 8);
    assert_eq!(glint[0], (252., 24.));
    assert!((glint[2].1 - 31.).abs() < 1e-4, "{:?}", glint[2]);
    assert!((glint[4].0 - 238.).abs() < 1e-4, "{:?}", glint[4]);
    for (index, &(x, y)) in glint.iter().enumerate() {
        let radius = (x - 245.).hypot(y - 24.);
        let want = if index % 2 == 1 { 1.7 } else { 7.0 };
        assert!((radius - want).abs() < 1e-4, "vertex {index}: {radius}");
    }
    let moved = rasterrush::glint_points(1.);
    let centre_x = 245. + 4. * (1.0_f64).sin() as f32;
    let outer = 7. + 4. * (3.0_f64).sin() as f32;
    assert!((moved[0].0 - (centre_x + outer)).abs() < 1e-3);
    assert_eq!(moved[0].1, 24.);
    // The clock stands still where the plate may not animate and on the tab.
    assert_eq!(rasterrush::clock(false, Density::Expanded), 0.);
    assert_eq!(rasterrush::clock(true, Density::Tab), 0.);
    assert_eq!(rasterrush::clock(false, Density::Tab), 0.);
}

#[test]
fn out_of_range_forms_and_cuts_clamp_to_the_first_design() {
    assert_eq!(rasterrush::clamped_form(5), 0);
    assert_eq!(rasterrush::clamped_form(u8::MAX), 0);
    assert_eq!(rasterrush::clamped_cut(4), 0);
    assert_eq!(rasterrush::clamped_cut(u8::MAX), 0);
    assert_eq!(rasterrush::slit_count(u8::MAX), 1);
    assert_eq!(
        rasterrush::sun_slits(u8::MAX, u8::MAX),
        rasterrush::sun_slits(0, 0)
    );
    assert_eq!(
        rasterrush::tab_slits(u8::MAX, u8::MAX),
        rasterrush::tab_slits(0, 0)
    );
    assert_eq!(
        rasterrush::terrain_points(u8::MAX),
        rasterrush::terrain_points(0)
    );
    assert_eq!(
        rasterrush::grid_line(-99),
        rasterrush::grid_line(rasterrush::GRID_FIRST)
    );
    assert_eq!(
        rasterrush::grid_line(99),
        rasterrush::grid_line(rasterrush::GRID_LAST)
    );
    assert_eq!(
        rasterrush::sector_points((0., 0.), 1., 0, 0),
        rasterrush::sector_points((0., 0.), 1., 0, 1)
    );
    assert_eq!(rasterrush::burst_points((0., 0.), 0, 1., 2.).len(), 2);
    assert_eq!(rasterrush::circle_points((0., 0.), 1.).len(), 64);
    assert_eq!(rasterrush::host_fit(0.), 1.);
    assert_eq!(rasterrush::disc_gradient_at(5., 12., 12., 10, 20), 10);
    assert_eq!(rasterrush::paint_with_alpha(0x123456, 0x1ff), 0x1234_56FF);
}
