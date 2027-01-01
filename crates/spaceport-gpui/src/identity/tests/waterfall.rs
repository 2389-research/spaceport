// ABOUTME: Pins Waterfall (PRD §35): the 372 × 112 spectrum plate, its profiles, alignments, playhead and folded tab.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::waterfall;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
pub(super) const TEXT_SIZE: f32 = 12.;

/// Seven-tenths of a character's size a character, ignoring bidi isolates,
/// which carry no width in the model's advance.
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

/// One owner at treatment 10, with the owner's accepted slot and code.
pub(super) fn waterfall_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(waterfall::TREATMENT).unwrap())
}

/// The plate's material on the deep field Waterfall keeps (PRD §35).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(wash), field, theme)
}

/// One spectrum's shape as plain numbers: every segment's column, step and
/// top edge, in drawing order. Two fixtures that drew the same form would
/// answer the same shape.
pub(super) fn shape(segments: &[waterfall::Segment]) -> Vec<(usize, usize, u32)> {
    segments
        .iter()
        .map(|segment| (segment.column, segment.step, segment.top.to_bits()))
        .collect()
}

/// The fixture-01 spectrum's playhead-free shape at `density`, as the model
/// draws it for `form`, `cut` and `detail`: the segments alone, in ramp ink,
/// never the playhead's pale overlay.
pub(super) fn fixed_shape(
    form: u8,
    cut: u8,
    detail: u32,
    density: Density,
) -> Vec<(usize, usize, u32)> {
    shape(&waterfall::spectrum(form, cut, detail, density))
}

#[test]
fn the_waterfall_sheet_fixture_is_row_one_at_treatment_ten() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 10 prints P = 21340 (PRD §11 table, §35), so P = [2, 1, 3, 4,
    // 0] and R = 0 reads F = 2, C = 0, E = 2 with D = 1209971899 (PRD §35).
    let treatment = Treatment::new(10).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 1, 3, 4, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "21340");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_209_971_899,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    // F = 2 is the V profile and C = 0 the bottom alignment, so the pinned
    // frame's spectrum is the V lit from the strip's bottom row.
    assert_eq!(
        waterfall::profile_of(inputs.form),
        waterfall::Profile::Valley
    );
    assert_eq!(
        waterfall::alignment(inputs.cut),
        waterfall::Alignment::Bottom
    );
    // The D-seeded envelope of the pinned frame: column 0 is the V's full
    // 0.12 + 0.82 height plus its 0.07 noise draw, the middle column nearly
    // empty, and the last column rising again.
    let heights = waterfall::heights(inputs.form, inputs.detail, waterfall::COLUMNS);
    assert_eq!(heights.len(), waterfall::COLUMNS);
    assert!((heights[0] - 0.9880813).abs() < 1e-6, "{}", heights[0]);
    assert!((heights[1] - 0.9482466).abs() < 1e-6, "{}", heights[1]);
    assert!((heights[60] - 0.1383616).abs() < 1e-6, "{}", heights[60]);
    assert!((heights[121] - 0.9687226).abs() < 1e-6, "{}", heights[121]);
    // The pinned frame's segment counts: ten segments across the V's full
    // columns, thinning around the middle and rising again.
    let counts: Vec<usize> = heights
        .iter()
        .map(|&height| waterfall::segment_count(height))
        .collect();
    assert_eq!(&counts[..12], &[10, 10, 10, 10, 10, 10, 10, 9, 9, 9, 9, 8]);
    assert_eq!(counts.iter().sum::<usize>(), 756);
    assert_eq!(*counts.iter().min().unwrap(), 2);
    assert_eq!(*counts.iter().max().unwrap(), waterfall::SEGMENTS);
    // Column 0's ten rows on the Atlas's 3.35 pitch, 5 units off the canvas
    // bottom, bottom-first.
    let segments = waterfall::spectrum(inputs.form, inputs.cut, inputs.detail, Density::Expanded);
    let column: Vec<f32> = segments
        .iter()
        .filter(|segment| segment.column == 0)
        .map(|segment| segment.top)
        .collect();
    assert_eq!(column.len(), 10);
    assert_eq!(column[0], 103.);
    assert!((column[1] - 99.65).abs() < 1e-4, "{}", column[1]);
    assert!((column[9] - 72.85).abs() < 1e-4, "{}", column[9]);
    // Every segment is drawn at the sheet's 2 × 2.45 size on a 3-unit pitch.
    let (x, y, width, height) = waterfall::segment_rect(&segments[0], Density::Expanded);
    assert_eq!((x, y, width, height), (8., 103., 2., 2.45));
    let (x, ..) = waterfall::segment_rect(&segments[10], Density::Expanded);
    assert_eq!(x, 11.);
}

#[test]
fn the_waterfall_plate_pins_the_372_by_112_plate() {
    let expanded = waterfall::EXPANDED;
    assert_eq!(expanded.width, 372.);
    assert_eq!(expanded.height, 112.);
    assert_eq!((expanded.narrowest, expanded.widest), (372., 372.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (4., 4., 4.)
    );
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, waterfall::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(waterfall::V_PAD, 12.);
    assert_eq!(waterfall::CANVAS_WIDTH, 380.);
    assert_eq!(waterfall::CANVAS_HEIGHT, 108.);
    assert_eq!(waterfall::PLATE_WIDTH, 372.);
    assert_eq!(waterfall::PLATE_HEIGHT, 112.);
    // 8.5% of the 372 px plate against the sheet's 15 px host.
    assert_eq!(waterfall::PROJECT_SCALE, 2.108);
    assert!((waterfall::PROJECT_SCALE - 372. * 0.085 / 15.).abs() < 1e-4);
}

#[test]
fn the_waterfall_lead_trail_and_strip_pin_the_sheet() {
    // The text column starts at 5% of the plate and stops before the sheet's
    // 262nd unit, the left edge of the first meter mark.
    assert!((waterfall::TEXT_LEAD - 18.6).abs() < 1e-4);
    assert!((waterfall::TEXT_LEAD - 372. * 0.05).abs() < 1e-4);
    assert_eq!(waterfall::METER_X, 262.);
    assert!((waterfall::TEXT_TRAIL - 115.5158).abs() < 1e-3);
    assert!((waterfall::TEXT_TRAIL - 118. * 372. / 380.).abs() < 1e-4);
    assert!(
        (372. - waterfall::TEXT_LEAD - waterfall::TEXT_TRAIL - 237.8842).abs() < 1e-3,
        "the room the words keep"
    );
    // The reserved dark lower strip: the ten-row band's top row stands 38.5
    // sheet units above the canvas bottom, 39.93 px on the 372 px plate.
    assert_eq!(waterfall::SEGMENTS, 10);
    assert_eq!(waterfall::COLUMNS, 122);
    assert!((waterfall::STRIP_TOP - 69.5).abs() < 1e-4);
    assert!((waterfall::strip_height(372.) - 39.9259).abs() < 1e-4);
    assert!((waterfall::strip_height(372.) - 38.5 * 112. / 108.).abs() < 1e-4);
    assert!((waterfall::title_height(372., 112.) - 72.0741).abs() < 1e-4);
    // The ten-row band holds ten segments, so the ten-row pitch and height put
    // the top row inside the strip.
    let top_row = waterfall::ROW_BOTTOM + 9. * waterfall::ROW_PITCH + waterfall::ROW_HEIGHT;
    assert!(top_row < 108., "{top_row}");
    let folded_top = waterfall::FOLDED_ROW_BOTTOM
        + 9. * waterfall::FOLDED_ROW_PITCH
        + waterfall::FOLDED_ROW_HEIGHT;
    assert!(folded_top < waterfall::TAB_BOX, "{folded_top}");
}

#[test]
fn waterfall_is_style_ten_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 10 is Waterfall, and the treatments this test names beside it
    // are their own: 11 is Ex Libris, 12 is Gridline, 13 is Truss, 14 is Rose
    // Window, 15 is Cassette, 16 is Primary, 20 is Afterimage, 21 is
    // Interchange, 22 is Flyback, 23 is Contact Sheet, 24 is Patchbay, and
    // 17 is International, 18 is Broadside and 19 is not drawn yet.
    assert_eq!(Style::of(Treatment::new(10).unwrap()), Style::Waterfall);
    assert_eq!(Style::of(Treatment::new(9).unwrap()), Style::Departures);
    assert_eq!(Style::of(Treatment::new(11).unwrap()), Style::ExLibris);
    assert_eq!(Style::of(Treatment::new(12).unwrap()), Style::Gridline);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(21).unwrap()), Style::Interchange);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(
        Style::Waterfall.metrics(Density::Expanded),
        waterfall::EXPANDED
    );
    assert_eq!(Style::Waterfall.stub(), 0.);
    assert_eq!(Style::Waterfall.project_size(16.), 16. * 2.108);
    assert_eq!(Style::Waterfall.lead(), waterfall::TEXT_LEAD);
    assert_eq!(Style::Waterfall.trail(), waterfall::TEXT_TRAIL);
    assert_eq!(Style::Waterfall.pad(), waterfall::V_PAD);
}

#[test]
fn the_folded_tab_keeps_the_sheet_corners_and_the_twenty_six_px_spectrum_box() {
    let tab = waterfall::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Waterfall.metrics(Density::Tab), waterfall::TAB);
    // The sheet scales its 26 × 26 mini canvas into the 26 px art box, so one
    // mini unit is one logical pixel.
    let frame = waterfall::Frame::tab(tab);
    assert_eq!(frame.ux, 1.);
    assert_eq!(frame.uy, 1.);
    assert_eq!(waterfall::TAB_BOX, 26.);
    // Twelve columns on a 2-unit pitch end inside the box, and the band's ten
    // rows stand between y 1 and 22.5 of the 26.
    assert_eq!(waterfall::columns(Density::Tab), 12);
    assert_eq!(waterfall::canvas_height(Density::Tab), 26.);
    let last = waterfall::column_x(Density::Tab, waterfall::FOLDED_COLUMNS - 1);
    assert_eq!(last, 1. + 11. * 2.);
    assert!(last + waterfall::FOLDED_WIDTH <= waterfall::TAB_BOX);
    assert_eq!(
        (
            waterfall::column_x(Density::Tab, 0),
            waterfall::FOLDED_WIDTH
        ),
        (1., 1.7)
    );
    assert_eq!(
        (
            waterfall::row_pitch(Density::Tab),
            waterfall::row_height(Density::Tab)
        ),
        (2., 1.5)
    );
    // The bottom row's top and the top row's top, at the sheet's 5-unit floor.
    let bottom = 26. - waterfall::FOLDED_ROW_BOTTOM;
    assert_eq!(bottom, 21.);
    assert!(bottom + waterfall::FOLDED_ROW_HEIGHT <= waterfall::TAB_BOX);
    assert_eq!(bottom - 10. * waterfall::FOLDED_ROW_PITCH, 1.);
}

#[test]
fn the_columns_land_on_the_plate_frame_where_the_sheet_stretches_it() {
    let frame = waterfall::Frame::expanded(Rect::new(0., 0., 372., 112.));
    assert!((frame.ux - 372. / 380.).abs() < 1e-6);
    assert!((frame.uy - 112. / 108.).abs() < 1e-6);
    assert_eq!(frame.y, 0.);
    let (x, y) = frame.point(waterfall::CANVAS_WIDTH, waterfall::CANVAS_HEIGHT);
    assert!((x - 372.).abs() < 1e-3, "{x}");
    assert!((y - 112.).abs() < 1e-3, "{y}");
    // The first meter mark sits at the sheet's (262, 22), its fifth ending at
    // sheet x 318.
    let (mx, my) = frame.point(waterfall::METER_X, waterfall::METER_Y);
    assert!((mx - 256.4842).abs() < 0.01, "{mx}");
    assert!((my - 22.8148).abs() < 0.01, "{my}");
    let (last, ..) = waterfall::meter_rect(waterfall::METERS - 1);
    assert_eq!(last, 310.);
    assert!(last + waterfall::METER_WIDTH <= waterfall::CANVAS_WIDTH);
    // On the standard plate the strip's band point is the stretched sheet's
    // own point: row 0 at sheet y 103 is the plate's y 106.815.
    let area = Rect::new(0., 0., 372., 112.);
    let (bx, by) = frame.band(area, 8., 103.);
    assert_eq!((bx, by), frame.point(8., 103.));
    assert!((by - 106.8148).abs() < 0.01, "{by}");
    // A plate grown for larger text keeps the sheet's scale, anchors the
    // strip to the lower edge and leaves the meter marks at the top.
    let tall = Rect::new(0., 0., 372., 172.);
    let grown = waterfall::Frame::expanded(tall);
    let (_, band_top) = grown.band(tall, 8., waterfall::STRIP_TOP);
    assert!((band_top - (172. - waterfall::strip_height(372.))).abs() < 1e-3);
    let (_, row_bottom) = grown.band(tall, 8., 103.);
    assert!((row_bottom - (172. - 5. * grown.uy)).abs() < 1e-3);
    let (_, mark_top) = grown.point(262., 22.);
    assert!((mark_top - 22.8148).abs() < 0.01);
    assert!(mark_top < band_top);
}

#[test]
fn the_form_chooses_the_five_profiles() {
    use waterfall::Profile;
    assert_eq!(waterfall::profile_of(0), Profile::Falling);
    assert_eq!(waterfall::profile_of(1), Profile::Rising);
    assert_eq!(waterfall::profile_of(2), Profile::Valley);
    assert_eq!(waterfall::profile_of(3), Profile::Peak);
    assert_eq!(waterfall::profile_of(4), Profile::Wave);
    // Each profile's fixed points across the normalized strip.
    assert_eq!(waterfall::profile(0, 0.), 1.);
    assert_eq!(waterfall::profile(0, 1.), 0.);
    assert_eq!(waterfall::profile(1, 0.), 0.);
    assert_eq!(waterfall::profile(1, 1.), 1.);
    assert_eq!(waterfall::profile(2, 0.), 1.);
    assert_eq!(waterfall::profile(2, 0.5), 0.);
    assert_eq!(waterfall::profile(2, 1.), 1.);
    assert_eq!(waterfall::profile(3, 0.), 0.);
    assert_eq!(waterfall::profile(3, 0.5), 1.);
    assert_eq!(waterfall::profile(3, 1.), 0.);
    // sin²(7x) peaks at x = π/14 and is zero at x = 0.
    assert_eq!(waterfall::profile(4, 0.), 0.);
    let peak = std::f32::consts::PI / 14.;
    assert!((waterfall::profile(4, peak) - 1.).abs() < 1e-5);
    // Past the sheet's five profiles the first is read, as past its four cuts
    // the bottom alignment is.
    assert_eq!(waterfall::profile_of(5), Profile::Falling);
    assert_eq!(waterfall::clamped_form(9), 0);
    assert_eq!(waterfall::clamped_cut(4), 0);
}

#[test]
fn the_cut_chooses_the_four_alignments() {
    use waterfall::Alignment;
    assert_eq!(waterfall::alignment(0), Alignment::Bottom);
    assert_eq!(waterfall::alignment(1), Alignment::Top);
    assert_eq!(waterfall::alignment(2), Alignment::Centre);
    assert_eq!(waterfall::alignment(3), Alignment::Edges);
    // The row offsets in the ten-row band: bottom j, top 10 − j, centre
    // 5 + j − 5h, edges alternating out from both outer edges.
    let height = 0.5;
    assert_eq!(waterfall::row(0, 0, height), 0.);
    assert_eq!(waterfall::row(0, 3, height), 3.);
    assert_eq!(waterfall::row(1, 0, height), 10.);
    assert_eq!(waterfall::row(1, 3, height), 7.);
    assert_eq!(waterfall::row(2, 0, height), 2.5);
    assert_eq!(waterfall::row(2, 4, height), 6.5);
    let edges: Vec<f32> = (0..10)
        .map(|step| waterfall::row(3, step, height))
        .collect();
    assert_eq!(edges, vec![0., 9.5, 1., 8.5, 2., 7.5, 3., 6.5, 4., 5.5]);
    // The centre alignment reads the height, not just the segment count.
    assert_ne!(waterfall::row(2, 0, 0.4), waterfall::row(2, 0, 0.6));
}

#[test]
fn the_height_envelope_lights_between_two_and_ten_segments() {
    // Height is 0.12 + 0.82 profile + at most 0.07 of the D noise, capped at 1
    // so the ten-row band holds the column.
    assert_eq!(waterfall::HEIGHT_BASE, 0.12);
    assert_eq!(waterfall::PROFILE_GAIN, 0.82);
    assert_eq!(waterfall::NOISE_GAIN, 0.07);
    assert_eq!(waterfall::MAX_HEIGHT, 1.);
    assert_eq!(waterfall::column_height(2, 0., 0.), 0.94);
    assert_eq!(waterfall::column_height(2, 0.5, 0.), 0.12);
    assert!((waterfall::column_height(2, 0., 1.) - 1.).abs() < 1e-5);
    let peak = std::f32::consts::PI / 14.;
    assert_eq!(waterfall::column_height(4, peak, 1.), 1.);
    // The segment count is the Atlas `j < 10·mag` loop: ceil(10h), capped at
    // ten, and never more than the band holds.
    assert_eq!(waterfall::segment_count(0.12), 2);
    assert_eq!(waterfall::segment_count(0.5), 5);
    assert_eq!(waterfall::segment_count(0.51), 6);
    assert_eq!(waterfall::segment_count(1.), 10);
    assert_eq!(waterfall::segment_count(0.), 0);
    for step in 0..=100 {
        let height = step as f32 / 100.;
        let count = waterfall::segment_count(height);
        assert!(count <= waterfall::SEGMENTS, "{height}: {count}");
        assert!(
            waterfall::row(0, count.saturating_sub(1), height) < waterfall::SEGMENTS as f32 + 1e-5
        );
    }
}

#[test]
fn the_noise_is_the_d_seeded_stream_fixed_across_frames() {
    // The noise is the Atlas Park-Miller stream seeded by D: fixed across
    // frames, one draw per column, and pinned by its first samples.
    let detail = 1_209_971_899;
    let samples = waterfall::noise(detail, 4);
    assert_eq!(samples.len(), 4);
    assert!((samples[0] - 0.6868751).abs() < 1e-6, "{}", samples[0]);
    assert_eq!(samples, waterfall::noise(detail, 4), "the seed is fixed");
    assert_ne!(samples, waterfall::noise(detail + 1, 4));
    assert!(samples.iter().all(|&value| (0. ..=1.1).contains(&value)));
    // The same D and form always give the same envelope.
    assert_eq!(
        waterfall::heights(2, detail, waterfall::COLUMNS),
        waterfall::heights(2, detail, waterfall::COLUMNS)
    );
    assert_ne!(
        waterfall::heights(2, detail, 12),
        waterfall::heights(2, detail + 1, 12)
    );
    // Past the last column's normalized x is inside [0, 1).
    assert_eq!(waterfall::normalized(0, 122), 0.);
    assert!(waterfall::normalized(121, 122) < 1.);
}

#[test]
fn the_folded_tab_keeps_the_alignment_and_envelope_of_the_expanded_plate() {
    let detail = 1_209_971_899;
    // Twelve columns with the same normalized x, the same D stream and the
    // same envelope as the expanded plate's first 122.
    let expanded = waterfall::heights(2, detail, waterfall::COLUMNS);
    let folded = waterfall::heights(2, detail, waterfall::FOLDED_COLUMNS);
    assert_eq!(folded.len(), 12);
    for (index, &height) in folded.iter().enumerate() {
        assert!(
            (height
                - waterfall::column_height(
                    2,
                    index as f32 / 12.,
                    waterfall::noise(detail, 12)[index]
                ))
            .abs()
                < 1e-6,
            "column {index}"
        );
    }
    assert_eq!(folded[0], expanded[0], "the first column is the same draw");
    assert!(
        folded
            .iter()
            .all(|&height| height > waterfall::HEIGHT_BASE - 1e-4),
        "the folded envelope keeps the 0.12 floor"
    );
    // The same alignment: bottom starts on row 0, top on row 10, centre about
    // row 4.5 and the outer edges on rows 0 and 9.5.
    let segments = waterfall::spectrum(2, 0, detail, Density::Tab);
    assert_eq!(segments.len(), 75, "the tab's 12 columns light 75 segments");
    for segment in &segments {
        let height = folded[segment.column];
        let expected = 26.
            - waterfall::FOLDED_ROW_BOTTOM
            - waterfall::row(0, segment.step, height) * waterfall::FOLDED_ROW_PITCH;
        assert!((segment.top - expected).abs() < 1e-4, "{segment:?}");
    }
    // The centre variant leaves negative space at the top and the bottom: its
    // lit rows cluster about the band's middle, symmetric to within one row.
    for (column, &height) in folded.iter().enumerate() {
        let count = waterfall::segment_count(height);
        let lowest = waterfall::row(2, 0, height);
        let highest = waterfall::row(2, count - 1, height);
        assert!(
            lowest > 0. && highest < waterfall::SEGMENTS as f32,
            "column {column}: rows {lowest}..{highest} touch the band's edge"
        );
        assert!(
            (lowest + highest - 9.).abs() < 1.,
            "column {column}: rows {lowest}..{highest} are not centred"
        );
    }
    // The outer-edge variant lights the bottom and top rows first and leaves
    // the middle empty: the negative space is the gap between its two clusters.
    for (column, &height) in folded.iter().enumerate() {
        let count = waterfall::segment_count(height);
        assert_eq!(waterfall::row(3, 0, height), 0.);
        if count > 1 {
            assert_eq!(waterfall::row(3, 1, height), 9.5);
        }
        // No segment lands in the middle band (rows 2..8) until the column is
        // over half full.
        if count <= 4 {
            for step in 0..count {
                let unit = waterfall::row(3, step, height);
                assert!(
                    unit < 2. || unit >= 8.,
                    "column {column} step {step} fills the middle at {unit}"
                );
            }
        }
        // The clusters grow inward: the third segment sits one row in.
        if count >= 3 {
            assert_eq!(waterfall::row(3, 2, height), 1.);
        }
    }
    // The folded tab's segments are all inside its 26 px box, at 1.7 × 1.5.
    for segment in &segments {
        let (x, y, width, height) = waterfall::segment_rect(segment, Density::Tab);
        assert!(x >= 0. && x + width <= waterfall::TAB_BOX, "{x} + {width}");
        assert!(
            y >= 0. && y + height <= waterfall::TAB_BOX,
            "{y} + {height}"
        );
        assert_eq!((width, height), (1.7, 1.5));
    }
}

#[test]
fn the_waterfall_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = waterfall_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 372.);
    assert_eq!(expanded.rect.height(), 112.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The words have 237.88 px beside the 18.6 px lead and the 115.52 px the
    // meter marks reserve.
    let text_room = expanded.rect.width() - waterfall::TEXT_LEAD - waterfall::TEXT_TRAIL;
    assert!((text_room - 237.8842).abs() < 0.01, "{text_room}");
    // The mask is the plate inside its 1 px border.
    assert_eq!(expanded.mask, waterfall::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!(
        (expanded.mask.width(), expanded.mask.height()),
        (370., 110.)
    );
    // The folded tab keeps the 26 px spectrum box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, waterfall::tab_box(tab.rect, waterfall::TAB));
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
fn the_project_is_fitted_to_the_room_the_lead_and_meters_leave() {
    let identity = waterfall_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - waterfall::TEXT_LEAD - waterfall::TEXT_TRAIL;
    // Fifteen characters fit the 237.88 px room at the project face's 0.6 em.
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("Sidebar rewrite"),
        "the whole heading fits the room the meters leave"
    );
    // A longer title is elided in the middle, whole graphemes kept, and never
    // crosses the meter marks' zone.
    let long = waterfall_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(Role::Project, project, waterfall::PROJECT_SCALE * TEXT_SIZE);
    assert!(drawn <= text_room + 1e-3, "{drawn} px past {text_room} px");
    // At 200% text the heading stays inside the grown title area too, even in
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
    let cjk = waterfall_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, waterfall::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    // The grown title area is at least as tall as the content it carries.
    let gap = waterfall::EXPANDED.gap;
    let content =
        measure::body_height(waterfall::PROJECT_SCALE * big) + measure::body_height(big) + gap;
    let title = waterfall::title_height(grown.rect.width(), grown.rect.height());
    assert!(title >= content, "title {title} against content {content}");
}

#[test]
fn waterfall_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = waterfall_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(
        roles(&expanded.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded.display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&expanded.display, Role::Code), Some("KJ"));
    assert_eq!(expanded.display.stub, None);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.display.stub, None);
}
