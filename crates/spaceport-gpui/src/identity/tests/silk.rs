// ABOUTME: Pins Silk (PRD §30): the plate, the ribbon, the tilts and the folded tab's sine strokes.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's formula.
use super::*;

use crate::identity::silk;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use palette::{DYES, Field, Reading, Wash};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
const TEXT_SIZE: f32 = 12.;

/// Seven-tenths of a character's size a character, ignoring bidi isolates,
/// which carry no width in the model's advance.
fn advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
        * 0.6
}

/// The room of a pane that leaves `usable` with the preference starting at
/// `density`.
fn room(usable: Rect, density: Density) -> Inputs<'static> {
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
fn placed(identity: &state::Commit, density: Density) -> measure::Placement {
    place(identity, &room(Rect::new(0., 0., 1200., 720.), density))
        .unwrap_or_else(|| panic!("{density:?} fits a 1200 × 720 pane"))
}

/// The roles of `display.line`, in painting order.
fn roles(display: &Display) -> Vec<Role> {
    display.line.iter().map(|part| part.role).collect()
}

/// The text that states `role` in `display`.
fn text(display: &Display, role: Role) -> Option<&str> {
    display
        .line
        .iter()
        .find(|part| part.role == role)
        .map(|part| part.text.as_str())
}

/// One owner at treatment 05, with the owner's accepted slot and code.
fn silk_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ")).at_treatment(Treatment::new(5).unwrap())
}

/// The plate's material on the theme's own field, as Callsign reads it.
fn reading_of(dye: u8, mode: ColorMode, theme: &Theme) -> Reading {
    let field = Field::of(crate::caption::dark(theme));
    let wash = Wash::of(dye, mode, field, Tint::Theme, theme.primary()).expect("a dye");
    Reading::of(Some(wash), field, theme)
}

/// How many bundles the sampled lines form: runs of consecutive sampled lines
/// before the sheet's closing line at `v = 1`.
fn bundles(lines: &[silk::Line]) -> usize {
    let mut runs = 0;
    let mut previous: Option<usize> = None;
    for line in lines.iter().filter(|line| line.v < 1.) {
        let index = (line.v * (silk::LINES - 1) as f32).round() as usize;
        if previous.is_none_or(|prev| index != prev + 1) {
            runs += 1;
        }
        previous = Some(index);
    }
    runs
}

#[test]
fn the_silk_sheet_fixture_is_row_one_at_treatment_five() {
    let fixture = &fixtures::FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 05 prints P = 14320, so P = [1, 4, 3, 2, 0] and R = 0 reads
    // F = 1, C = 0, E = 1 with D = 2919649144 (PRD §30).
    let treatment = Treatment::new(5).unwrap();
    assert_eq!(permutation::permutation(treatment), [1, 4, 3, 2, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "14320");
    let inputs = permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 2_919_649_144,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
}

#[test] #[rustfmt::skip]
fn the_silk_plate_pins_the_405_by_118_frosted_plate_with_its_65_px_corner() {
    let expanded = silk::EXPANDED;
    assert_eq!(expanded.width, 405.);
    assert_eq!(expanded.height, 118.);
    assert_eq!(expanded.narrowest, 405.);
    assert_eq!(expanded.widest, 405.);
    // The sheet's corners are 4 / 4 / 65 / 4: two left corners, an upper-right
    // and the 65 px lower-right sweep.
    assert_eq!((expanded.corners_left, expanded.corners_right), (4., 4.));
    assert_eq!(expanded.corners_bottom_right, 65.);
    assert_eq!(expanded.gap, 11.);
    assert_eq!(expanded.inset, silk::TEXT_LEAD);
    assert_eq!(silk::TEXT_LEAD, 22.);
    assert_eq!(silk::TEXT_TRAIL, 12.);
    assert_eq!(silk::V_PAD, 12.);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(silk::CANVAS_WIDTH, 405.);
    assert_eq!(silk::PROJECT_SCALE, 2.47);
    // Treatment 05 is Silk, and the other treatments this test names are not.
    assert_eq!(
        [
            Style::of(Treatment::new(5).unwrap()),
            Style::of(Treatment::new(8).unwrap()),
            Style::of(Treatment::new(9).unwrap()),
            Style::of(Treatment::new(10).unwrap()),
            Style::of(Treatment::new(11).unwrap()),
            Style::of(Treatment::new(12).unwrap()),
            Style::of(Treatment::new(13).unwrap()),
            Style::of(Treatment::new(14).unwrap()),
            Style::of(Treatment::new(15).unwrap()),
            Style::of(Treatment::new(16).unwrap()), Style::of(Treatment::new(17).unwrap()),
            Style::of(Treatment::new(19).unwrap()),
            Style::of(Treatment::new(20).unwrap()),
            Style::of(Treatment::new(21).unwrap()),
            Style::of(Treatment::new(22).unwrap()),
            Style::of(Treatment::new(23).unwrap()),
            Style::of(Treatment::new(24).unwrap()),
        ],
        [
            Style::Silk,
            Style::Relief,
            Style::Departures,
            Style::Waterfall,
            Style::ExLibris,
            Style::Gridline,
            Style::Truss,
            Style::RoseWindow,
            Style::Cassette,
            Style::Primary, Style::International,
            Style::Confetti,
            Style::Afterimage,
            Style::Interchange,
            Style::Flyback,
            Style::ContactSheet,
            Style::Patchbay,
        ]
    );
    assert_eq!(Style::Silk.metrics(Density::Expanded), silk::EXPANDED);
    assert_eq!(Style::Silk.stub(), 0.);
    assert_eq!(Style::Silk.project_size(16.), 16. * 2.47);
    assert_eq!(Style::Silk.lead(), silk::TEXT_LEAD);
    assert_eq!(Style::Silk.trail(), silk::TEXT_TRAIL);
    assert_eq!(Style::Silk.pad(), silk::V_PAD);
}

#[test]
fn the_folded_tab_keeps_the_sheet_corners_and_the_twenty_two_px_art_box() {
    let tab = silk::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!((tab.corners_left, tab.corners_right), (4., 4.));
    assert_eq!(tab.corners_bottom_right, 17.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (6., 22., 8.));
    assert_eq!(Style::Silk.metrics(Density::Tab), silk::TAB);
}

#[test]
fn the_sheet_tables_pin_the_tilts_the_bundles_and_the_strokes() {
    assert_eq!(silk::TILTS, [0., -0.41, 0.43, 0.87, -1.]);
    assert_eq!(silk::MINI_TILTS, [0., -0.8, 0.8, 1.57, -0.35]);
    assert_eq!(silk::STRANDS, [4, 1, 2, 6]);
    assert_eq!(silk::SPREADS, [3.6, 0.7, 6., 10.]);
    assert_eq!(silk::WIDTHS, [2.6, 8., 5., 1.7]);
    assert_eq!(silk::LINES, 62);
    assert_eq!(silk::OPEN_TAIL, 0.8);
    assert_eq!(silk::RIBBON_STROKE, 1.07);
    assert_eq!(silk::RIBBON_ALPHA, 0.85);
    assert_eq!((silk::RIBBON_ALPHA * 255.).round(), 217.);
    assert_eq!(silk::DRIFT, 0.48);
    assert_eq!(silk::BLEND_MID, 0.55);
    assert_eq!(silk::BOX, 32.);
    for form in 0..5u8 {
        assert_eq!(silk::tilt(form), silk::TILTS[usize::from(form)]);
        assert_eq!(silk::mini_tilt(form), silk::MINI_TILTS[usize::from(form)]);
    }
    for cut in 0..4u8 {
        assert_eq!(silk::strands(cut), silk::STRANDS[usize::from(cut)]);
        assert_eq!(silk::spread(cut), silk::SPREADS[usize::from(cut)]);
        assert_eq!(silk::width(cut), silk::WIDTHS[usize::from(cut)]);
    }
}

#[test]
fn a_form_or_cut_past_the_sheets_tables_reads_the_first_entry() {
    assert_eq!(silk::tilt(5), silk::TILTS[0]);
    assert_eq!(silk::mini_tilt(5), silk::MINI_TILTS[0]);
    assert_eq!(silk::strands(4), silk::STRANDS[0]);
    assert_eq!(silk::spread(4), silk::SPREADS[0]);
    assert_eq!(silk::width(4), silk::WIDTHS[0]);
}

#[test]
fn the_ribbon_samples_sixty_two_lines_and_leaves_the_last_fifth_open() {
    for cut in 0..4u8 {
        let strands = f32::from(silk::STRANDS[usize::from(cut)]);
        let drawn = silk::ribbon_lines(0, cut, 0.);
        // Each cut samples 62 lines and leaves the last fifth of each bundle
        // open, so 50 are drawn whichever cut it is.
        assert_eq!(drawn.len(), 50, "C={cut}");
        assert_eq!(
            bundles(&drawn),
            usize::from(silk::STRANDS[usize::from(cut)]),
            "C={cut}"
        );
        assert_eq!(drawn.first().map(|line| line.v), Some(0.));
        assert_eq!(drawn.last().map(|line| line.v), Some(1.));
        for pair in drawn.windows(2) {
            assert!(pair[0].v < pair[1].v, "C={cut}: the lines come in order");
        }
        for line in &drawn {
            assert!(
                (line.v * strands).fract() <= silk::OPEN_TAIL,
                "C={cut}: v={} kept an open tail",
                line.v
            );
        }
    }
    // The first line at phase zero: v = 0, phase 0, so cos is 1 and sin is 0,
    // and the cubics are the sheet's anchors.
    let first = silk::ribbon_lines(0, 0, 0.)[0];
    assert_eq!(first.v, 0.);
    assert_eq!(
        first.cubics[0],
        silk::Cubic {
            start: (119., 135.),
            control_a: (236., 136.),
            control_b: (217., -30.),
            end: (299., 94.),
        }
    );
    assert_eq!(
        first.cubics[1],
        silk::Cubic {
            start: (299., 94.),
            control_a: (362., 221.),
            control_b: (353., -29.),
            end: (425., -10.),
        }
    );
    // A later line follows the sheet's anchors with v and its own phase.
    let line = silk::ribbon_lines(0, 0, 0.)[1];
    let v = 1. / 61.;
    let phase = v * 3.6;
    assert!((line.v - v).abs() < 1e-6);
    assert!((line.cubics[0].start.0 - (119. + v * 147.)).abs() < 1e-4);
    assert!((line.cubics[0].start.1 - 135.).abs() < 1e-4);
    assert!((line.cubics[0].control_a.0 - (236. + v * 72.)).abs() < 1e-4);
    assert!((line.cubics[0].control_a.1 - (105. + phase.cos() * 31.)).abs() < 1e-3);
    assert!((line.cubics[0].control_b.1 - (-30. + phase.sin() * 94.)).abs() < 1e-3);
    assert!((line.cubics[1].end.0 - 425.).abs() < 1e-4);
    assert!((line.cubics[1].end.1 - (-10. + v * 91.)).abs() < 1e-4);
    // The sheet's ribbon transform: turned about (330, 53) by F's tilt, then
    // squeezed to 88% and shifted 50 px right.
    let frame = silk::Frame {
        x: 0.,
        y: 0.,
        unit: 1.,
    };
    let (x, y) = frame.sheet(silk::tilt(1), 330., 53.);
    assert!((x - (330. * 0.88 + 50.)).abs() < 1e-3, "{x}");
    assert!((y - 53.).abs() < 1e-3, "{y}");
    let (x, y) = frame.sheet(silk::tilt(0), 119., 135.);
    assert!((x - (119. * 0.88 + 50.)).abs() < 1e-3, "{x}");
    assert!((y - 135.).abs() < 1e-3, "{y}");
}

#[test]
fn the_ribbon_is_clipped_to_the_plates_rounded_shape() {
    // The plate's corners: the 4 px left and upper-right corners and the 65 px
    // lower-right sweep clip the ribbon; the body is inside.
    assert!(!silk::inside_plate(1., 1., 405., 118.));
    assert!(!silk::inside_plate(404., 1., 405., 118.));
    assert!(!silk::inside_plate(1., 117., 405., 118.));
    assert!(!silk::inside_plate(404., 117., 405., 118.));
    assert!(silk::inside_plate(200., 59., 405., 118.));
    assert!(silk::inside_plate(390., 60., 405., 118.));
    // A point inside the 65 px corner's box but outside its arc is cut, and
    // the arc's centre is inside.
    assert!(!silk::inside_plate(380., 110., 405., 118.));
    assert!(silk::inside_plate(340., 53., 405., 118.));
    // Every point of every run the painter draws is inside the rounded shape.
    let frame = silk::Frame {
        x: 0.,
        y: 0.,
        unit: 1.,
    };
    let plate = Rect::new(0., 0., 405., 118.);
    for cut in 0..4u8 {
        for line in silk::ribbon_lines(1, cut, 0.) {
            let runs = silk::clipped(&line, frame, silk::tilt(1), plate);
            assert!(!runs.is_empty(), "C={cut}: a line drew nothing");
            for run in runs {
                assert!(run.len() >= 2, "C={cut}: a stale single point");
                for &(x, y) in &run {
                    assert!(
                        silk::inside_plate(x, y, plate.width(), plate.height()),
                        "C={cut}: ({x}, {y}) is outside the plate"
                    );
                }
            }
        }
    }
    // The first line starts below the plate, so clipping takes a bite out of
    // the ribbon rather than drawing the whole spline.
    let line = silk::ribbon_lines(1, 0, 0.)[0];
    let (sx, sy) = frame.sheet(
        silk::tilt(1),
        line.cubics[0].start.0,
        line.cubics[0].start.1,
    );
    assert!(!silk::inside_plate(sx, sy, plate.width(), plate.height()));
    let drawn: usize = silk::clipped(&line, frame, silk::tilt(1), plate)
        .iter()
        .map(Vec::len)
        .sum();
    // The whole sheet canvas, wide open on both sides: what the line draws
    // before the plate's own width clips it.
    let whole: usize = silk::clipped(
        &line,
        frame,
        silk::tilt(1),
        Rect::new(-2_000., -2_000., 5_000., 5_000.),
    )
    .iter()
    .map(Vec::len)
    .sum();
    assert!(drawn < whole, "{drawn} against {whole}");
    // A plate grown for larger text still clips the ribbon at the sheet's own
    // 118 px height, so the curves below the sheet's canvas never appear.
    let tall = silk::clip_plate(Rect::new(1., 1., 403., 172.));
    assert_eq!((tall.left, tall.top, tall.width()), (0., 0., 405.));
    assert_eq!(tall.height(), silk::CANVAS_HEIGHT);
    for cut in 0..4u8 {
        for line in silk::ribbon_lines(1, cut, 0.) {
            for run in silk::clipped(&line, frame, silk::tilt(1), tall) {
                for &(_, y) in &run {
                    assert!(y <= silk::CANVAS_HEIGHT + 1e-3, "C={cut}: y = {y}");
                }
            }
        }
    }
}

/// The ribbon's canvas stands on the destination mask, not the handoff's
/// moving clip: the expanded frame is the canvas's own origin at the sheet's
/// scale, and the tab frame its 22 px art box.
#[test]
fn the_ribbon_frame_stands_on_the_destination_canvas_not_the_clip() {
    let identity = silk_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(
        silk::frame_of(&expanded, Style::Silk.metrics(Density::Expanded)),
        silk::Frame {
            x: 0.,
            y: 0.,
            unit: 1.,
        }
    );
    let tab = placed(&identity, Density::Tab);
    let frame = silk::frame_of(&tab, Style::Silk.metrics(Density::Tab));
    assert_eq!((frame.x, frame.y), (0., 0.));
    assert!((frame.unit - 22. / 32.).abs() < 1e-6, "{}", frame.unit);
}

#[test]
fn the_folded_tab_draws_the_bundles_as_sine_strokes() {
    let frame = silk::Frame {
        x: 0.,
        y: 0.,
        unit: 1.,
    };
    for cut in 0..4u8 {
        let count = usize::from(silk::STRANDS[usize::from(cut)]);
        let drawn = silk::strokes(0, cut, 0., frame);
        assert_eq!(drawn.len(), count, "C={cut}");
        for (j, points) in drawn.iter().enumerate() {
            // The bundles are spread over 22 px at the sheet's centre: with
            // one bundle its line is the centre; at four the first sits
            // 8.25 px up.
            let offset = (j as f32 - (count as f32 - 1.) / 2.) * (22. / count as f32);
            assert_eq!(points.len(), 37, "a = -18 through 18");
            for (index, &(x, y)) in points.iter().enumerate() {
                let a = index as f32 - 18.;
                // The miniature tilt 0 leaves x at 16 + a, and the sine stays
                // within 4 px of its bundle's own line.
                assert!((x - (16. + a)).abs() < 1e-4, "C={cut}");
                assert!((y - (16. + offset)).abs() <= 4.001, "C={cut}");
            }
            // At a = 0 the sine is zero in its first strand, so the bundle's
            // own line is the centre point.
            let centre = points[18];
            assert!((centre.0 - 16.).abs() < 1e-4, "C={cut}");
            if j == 0 && cut == 0 {
                assert!((centre.1 - (16. + offset)).abs() < 1e-4, "{centre:?}");
            }
        }
    }
    // The miniature tilt turns the bundles: at a = 0 and drift 0 the first
    // strand's sine is zero, so F = 1's -0.8 rad turns the first bundle's
    // 8.25 px offset about the sheet box's centre and changes nothing else.
    let upright = silk::strokes(0, 0, 0., frame);
    let tilted = silk::strokes(1, 0, 0., frame);
    assert_ne!(upright, tilted);
    let (sin, cos) = silk::mini_tilt(1).sin_cos();
    let offset = -(4. - 1.) / 2. * (22. / 4.);
    let (x, y) = tilted[0][18];
    assert!((x - (16. - offset * sin)).abs() < 1e-3, "{x}");
    assert!((y - (16. + offset * cos)).abs() < 1e-3, "{y}");
    // The last sampled `a` is the spread's other end, 36 units from the first
    // at tilt 0.
    let points = &upright[0];
    assert!((points[36].0 - points[0].0 - 36.).abs() < 1e-4);
    // The strokes drift with the clock.
    assert_ne!(
        silk::strokes(0, 0, 0., frame),
        silk::strokes(0, 0, 0.5, frame)
    );
}

#[test]
fn the_silk_placements_pin_the_plate_the_lead_and_the_ribbon_box() {
    let identity = silk_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 405.);
    assert_eq!(expanded.rect.height(), 118.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The words have 371 px beside the 22 px lead and the 12 px trail.
    assert_eq!(
        expanded.rect.width() - silk::TEXT_LEAD - silk::TEXT_TRAIL,
        371.
    );
    // The mask is the ribbon's canvas: the whole plate inside its 1 px border.
    assert_eq!(expanded.mask, silk::ribbon_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!(expanded.mask.top, expanded.rect.top + 1.);
    assert_eq!(
        (expanded.mask.width(), expanded.mask.height()),
        (403., 116.)
    );
    // The folded tab keeps the 22 px art box at the leading inset, inside the
    // plate, and the same display list Callsign's tab draws.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.rect.height(), 32.);
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, silk::tab_ribbon_box(tab.rect, silk::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 6.);
    assert_eq!(tab.mask.top, tab.rect.top + 5.);
    assert_eq!((tab.mask.width(), tab.mask.height()), (22., 22.));
    assert!(tab.mask.right <= tab.rect.right);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn silk_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = silk_identity("Sidebar rewrite");
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert_eq!(expanded.project.as_deref(), Some("Sidebar rewrite"));
    assert!(expanded.stub.is_none(), "Silk has no stub");
    assert_eq!(
        roles(&expanded),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded, Role::Ordinal), Some("#1"));
    let tab = Display::of(&identity, Density::Tab, false);
    assert!(tab.stub.is_none());
    assert_eq!(
        roles(&tab),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&tab, Role::Ordinal), Some("#1"));
    // The same owner at Callsign composes exactly these lists.
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(
        roles(&Display::of(&callsign, Density::Expanded, false)),
        roles(&expanded)
    );
    assert_eq!(
        roles(&Display::of(&callsign, Density::Tab, false)),
        roles(&tab)
    );
}

#[test]
fn silk_elides_the_project_to_the_371_px_its_lead_leaves() {
    // The project line is shaped at 12 × 2.47 = 29.64 px, so 0.6 of that is
    // 17.784 px a character: 20 characters (355.68 px) fit the 371 px room and
    // 21 (373.46 px) do not.
    let per = TEXT_SIZE * silk::PROJECT_SCALE * 0.6;
    assert!(20. * per <= 371., "{per}");
    assert!(21. * per > 371., "{per}");
    let whole = "abcdefghijklmnopqrst".to_owned();
    assert_eq!(whole.chars().count(), 20);
    let kept = placed(&silk_identity(&whole), Density::Expanded);
    assert_eq!(kept.display.project.as_deref(), Some(whole.as_str()));
    let longer = format!("{whole}x");
    let cut = placed(&silk_identity(&longer), Density::Expanded);
    let project = cut.display.project.as_deref().unwrap_or_default();
    assert!(project.chars().count() < 21, "{project:?}");
    assert!(project.contains('\u{2026}'), "{project:?}");
    assert_eq!(cut.rect.width(), 405.);
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_silks() {
    let treatment = Treatment::new(5).unwrap();
    let mut shapes = std::collections::BTreeSet::new();
    let mut tables = std::collections::BTreeSet::new();
    let mut ribs = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    let frame = silk::Frame {
        x: 0.,
        y: 0.,
        unit: 1.,
    };
    for (index, fixture) in fixtures::FIXTURES.iter().enumerate() {
        let inputs =
            permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(index));
        shapes.insert((inputs.form, inputs.cut));
        // Silk reads no D: the sheet's construction turns F's tilt, C's
        // bundles, spread and width, and the slot's own dye.
        tables.insert((
            silk::tilt(inputs.form).to_bits(),
            silk::mini_tilt(inputs.form).to_bits(),
            silk::strands(inputs.cut),
            silk::spread(inputs.cut).to_bits(),
            silk::width(inputs.cut).to_bits(),
        ));
        let drawn = silk::ribbon_lines(inputs.form, inputs.cut, 0.);
        assert_eq!(drawn.len(), 50);
        let signature: Vec<u32> = drawn
            .iter()
            .flat_map(|line| {
                let (x, y) = frame.sheet(
                    silk::tilt(inputs.form),
                    line.cubics[0].start.0,
                    line.cubics[0].start.1,
                );
                [line.v.to_bits(), x.to_bits(), y.to_bits()]
            })
            .collect();
        ribs.insert(signature);
        let reading = reading_of(fixture.dye, ColorMode::Full, &theme);
        inks.insert(silk::ink(0.2, reading));
    }
    assert_eq!(shapes.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(tables.len(), 20, "the fixtures repeat a Silk table");
    assert_eq!(ribs.len(), 20, "the fixtures repeat a ribbon");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_silk() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    let treatment = Treatment::new(5).unwrap();
    let silk = callsign.at_treatment(treatment);
    assert_eq!(silk.owner, callsign.owner);
    assert_eq!(silk.slot, callsign.slot);
    assert_eq!(silk.suffix, callsign.suffix);
    assert_eq!(silk.label, callsign.label);
    assert_eq!(silk.art.treatment, treatment);
    assert_eq!(silk.art.hash, callsign.art.hash);
    let inputs = silk.art.inputs.expect("the fixture holds a slot");
    assert_eq!((inputs.form, inputs.cut, inputs.index), (1, 0, 1));
    assert_eq!(inputs.detail, 2_919_649_144);
    // The Waybill and Orrery arts are different readings of the same slot.
    assert_ne!(
        callsign.at_treatment(Treatment::new(2).unwrap()).art.inputs,
        silk.art.inputs
    );
    assert_ne!(
        callsign.at_treatment(Treatment::new(3).unwrap()).art.inputs,
        silk.art.inputs
    );
    // Going back to Callsign restores the commit exactly, and nothing moved.
    assert_eq!(silk.at_treatment(Treatment::CALLSIGN), callsign);
}

#[test]
fn silk_colours_hold_their_contrast_in_every_mode_on_both_themes() {
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    let fields: Vec<Field> = themes
        .iter()
        .map(|theme| Field::of(crate::caption::dark(theme)))
        .collect();
    assert_ne!(fields[0], fields[1], "one dark theme and one light one");
    for theme in themes {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for dye in 0..20u8 {
                let reading = reading_of(dye, mode, &theme);
                let label = format!("{mode:?} dye {dye}");
                assert!(
                    ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
                    "{label}: text on the plate"
                );
                assert!(
                    ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
                    "{label}: muted text on the plate"
                );
                assert!(
                    ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{label}: the dye on the plate"
                );
                assert!(
                    ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{label}: the accent ink on the plate"
                );
                // The ribbon's blend reaches GRAPHIC_CONTRAST at every step
                // from the dye's end to the accent ink's, in every mode.
                for step in 0..=20 {
                    let v = step as f32 / 20.;
                    let colour = silk::ink(v, reading);
                    assert!(
                        ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the ribbon at v={v} is {:.2}:1",
                        ratio(colour, reading.ground)
                    );
                    if mode == ColorMode::Monochrome {
                        // A step of spread is the contrast pass's OKLab round
                        // trip, which `tests/waybill.rs` pins the same way.
                        let (red, green, blue) =
                            (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
                        let spread = red.max(green).max(blue) - red.min(green).min(blue);
                        assert!(spread <= 1, "{label}: {colour:06x} carries a hue");
                    }
                }
                // The ribbon moves from the dye's ink to the accent ink.
                assert_ne!(
                    silk::ink(0., reading),
                    silk::ink(1., reading),
                    "{label}: the ribbon is one colour"
                );
            }
        }
    }
}

/// The production path keeps Silk on the theme's own field, as Callsign does,
/// and the ribbon holds its contrast through `paint::reading` (PRD §30).
#[test]
fn the_production_reading_keeps_silk_on_the_themes_field() {
    let config = crate::config::Config::default();
    let placement = placed(&silk_identity("Sidebar rewrite"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).expect(name);
        let field = Field::of(crate::caption::dark(&theme));
        let dark = luminance(theme.foreground) > luminance(theme.background);
        assert_eq!(
            field,
            if dark { Field::Deep } else { Field::Pale },
            "{name}: the field follows the theme's polarity"
        );
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let ink = paint::Ink {
                color_mode: mode,
                mono: &config.terminal,
                project: &config.sidebar,
                text_size: TEXT_SIZE,
                theme: &theme,
                opaque: false,
                tint: Tint::Theme,
                animates: false,
            };
            let reading = paint::reading(&placement, &ink);
            assert_eq!(
                reading,
                reading_of(dye, mode, &theme),
                "{name} {mode:?}: the production reading is the theme's field"
            );
            for v in [0., 0.25, 0.55, 1.] {
                assert!(
                    ratio(silk::ink(v, reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{name} {mode:?} v={v}"
                );
            }
        }
        // With no accepted slot the plate keeps the same field's fallback
        // material and its words still read.
        let mut empty = placement.clone();
        empty.display.commit.slot = None;
        let ink = paint::Ink {
            color_mode: ColorMode::Full,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
            opaque: false,
            tint: Tint::Theme,
            animates: false,
        };
        let bare = paint::reading(&empty, &ink);
        assert!(
            ratio(bare.text, bare.ground) >= palette::TEXT_CONTRAST,
            "{name}: the empty plate's words still read"
        );
    }
}

#[test]
fn an_empty_workspace_keeps_the_silk_plate_and_words_with_no_ribbon() {
    let treatment = Treatment::new(5).unwrap();
    let mut identity = silk_identity("Sidebar rewrite");
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    assert!(identity.art.inputs.is_none());
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert!(expanded.stub.is_none());
    assert_eq!(
        roles(&expanded),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded, Role::Ordinal), Some("#1"));
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 405.);
    assert_eq!(placed.rect.height(), 118.);
    // The canvas is still measured; only its ribbon goes.
    assert_eq!(placed.mask, silk::ribbon_box(placed.rect));
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(5).unwrap();
    let owner = Owner::new(fixtures::SCOPE, "twenty-first-owner");
    let identity = state::Commit {
        art: state::Art::of(&owner, None, treatment),
        label: label::Label {
            compact: "TF".to_owned(),
            headline: "Twenty first".to_owned(),
            host: "tinyboi".to_owned(),
            tab: Some(7),
            unnamed: false,
        },
        owner,
        slot: None,
        suffix: Some("ZZ".to_owned()),
    };
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert_eq!(text(&expanded, Role::Ordinal), Some("#7"));
    assert_eq!(text(&expanded, Role::Code), Some("ZZ"));
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 405.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn silk_grows_its_plate_at_two_hundred_percent_text() {
    let identity = silk_identity("Sidebar rewrite");
    let big = TEXT_SIZE * 2.;
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let placement = place(&identity, &inputs).expect("the grown plate still fits");
    let expected = measure::body_height(big * silk::PROJECT_SCALE)
        + measure::body_height(big)
        + silk::EXPANDED.gap
        + 2. * silk::V_PAD;
    assert!(expected > silk::EXPANDED.height);
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), silk::EXPANDED.width);
    // The ribbon canvas follows the grown plate inside its border.
    assert_eq!(placement.mask, silk::ribbon_box(placement.rect));
    assert!(placement.mask.height() > 116.);
    // The tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > silk::TAB.height);
}

#[test]
fn the_corner_band_covers_the_silk_plate_its_65_px_corner_included() {
    let style = Style::Silk;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        silk::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), silk::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), silk::EXPANDED.height + measure::INSET);
    // The plate sits at the anchor with its lower right at the band's own
    // corner: the 65 px sweep is inside the band, so a surface over it moves
    // the badge (LY-03).
    let anchored = Rect::new(
        band.right - measure::INSET - silk::EXPANDED.width,
        0.,
        silk::EXPANDED.width,
        silk::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    let corner = Rect::new(
        anchored.right - silk::EXPANDED.corners_bottom_right,
        anchored.bottom - silk::EXPANDED.corners_bottom_right,
        silk::EXPANDED.corners_bottom_right,
        silk::EXPANDED.corners_bottom_right,
    );
    assert!(
        corner.left >= band.left
            && corner.right <= band.right
            && corner.top >= band.top
            && corner.bottom <= band.bottom
    );
    let obstacle = Rect::new(anchored.right - 30., anchored.bottom - 30., 8., 20.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the 65 px corner meets the band"
    );
    // A grown plate is still protected: a caret past the fixed band's 130 px
    // meets the grown plate's band.
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > silk::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
    let caret = Rect::new(1120., 130., 8., 20.);
    assert!(measure::overlaps(&grown_band, &caret));
    assert!(!measure::overlaps(&band, &caret));
}

#[test]
fn the_silk_art_stays_on_the_physical_left_under_rtl() {
    let identity = silk_identity("Sidebar rewrite");
    let room = |rtl: bool| Inputs {
        advance: &advance,
        obstacles: &[],
        rtl,
        start: Density::Expanded,
        text_size: TEXT_SIZE,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let ltr = place(&identity, &room(false)).expect("the plate fits");
    let rtl = place(&identity, &room(true)).expect("the plate fits");
    // The plate stays at the physical upper right, and its ribbon canvas does
    // not mirror in a right-to-left locale.
    assert_eq!(ltr.rect, rtl.rect);
    assert_eq!(ltr.mask, rtl.mask);
    let tab = |rtl: bool| Inputs {
        start: Density::Tab,
        ..room(rtl)
    };
    let ltr_tab = place(&identity, &tab(false)).expect("the tab fits");
    let rtl_tab = place(&identity, &tab(true)).expect("the tab fits");
    assert_eq!(ltr_tab.mask, rtl_tab.mask);
    assert_eq!(ltr_tab.mask.left, ltr_tab.rect.left + silk::TAB.inset);
}

#[test]
fn the_ribbon_drifts_at_048_rad_a_second_and_rests_at_phase_zero() {
    assert_eq!(silk::DRIFT, 0.48);
    // A plate that may not animate stands at the sheet's phase-zero frame.
    assert_eq!(silk::phase(false), 0.);
    // The drift is DRIFT radians a second, wrapped into one turn.
    assert_eq!(silk::drift_at(0.), 0.);
    assert!(
        (silk::drift_at(1.) - 0.48).abs() < 1e-5,
        "{}",
        silk::drift_at(1.)
    );
    let period = f64::from(std::f32::consts::TAU) / f64::from(silk::DRIFT);
    assert!(
        silk::drift_at(period).abs() < 1e-4,
        "{}",
        silk::drift_at(period)
    );
    assert!((silk::drift_at(1. + period) - silk::drift_at(1.)).abs() < 1e-4);
    // A plate that may animate drifts from the process's own epoch, wrapped
    // into one turn so no clock ever leaves the phase's own range.
    let running = silk::phase(true);
    assert!((0. ..std::f32::consts::TAU).contains(&running), "{running}");
    // The frozen frame is t = 0: the sampled lines are the drift-zero ones.
    let frozen = silk::ribbon_lines(1, 0, silk::phase(false));
    assert_eq!(frozen, silk::ribbon_lines(1, 0, 0.));
    // Two frames at different drift angles differ.
    assert_ne!(silk::ribbon_lines(1, 0, 0.), silk::ribbon_lines(1, 0, 0.5));
    // At phase zero the silhouette still tells the single broad ribbon (C = 1,
    // one bundle) from the six fine strands (C = 3, six bundles).
    let one = silk::ribbon_lines(0, 1, 0.);
    let six = silk::ribbon_lines(0, 3, 0.);
    assert_eq!(bundles(&one), 1);
    assert_eq!(bundles(&six), 6);
    assert_ne!(one, six);
    // The bundles are C's own at phase zero for every cut.
    for cut in 0..4u8 {
        assert_eq!(
            bundles(&silk::ribbon_lines(1, cut, 0.)),
            usize::from(silk::STRANDS[usize::from(cut)]),
            "C={cut}"
        );
    }
}

#[test]
fn silk_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(5).unwrap();
    let art = |window: &mut Harness| {
        window.focus(&owner);
        window.present(&owner);
        let commit = window
            .commit_for(&owner)
            .expect("a listed owner has an identity")
            .at_treatment(treatment);
        (commit.art, commit.slot, commit.suffix, commit.owner.clone())
    };
    let before = art(&mut window);
    assert!(before.0.inputs.is_some(), "the owner holds a dye");
    // Save, reverse the list and restore: the map comes back as it was written.
    let saved = window.save();
    let reversed: Vec<allocator::SavedRecord> = saved.iter().rev().cloned().collect();
    window
        .restore(&reversed)
        .expect("a saved map restores in any order");
    assert_eq!(window.save(), saved, "the records come back canonical");
    // Reconnect on another boot and let the agent go idle: the art stands.
    window.connect("boot-2");
    window.agent = Some(AgentStatus::Idle);
    assert_eq!(art(&mut window), before);
    // A rename and a renumbered tab move the words and nothing else.
    window.rename(left, "agent-tubes nightlies");
    window.renumber("t0", 2);
    assert_eq!(art(&mut window), before);
    // Removing the neighbour leaves the survivor's ribbon untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
}
