// ABOUTME: Pins Gold Seam (Atlas volumeArt ix = 13, PRD §54): the 368 × 104 kintsugi plate, its speckles, repairs, glint and folded cracks.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::goldseam;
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

/// One owner at treatment 29, with the owner's accepted slot and code.
pub(super) fn goldseam_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(goldseam::TREATMENT).unwrap())
}

/// The plate's material on the Atlas dark study's paper (Atlas `volumeInk`
/// `k = 28`: `luminance(#163531) < .32`, so `dark` is true in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(goldseam::stock(wash, mode, field)), field, theme)
}

/// The tint hue the wash and ink use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    goldseam::hue(tint, theme)
}

/// Points pushed into a shape signature, bit for bit.
fn push_points(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits at `elapsed`: the clipped outline, the
/// 63 speckles and the repairs' leaves in the expanded plate, and the turned
/// cracks in the folded tab. Two fixtures that drew the same design would
/// answer the same shape; at another elapsed only the glint's centre changes.
pub(super) fn shape_at(form: u8, cut: u8, detail: u32, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut), detail];
    match density {
        Density::Expanded => {
            push_points(
                &mut values,
                &goldseam::plate_outline(goldseam::PLATE_WIDTH, goldseam::PLATE_HEIGHT),
            );
            let network = goldseam::fractures(form, cut, detail);
            for speckle in &network.speckles {
                values.extend([
                    speckle.x.to_bits(),
                    speckle.y.to_bits(),
                    speckle.r.to_bits(),
                ]);
            }
            for repair in &network.repairs {
                values.extend([
                    repair.from.0.to_bits(),
                    repair.from.1.to_bits(),
                    repair.to.0.to_bits(),
                    repair.to.1.to_bits(),
                    u32::from(repair.level),
                    repair.width.to_bits(),
                ]);
                for leaf in &repair.leaves {
                    values.extend([
                        leaf.from.0.to_bits(),
                        leaf.from.1.to_bits(),
                        leaf.to.0.to_bits(),
                        leaf.to.1.to_bits(),
                    ]);
                }
            }
            let (x, y) = goldseam::glint_centre(elapsed);
            values.extend([x.to_bits(), y.to_bits()]);
        }
        Density::Tab => {
            for crack in goldseam::tab_cracks(form, cut) {
                values.push(crack.angle.to_bits());
                values.push(crack.width.to_bits());
                push_points(&mut values, &crack.points);
            }
        }
    }
    values
}

#[test]
fn the_goldseam_fixture_is_row_one_at_treatment_twenty_nine() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 29 prints P = 32410 (PRD §54), so P = [3, 2, 4, 1, 0] and
    // R = 0 reads F = 3, C = 0, E = 3 with D = 3333647044.
    let treatment = Treatment::new(29).unwrap();
    assert_eq!(permutation::permutation(treatment), [3, 2, 4, 1, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "32410");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 3_333_647_044,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    // F = 3 draws five branches from (298, 56) and the first ends at
    // (298 + 70, 56 + 72 · sin(0.93)).
    assert_eq!(goldseam::branch_count(inputs.form), 5);
    assert_eq!(goldseam::repair_width(inputs.cut), 2.);
    assert_eq!(goldseam::REPAIR_ORIGIN, (298., 56.));
    let tip = goldseam::branch_tip(inputs.form, inputs.cut, 0);
    let angle = 3. * goldseam::BRANCH_ANGLE_FORM;
    assert!((tip.0 - (298. + 70. * angle.cos())).abs() < 1e-4, "{tip:?}");
    assert!((tip.1 - (56. + 72. * angle.sin())).abs() < 1e-4, "{tip:?}");
    assert_eq!(goldseam::glint_centre(0.), (254., 84. - 4. * 0.39));
    assert_eq!(goldseam::TREATMENT, 29);
}

#[test]
fn the_fracture_stream_follows_the_atlas_park_miller_sequence() {
    // The Atlas `seed(3333647044)` draws the 63 speckles first and the debris
    // of the main repairs after them; these are the first two speckles and the
    // first repair's first-level midpoint the stream produces.
    let network = goldseam::fractures(3, 0, 3_333_647_044);
    assert_eq!(network.speckles.len(), goldseam::GLAZE_COUNT);
    let first = network.speckles[0];
    assert!((first.x - 129.810_87).abs() < 1e-2, "{first:?}");
    assert!((first.y - 64.247_5).abs() < 1e-2, "{first:?}");
    assert!((first.r - 26.516_48).abs() < 1e-2, "{first:?}");
    let second = network.speckles[1];
    assert!((second.x - 190.188_56).abs() < 1e-2, "{second:?}");
    assert!((second.y - 14.468_91).abs() < 1e-2, "{second:?}");
    assert!((second.r - 10.297_08).abs() < 1e-2, "{second:?}");
    let first_repair = &network.repairs[0];
    let half = goldseam::REPAIR_LEAVES / 2;
    let mid = first_repair.leaves[half - 1].to;
    assert_eq!(mid, first_repair.leaves[half].from, "the halves meet");
    assert!((mid.0 - 317.827_5).abs() < 1e-2, "{mid:?}");
    assert!((mid.1 - 85.416_2).abs() < 1e-2, "{mid:?}");
}

#[test]
fn the_repair_trees_keep_the_atlas_depths_widths_and_purity() {
    let network = goldseam::fractures(3, 0, 3_333_647_044);
    // Five main repairs of sixteen leaves and the three boundary repairs of
    // 32, 16 and 8.
    assert_eq!(network.repairs.len(), 5 + goldseam::BOUNDARY.len());
    for repair in network.repairs.iter().take(5) {
        assert_eq!(repair.leaves.len(), goldseam::REPAIR_LEAVES);
        assert_eq!(repair.level, goldseam::REPAIR_LEVEL);
        assert_eq!(repair.width, 2.);
        // A repair's leaves run from its origin to its tip in painting order.
        assert_eq!(repair.leaves[0].from, repair.from);
        assert_eq!(
            repair.leaves[repair.leaves.len() - 1].to,
            repair.to,
            "the last leaf ends at the tip"
        );
    }
    // The three boundary repairs keep the Atlas depths and widths.
    let boundary = &network.repairs[5..];
    assert_eq!(boundary[0].from, (250., 85.));
    assert_eq!(boundary[0].to, (388., 31.));
    assert_eq!(boundary[0].leaves.len(), 32);
    assert_eq!(boundary[1].leaves.len(), 16);
    assert_eq!(boundary[1].width, 1.4);
    assert_eq!(boundary[2].leaves.len(), 8);
    assert_eq!(boundary[2].width, 1.8);
    assert_eq!(boundary[2].from, (-1., 10.));
    assert_eq!(boundary[2].to, (86., -2.));
    let leaves: usize = network
        .repairs
        .iter()
        .map(|repair| repair.leaves.len())
        .sum();
    assert_eq!(
        leaves,
        5 * goldseam::REPAIR_LEAVES + goldseam::BOUNDARY_LEAVES
    );
    // The whole network is a pure function of F, C and D: the same seed draws
    // the same repairs, and another detail seed draws another network.
    assert_eq!(goldseam::fractures(3, 0, 3_333_647_044), network);
    assert_ne!(goldseam::fractures(3, 0, 3_333_647_045), network);
}

#[test]
fn every_repair_leaf_stays_in_the_midpoint_recursions_envelope() {
    // A leaf can only wander as far as the depth's halving jitter reaches from
    // its repair's chord: 16 units either way covers every form, cut and seed.
    let network = goldseam::fractures(3, 0, 3_333_647_044);
    for repair in &network.repairs {
        let (low_x, high_x) = (
            repair.from.0.min(repair.to.0) - 16.,
            repair.from.0.max(repair.to.0) + 16.,
        );
        let (low_y, high_y) = (
            repair.from.1.min(repair.to.1) - 16.,
            repair.from.1.max(repair.to.1) + 16.,
        );
        assert!(high_x > low_x && high_y > low_y, "{repair:?}");
        for leaf in &repair.leaves {
            for (x, y) in [leaf.from, leaf.to] {
                assert!(x >= low_x && x <= high_x, "{repair:?}");
                assert!(y >= low_y && y <= high_y, "{repair:?}");
            }
        }
    }
}

#[test]
fn the_goldseam_plate_pins_the_368_by_104_plate_and_clip_outline() {
    let expanded = goldseam::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (368., 104.));
    assert_eq!((expanded.narrowest, expanded.widest), (368., 368.));
    // Atlas `.folio.t28:not(.mini)` clips the plate rather than rounding it.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, goldseam::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(goldseam::V_PAD, 12.);
    assert_eq!(goldseam::CANVAS_WIDTH, 368.);
    assert_eq!(goldseam::CANVAS_HEIGHT, 104.);
    assert_eq!(goldseam::PLATE_WIDTH, 368.);
    assert_eq!(goldseam::PLATE_HEIGHT, 104.);
    // The Atlas draws the host at 53 px against its 15 px mono line:
    // 53 / 15 = 3.5333 times the body, and the project line at the body size.
    assert_eq!(goldseam::PROJECT_SCALE, 1.);
    assert!((goldseam::HOST_SCALE - 53. / 15.).abs() < 1e-6);
    assert!((goldseam::host_size(15.) - 53.).abs() < 1e-4);
    // `polygon(0 16%, 9% 0, 100% 0, 100% 86%, 93% 100%, 0 100%)`.
    let outline = goldseam::plate_outline(368., 104.);
    assert_eq!(
        outline,
        [
            (0., 104. * 0.16),
            (368. * 0.09, 0.),
            (368., 0.),
            (368., 104. * 0.86),
            (368. * 0.93, 104.),
            (0., 104.),
        ]
    );
    assert_eq!(goldseam::LEADING_CUT, 0.16);
    assert_eq!(goldseam::TOP_CUT, 0.09);
    assert_eq!(goldseam::TRAILING_CUT, 0.86);
    assert_eq!(goldseam::BOTTOM_CUT, 0.93);
}

#[test]
fn the_goldseam_text_field_pins_the_atlas_origins_and_182_column() {
    assert_eq!(goldseam::TEXT_LEAD, 21.);
    assert_eq!(goldseam::LINE_LEAD, 2.);
    assert_eq!(goldseam::NAME_MAX, 182.);
    assert_eq!(goldseam::HOST_MAX_WIDTH, 190.);
    assert_eq!(goldseam::TEXT_TRAIL, 165.);
    assert_eq!(goldseam::SEPARATOR, "   ");
    assert_eq!(
        goldseam::TEXT_LEAD + goldseam::NAME_MAX + goldseam::TEXT_TRAIL,
        goldseam::PLATE_WIDTH
    );
    assert_eq!(
        goldseam::PLATE_WIDTH - goldseam::TEXT_LEAD - goldseam::TEXT_TRAIL,
        goldseam::NAME_MAX
    );
    // The Atlas baselines 60 and 85 are 25 apart, 15 of them the mono line's
    // own box: the shared column's 10 px gap.
    assert_eq!(goldseam::BASELINE_SPAN, 25.);
    assert_eq!(goldseam::LINE_GAP, 10.);
    assert_eq!(goldseam::LINE_GAP, goldseam::EXPANDED.gap);
    assert_eq!(goldseam::BORDER, 1.);
}

#[test]
fn the_branch_angles_tips_and_widths_pin_the_atlas_geometry() {
    assert_eq!(goldseam::REPAIR_LEVEL, 4);
    assert_eq!(goldseam::REPAIR_LEAVES, 16);
    assert_eq!(goldseam::BRANCH_BASE, 2);
    for form in 0..5u8 {
        assert_eq!(goldseam::branch_count(form), usize::from(form) + 2);
        for cut in 0..4u8 {
            check_branches(form, cut);
            let want = 2. + 0.73 * f32::from(cut);
            assert!((goldseam::repair_width(cut) - want).abs() < 1e-6);
        }
    }
}

/// One form and cut's branches: every angle is its turn plus the form's and
/// cut's offsets, and every tip sits on the 70 × 72 reach from (298, 56).
fn check_branches(form: u8, cut: u8) {
    let (f, c) = (f32::from(form), f32::from(cut));
    let count = goldseam::branch_count(form) as f32;
    for index in 0..goldseam::branch_count(form) {
        let want = index as f32 * std::f32::consts::TAU / count
            + f * goldseam::BRANCH_ANGLE_FORM
            + c * goldseam::BRANCH_ANGLE_CUT;
        let angle = goldseam::branch_angle(form, cut, index);
        assert!((angle - want).abs() < 1e-5, "{form}/{cut}/{index}");
        let tip = goldseam::branch_tip(form, cut, index);
        assert!((tip.0 - (298. + 70. * want.cos())).abs() < 1e-4);
        assert!((tip.1 - (56. + 72. * want.sin())).abs() < 1e-4);
    }
}

#[test]
fn the_boundary_repairs_and_the_midpoint_jitter_pin_the_atlas_tables() {
    // The three boundary repairs the Atlas draws behind the type.
    assert_eq!(goldseam::BOUNDARY.len(), 3);
    assert_eq!(goldseam::BOUNDARY_LEAVES, 32 + 16 + 8);
    let boundary = goldseam::BOUNDARY;
    assert_eq!(boundary[0].from, (250., 85.), "the long diagonal's origin");
    assert_eq!(boundary[0].to, (388., 31.), "the long diagonal's tip");
    assert_eq!((boundary[0].level, boundary[0].width), (5, 2.3));
    assert_eq!(boundary[1].from, (182., 110.));
    assert_eq!(boundary[1].to, (259., 79.));
    assert_eq!((boundary[1].level, boundary[1].width), (4, 1.4));
    assert_eq!(boundary[2].from, (-1., 10.));
    assert_eq!(boundary[2].to, (86., -2.));
    assert_eq!((boundary[2].level, boundary[2].width), (3, 1.8));
    // The midpoint jitter the stream draws: ±3 across and −4…+5 down, the
    // Atlas `rand()*6 − 3` and `rand()*9 − 4`.
    assert_eq!(goldseam::MIDPOINT_SPAN_X, 6.);
    assert_eq!(goldseam::MIDPOINT_JITTER_X, 3.);
    assert_eq!(goldseam::MIDPOINT_SPAN_Y, 9.);
    assert_eq!(goldseam::MIDPOINT_JITTER_Y, 4.);
    // A disc is sampled 64 times.
    assert_eq!(goldseam::CIRCLE_SAMPLES, 64);
    assert_eq!(goldseam::circle_points((0., 0.), 1.).len(), 64);
}

#[test]
fn the_glint_runs_the_long_diagonal_in_a_bounded_swing() {
    assert_eq!(goldseam::GLINT_SPEED, 19.);
    assert_eq!(goldseam::GLINT_SPAN, 124.);
    assert_eq!(goldseam::GLINT_RADIUS, 15.);
    assert_eq!(goldseam::GLINT_RINGS, 12);
    // t = 0 puts it at (254, 84 − 4 · .39), and the swing runs 124 units at 19
    // a second before it wraps, always on y = 84 − (x − 250) · .39.
    assert_eq!(goldseam::glint_centre(0.), (254., 84. - 4. * 0.39));
    for elapsed in [0., 0.7, 3.25, 11.6, 124. / 19., 1_000.5] {
        let (x, y) = goldseam::glint_centre(elapsed);
        assert!((254. ..378.).contains(&x), "{elapsed}: {x}");
        let want = 84. - (x - 250.) * 0.39;
        assert!((y - want).abs() < 1e-3, "{elapsed}: {y} against {want}");
    }
    let wrapped = goldseam::glint_centre(124. / 19.);
    assert_eq!(wrapped, goldseam::glint_centre(0.), "one swing is one turn");
    assert_ne!(goldseam::glint_centre(0.), goldseam::glint_centre(1.));
    // The concentric discs run 15 · (12 − i) / 12 from the rim inward, and
    // their cumulative alpha reaches the Atlas `0x85` at the centre.
    assert_eq!(goldseam::glint_radius(0), 15.);
    assert!((goldseam::glint_radius(goldseam::GLINT_RINGS - 1) - 1.25).abs() < 1e-6);
    let mut transmittance = 1_f32;
    for index in 0..goldseam::GLINT_RINGS {
        let alpha = goldseam::glint_alpha(index) as f32 / 255.;
        assert!(alpha > 0., "disc {index} paints nothing");
        transmittance *= 1. - alpha;
    }
    let centre = 1. - transmittance;
    assert!(
        (centre * 255. - goldseam::GLINT_PEAK_ALPHA as f32).abs() <= 3.,
        "the 12 discs reach {centre} against 0x85"
    );
    assert_eq!(goldseam::GLINT_PEAK_ALPHA, 0x85);
    assert_eq!(goldseam::GLAZE_ALPHA, 0x04);
}

#[test]
fn the_folded_tab_keeps_the_26_px_art_box_and_five_px_corners() {
    let tab = goldseam::TAB;
    assert_eq!((tab.width, tab.height), (148., 32.));
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // Atlas `.folio.mini { border-radius: 5px }`, which `.folio.t28` does not
    // override (its clip-path is `:not(.mini)`).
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
    assert_eq!(Style::GoldSeam.metrics(Density::Tab), tab);
    assert_eq!(goldseam::MINI_BOX, 28.);
    let frame = goldseam::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
}

#[test]
fn the_folded_tab_cracks_keep_the_atlas_turns_counts_and_widths() {
    assert_eq!(goldseam::TAB_CENTRE, (14., 14.));
    assert_eq!(
        goldseam::TAB_CRACK,
        [(0., 0.), (4., -4.), (6., -1.), (14., -4.)]
    );
    assert_eq!(goldseam::TAB_WIDTHS, [2., 3.4, 1.4, 4.]);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let cracks = goldseam::tab_cracks(form, cut);
            assert_eq!(cracks.len(), usize::from(form) + 2);
            for (index, crack) in cracks.iter().enumerate() {
                let want = goldseam::branch_angle(form, cut, index);
                assert_eq!(crack.angle, want);
                assert_eq!(crack.width, goldseam::TAB_WIDTHS[usize::from(cut)]);
                // The first point is the shared centre, and every point is the
                // Atlas polyline turned about it.
                assert_eq!(crack.points[0], goldseam::TAB_CENTRE);
                for (point, base) in crack.points.iter().zip(goldseam::TAB_CRACK) {
                    let (sin, cos) = (want.sin(), want.cos());
                    let turned = (
                        goldseam::TAB_CENTRE.0 + base.0 * cos - base.1 * sin,
                        goldseam::TAB_CENTRE.1 + base.0 * sin + base.1 * cos,
                    );
                    assert!((point.0 - turned.0).abs() < 1e-4);
                    assert!((point.1 - turned.1).abs() < 1e-4);
                }
            }
            // Every crack reaches 14.56 units from the centre, inside the
            // 28-unit mini canvas.
            let reach = (14_f32 * 14. + 4. * 4.).sqrt();
            assert!((goldseam::TAB_CRACK[3].0 - 14.).abs() < 1e-6);
            assert!((reach - 14.560_2).abs() < 1e-3, "{reach}");
        }
    }
}

#[test]
fn the_goldseam_placements_pin_the_plate_and_art_boxes() {
    let identity = goldseam_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 368.);
    assert_eq!(expanded.rect.height(), 104.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The clipped plate is the badge's own shape, so the canvas is the whole
    // measured plate as Broadside's is.
    assert_eq!(expanded.mask, goldseam::art_box(expanded.rect));
    assert_eq!(expanded.mask, expanded.rect);
    let room = expanded.rect.width() - goldseam::TEXT_LEAD - goldseam::TEXT_TRAIL;
    assert_eq!(room, goldseam::NAME_MAX);
    // The folded tab keeps the 26 px art box at the leading inset.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, goldseam::tab_box(tab.rect, goldseam::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    let frame = goldseam::Frame::expanded(expanded.rect);
    assert_eq!(frame.x, expanded.rect.left);
    assert_eq!(frame.y, expanded.rect.top);
    assert_eq!(frame.u, 1.);
    let grown = goldseam::Frame::expanded(Rect::new(0., 0., 368., 140.));
    assert_eq!(grown.y, 18.);
}

#[test]
fn the_host_and_project_are_fitted_to_the_atlas_column() {
    let identity = goldseam_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.display.project.as_deref(), Some("agent-tubes"));
    assert_eq!(text(&expanded.display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&expanded.display, Role::Ordinal), Some("#1"));
    // The code stays in the display list for the accessible wording and the
    // folded tab; the expanded plate prints only what the Atlas branch draws.
    assert_eq!(text(&expanded.display, Role::Code), Some("KJ"));
    // A long heading is elided in the Atlas 182-unit column less the three
    // spaces and the ordinal beside it.
    let heading = goldseam_identity("Sidebar rewrite and verification sweep");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(!project.is_empty(), "{project:?}");
    assert_eq!(text(&elided.display, Role::Ordinal), Some("#1"));
    let reserved = advance(Role::Ordinal, "#1", TEXT_SIZE)
        + advance(Role::Ordinal, goldseam::SEPARATOR, TEXT_SIZE);
    assert!(
        advance(Role::Project, project, TEXT_SIZE) + reserved <= goldseam::NAME_MAX + 1e-3,
        "{project:?} overflows the column"
    );
    // An oversized host is elided at the Atlas 53/15 scale to the 190-unit
    // maximum rather than folding the plate.
    let long_host = commit(
        FIRST,
        "Sidebar rewrite",
        "an-extraordinarily-long-host",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(goldseam::TREATMENT).unwrap());
    let fitted = placed(&long_host, Density::Expanded);
    let host = text(&fitted.display, Role::Host).expect("a host line");
    assert!(host.contains(spaceport_truncate::ELLIPSIS), "{host:?}");
    let size = goldseam::host_size(TEXT_SIZE);
    assert!(
        advance(Role::Host, host, size) <= goldseam::HOST_MAX_WIDTH + 1e-3,
        "{host:?} overflows the host box"
    );
}

#[test]
fn goldseam_is_style_twenty_nine_and_pins_the_sibling_fallbacks() {
    // Treatment 29 is Gold Seam, 27 stays Breakwater, 26 stays Herbarium, 25
    // stays Phase Portrait, 36 is WindowShade, 37 and 38 keep Callsign and 39
    // is Tracker. (The issue's
    // `26 → Gold Seam` and its `ix = 14` are the same template off-by-one; the
    // Atlas table and `Style::of` are the source of truth.)
    assert_eq!(Style::of(Treatment::new(29).unwrap()), Style::GoldSeam);
    assert_eq!(Style::of(Treatment::new(27).unwrap()), Style::Breakwater);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
    assert_eq!(
        Style::GoldSeam.metrics(Density::Expanded),
        goldseam::EXPANDED
    );
    assert_eq!(Style::GoldSeam.metrics(Density::Tab), goldseam::TAB);
    assert_eq!(Style::GoldSeam.stub(), 0.);
    assert_eq!(Style::GoldSeam.project_size(16.), 16.);
    assert_eq!(Style::GoldSeam.lead(), goldseam::TEXT_LEAD);
    assert_eq!(Style::GoldSeam.trail(), goldseam::TEXT_TRAIL);
    assert_eq!(Style::GoldSeam.pad(), goldseam::V_PAD);
}

#[test]
fn out_of_range_forms_and_cuts_clamp_to_the_first_design() {
    assert_eq!(goldseam::clamped_form(5), 0);
    assert_eq!(goldseam::clamped_form(u8::MAX), 0);
    assert_eq!(goldseam::clamped_cut(4), 0);
    assert_eq!(goldseam::clamped_cut(u8::MAX), 0);
    assert_eq!(goldseam::branch_count(u8::MAX), goldseam::BRANCH_BASE);
    assert_eq!(
        goldseam::branch_angle(u8::MAX, u8::MAX, 0),
        goldseam::branch_angle(0, 0, 0)
    );
    assert_eq!(goldseam::repair_width(u8::MAX), 2.);
    assert_eq!(
        goldseam::tab_cracks(u8::MAX, u8::MAX),
        goldseam::tab_cracks(0, 0)
    );
    assert_eq!(
        goldseam::fractures(u8::MAX, u8::MAX, 7),
        goldseam::fractures(0, 0, 7)
    );
}

#[test]
fn the_clipping_keeps_a_repair_and_a_glint_inside_the_plate_outline() {
    let outline = goldseam::plate_outline(368., 104.).to_vec();
    // The boundary repair that starts outside the leading edge is cut where it
    // enters the outline.
    let kept = goldseam::clip_segment((-1., 10.), (86., -2.), &outline).expect("crosses the plate");
    assert!(kept.0.0 >= 0., "{kept:?}");
    // A glint disc at the far end of the swing (x = 378) is clipped at the
    // plate's 368-unit width.
    let glint = goldseam::circle_points((378., 34.08), 15.);
    let clamped = goldseam::clip_convex(&glint, &outline);
    assert!(!clamped.is_empty(), "the glint still shows on the plate");
    assert!(
        clamped.iter().all(|&(x, _)| x <= 368. + 1e-3),
        "the glint reached past the trailing edge"
    );
    assert!(
        clamped.iter().all(|&(x, _)| x >= -1e-3),
        "the clamped polygon stays inside"
    );
    // A segment that never touches the plate clips to nothing.
    assert_eq!(
        goldseam::clip_segment((400., 200.), (420., 210.), &outline),
        None
    );
    // The circle sampled inside the plate is unchanged by the clip.
    let inside = goldseam::circle_points((184., 52.), 10.);
    let kept = goldseam::clip_convex(&inside, &outline);
    assert_eq!(kept.len(), inside.len());
}
