// ABOUTME: Pins Fair Isle (Atlas volumeArt ix = 14, D3.30): the 374 × 108 knitted plate, its 62 × 18 stitch field, bright stitch and folded star.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::fairisle;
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

/// One owner at treatment 30, with the owner's accepted slot and code.
pub(super) fn fairisle_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(fairisle::TREATMENT).unwrap())
}

/// The plate's material on the Atlas dark study's paper (Atlas `volumeInk`
/// `k = 29`: `luminance(#8a1e32) < .32`, so `dark` is true in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(fairisle::stock(wash, mode, field)), field, theme)
}

/// The tint hue the wash and ink use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    fairisle::hue(tint, theme)
}

/// Four points pushed into a shape signature, bit for bit.
fn push_points(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's pattern and geometry as plain bits at `column`: the field's
/// stitch centres and colours in the Atlas's row-major order, followed by the
/// bright stitch's centre. Two fixtures that drew the same design would answer
/// the same signature; at another column only the bright stitch moves. The
/// folded star pushes its burst vertices, accent disc radius and core flag.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, column: u8) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for row in 0..fairisle::STITCH_ROWS {
                for col in 0..fairisle::STITCH_COLUMNS {
                    let (x, y) = fairisle::stitch_centre(col, row);
                    values.extend([x.to_bits(), y.to_bits()]);
                    values.push(fairisle::stitch_kind(form, cut, col, row) as u32);
                }
            }
            let (bx, by) = fairisle::bright_centre(column);
            values.extend([bx.to_bits(), by.to_bits()]);
        }
        Density::Tab => {
            push_points(&mut values, &fairisle::mini_burst(form, cut));
            values.push(fairisle::mini_disk_radius(cut).to_bits());
            values.push(u32::from(fairisle::mini_has_core(cut)));
        }
    }
    values
}

/// How many stitches of `kind` the field holds for `form` and `cut`.
fn count_kind(form: u8, cut: u8, kind: fairisle::Stitch) -> usize {
    (0..fairisle::STITCH_ROWS)
        .flat_map(|row| (0..fairisle::STITCH_COLUMNS).map(move |column| (column, row)))
        .filter(|&(column, row)| fairisle::stitch_kind(form, cut, column, row) == kind)
        .count()
}

/// The border bands and the motif's centre, for the pinned fixture.
fn check_fixture_stitches(form: u8, cut: u8) {
    for (column, row, want) in [
        (0, 0, fairisle::Stitch::Accent),
        (0, 1, fairisle::Stitch::Light),
        (1, 1, fairisle::Stitch::Paper),
        (0, 2, fairisle::Stitch::Accent),
        (0, 5, fairisle::Stitch::Ghost),
        (49, 8, fairisle::Stitch::Light),
        // The ninth and tenth rows both fold onto j = 8, so the first
        // column's ghost below the border repeats there.
        (0, 9, fairisle::Stitch::Ghost),
        (0, 8, fairisle::Stitch::Ghost),
        // The bottom border mirrors the top: j = 0 at row 17 and j = 1 at
        // row 16 (Light for x = 0 with form 3).
        (0, 17, fairisle::Stitch::Accent),
        (0, 16, fairisle::Stitch::Light),
    ] {
        assert_eq!(
            fairisle::stitch_kind(form, cut, column, row),
            want,
            "({column}, {row})"
        );
    }
    // The whole field's colour counts for F = 3, C = 0: 248 accent border
    // stitches, 228 lit stitches (the alternating band and the motif), 62
    // paper holes and 578 ghosts, 1116 in all.
    let counts = [
        (fairisle::Stitch::Accent, 248),
        (fairisle::Stitch::Ghost, 578),
        (fairisle::Stitch::Light, 228),
        (fairisle::Stitch::Paper, 62),
    ];
    for (kind, want) in counts {
        assert_eq!(count_kind(form, cut, kind), want, "{kind:?}");
    }
    assert_eq!(
        counts.iter().map(|&(_, want)| want).sum::<usize>(),
        fairisle::STITCH_COLUMNS * fairisle::STITCH_ROWS
    );
}

/// The bright stitch's clock: eight columns a second, wrapping every 62.
fn check_bright_clock() {
    assert_eq!(fairisle::column_at(0.), 0);
    assert_eq!(fairisle::column_at(0.124), 0);
    assert_eq!(fairisle::column_at(0.125), 1);
    assert_eq!(fairisle::column_at(1.), 8);
    assert_eq!(fairisle::column_at(7.75), 0);
    assert_eq!(fairisle::column_at(7.875), 1);
    assert_eq!(fairisle::column_at(1000.), 2);
    assert_eq!(fairisle::column_at(-1.), 0);
    assert_eq!(fairisle::column_at(f64::NAN), 0);
}

#[test]
fn the_fairisle_fixture_is_row_one_at_treatment_thirty() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 30 prints P = 32410, so P = [3, 2, 4, 1, 0] and R = 0 reads
    // F = 3, C = 0, E = 3 with D = 2561906289.
    let treatment = Treatment::new(30).unwrap();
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
            detail: 2_561_906_289,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    // F = 3 makes the flare 4; the first stitch stands at (4, 3) and the last
    // at (370, 105).
    assert_eq!(fairisle::flare(inputs.form), 4);
    assert_eq!(fairisle::stitch_centre(0, 0), (4., 3.));
    assert_eq!(fairisle::stitch_centre(61, 17), (370., 105.));
    // The bright stitch rests on the field's own row 1, column 0: (4, 9).
    assert_eq!(fairisle::bright_centre(0), (4., 9.));
    assert_eq!(fairisle::bright_centre(0), fairisle::stitch_centre(0, 1));
    check_fixture_stitches(inputs.form, inputs.cut);
    check_bright_clock();
    assert_eq!(fairisle::TREATMENT, 30);
}

#[test]
fn the_fairisle_plate_pins_the_374_by_108_plate_and_corners() {
    let expanded = fairisle::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (374., 108.));
    assert_eq!((expanded.narrowest, expanded.widest), (374., 374.));
    // Atlas `.folio.t29 { border-radius: 2px }`: 2 px expanded corners.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (2., 2., 2.)
    );
    assert_eq!(expanded.gap, 9.);
    assert_eq!(
        (fairisle::MONO_BASELINE - fairisle::PROJECT_BASELINE - fairisle::HOST_LINE),
        expanded.gap
    );
    assert_eq!(
        (
            fairisle::PROJECT_BASELINE,
            fairisle::MONO_BASELINE,
            fairisle::HOST_LINE
        ),
        (54., 78., 15.)
    );
    assert_eq!(expanded.inset, fairisle::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(fairisle::V_PAD, 12.);
    assert_eq!(fairisle::CANVAS_WIDTH, 374.);
    assert_eq!(fairisle::CANVAS_HEIGHT, 108.);
    assert_eq!(fairisle::PLATE_WIDTH, 374.);
    assert_eq!(fairisle::PLATE_HEIGHT, 108.);
    // The Atlas draws the project at 29 px and the host line at 15 px:
    // 29 / 15 = 1.9333… times the body.
    assert!((fairisle::PROJECT_SCALE - 29. / 15.).abs() < 1e-6);
    assert!((fairisle::PROJECT_SCALE - 1.9333).abs() < 1e-4);
}

#[test]
fn the_fairisle_text_field_pins_the_atlas_origins_and_188_column() {
    assert_eq!(fairisle::TEXT_LEAD, 16.);
    assert_eq!(fairisle::MONO_LEAD, 18.);
    assert_eq!(fairisle::MONO_INDENT, 2.);
    assert_eq!(fairisle::NAME_MAX, 188.);
    assert_eq!(fairisle::TEXT_TRAIL, 170.);
    assert_eq!(
        fairisle::TEXT_LEAD + fairisle::NAME_MAX + fairisle::TEXT_TRAIL,
        fairisle::PLATE_WIDTH
    );
    assert_eq!(
        fairisle::PLATE_WIDTH - fairisle::TEXT_LEAD - fairisle::TEXT_TRAIL,
        fairisle::NAME_MAX
    );
    assert_eq!(fairisle::BORDER, 1.);
}

/// The field's 62 × 18 grid, its pitch, mirror, band column and stitch arms.
fn check_field_geometry() {
    assert_eq!(fairisle::STITCH_COLUMNS, 62);
    assert_eq!(fairisle::STITCH_ROWS, 18);
    assert_eq!(fairisle::STITCH_STROKES, 2);
    assert_eq!(fairisle::STITCH_STROKE, 1.6);
    assert_eq!(fairisle::MIRROR_ROWS, 9);
    assert_eq!(fairisle::PATTERN_WIDTH, 12);
    assert_eq!(fairisle::BORDER_ROWS, 3);
    assert_eq!(fairisle::GHOST_ALPHA, 0x12);
    for column in 0..fairisle::STITCH_COLUMNS {
        for row in 0..fairisle::STITCH_ROWS {
            let (x, y) = fairisle::stitch_centre(column, row);
            assert_eq!((x, y), (4. + 6. * column as f32, 3. + 6. * row as f32));
            // Every stitch and both its arms stay inside the 374 × 108 plate.
            assert!((2. ..=fairisle::PLATE_WIDTH - 2.).contains(&x));
            assert!((2. ..=fairisle::PLATE_HEIGHT - 2.).contains(&y));
            // The mirror folds rows 9 and 10 onto the same band row.
            assert_eq!(fairisle::mirror_row(row), row.min(17 - row).min(8));
            assert_eq!(
                fairisle::pattern_column(column),
                column % fairisle::PATTERN_WIDTH
            );
        }
    }
    // Each stitch's two arms meet at its foot: (cx ± 2, cy − 2) → (cx, cy + 2).
    assert_eq!(
        fairisle::stitch_strokes((10., 20.)),
        [((8., 18.), (10., 22.)), ((12., 18.), (10., 22.))]
    );
}

/// The mirror band `j < 3` for `form`: accent rows 0 and 2, alternating row 1.
fn check_border_band(form: u8) {
    for column in 0..fairisle::STITCH_COLUMNS {
        for row in 0..fairisle::STITCH_ROWS {
            let j = fairisle::mirror_row(row);
            let kind = fairisle::stitch_kind(form, 0, column, row);
            if j == 0 || j == 2 {
                assert_eq!(kind, fairisle::Stitch::Accent, "{column} {row}");
            }
            if j == 1 {
                let want = if (column + usize::from(form)) % 2 == 1 {
                    fairisle::Stitch::Light
                } else {
                    fairisle::Stitch::Paper
                };
                assert_eq!(kind, want, "form {form} ({column}, {row})");
            }
        }
    }
}

/// The motif begins past column 37, its eye is lit for every form and cut, and
/// the flare and cut tables are the Atlas's.
fn check_motif() {
    assert_eq!(fairisle::MOTIF_FIRST_COLUMN, 38);
    assert_eq!(fairisle::FLARE, [3, 5, 8, 4, 11]);
    assert_eq!(fairisle::CUT_RADII, [3.8, 3., 5., 4.4]);
    assert_eq!(fairisle::FLARE_AMPLITUDE, 2.5);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for row in 3..=14 {
                assert_eq!(
                    fairisle::stitch_kind(form, cut, 37, row),
                    fairisle::Stitch::Ghost,
                    "column 37 is before the motif (form {form}, cut {cut}, row {row})"
                );
            }
            // The motif's centre is inside its own radius for every form, and
            // it paints no ghost at the eye.
            assert_eq!(
                fairisle::stitch_kind(form, cut, 49, 8),
                fairisle::Stitch::Light
            );
        }
    }
}

/// The Atlas `burst`: 2n vertices alternating inner and outer, the first
/// standing east at the outer radius.
fn check_burst_polygon() {
    let burst = fairisle::burst_points((0., 0.), 4, 1., 2.);
    assert_eq!(burst.len(), 8);
    assert_eq!(burst[0], (2., 0.));
    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    assert!((burst[1].0 - diagonal).abs() < 1e-6);
    assert!((burst[1].1 - diagonal).abs() < 1e-6);
    assert!(burst[2].0.abs() < 1e-6);
    assert!((burst[2].1 - 2.).abs() < 1e-6);
    assert!((burst[4].0 + 2.).abs() < 1e-6);
    assert!(burst[4].1.abs() < 1e-6);
}

#[test]
fn the_stitch_field_pins_the_atlas_geometry() {
    check_field_geometry();
    for form in 0..5u8 {
        check_border_band(form);
    }
    check_motif();
    check_burst_polygon();
}

#[test]
fn the_folded_star_keeps_the_26_px_art_box_and_five_px_corners() {
    let tab = fairisle::TAB;
    assert_eq!((tab.width, tab.height), (148., 32.));
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // Atlas `.folio.mini { border-radius: 5px }`, which `.folio.t29` does not
    // override; `t29` is in neither the zero group nor the pill group.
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
    assert_eq!(Style::FairIsle.metrics(Density::Tab), tab);
    assert_eq!(fairisle::MINI_BOX, 28.);
    let frame = fairisle::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
}

#[test]
fn the_folded_star_keeps_its_point_counts_and_radii() {
    let inner = [6., 3., 9., 7.];
    let disk = [3., 1., 5., 6.];
    assert_eq!(fairisle::MINI_CENTRE, 14.);
    assert_eq!(fairisle::MINI_OUTER, 14.);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let burst = fairisle::mini_burst(form, cut);
            let points = fairisle::flare(form);
            assert_eq!(burst.len(), 2 * points);
            for (index, &(x, y)) in burst.iter().enumerate() {
                let radius = (x - 14.).hypot(y - 14.);
                let want = if index % 2 == 1 {
                    inner[usize::from(cut)]
                } else {
                    fairisle::MINI_OUTER
                };
                assert!((radius - want).abs() < 1e-4, "form {form} cut {cut}");
                assert!((0. ..=28.).contains(&x) && (0. ..=28.).contains(&y));
            }
            assert_eq!(fairisle::mini_disk_radius(cut), disk[usize::from(cut)]);
            assert_eq!(fairisle::mini_has_core(cut), cut == 3);
        }
    }
    // The core is drawn only for C = 3, at the 3-unit radius.
    assert_eq!(fairisle::MINI_CORE_CUT, 3);
    assert_eq!(fairisle::MINI_CORE_RADIUS, 3.);
    assert_eq!(fairisle::CIRCLE_SAMPLES, 64);
    assert_eq!(fairisle::circle_points((0., 0.), 1.).len(), 64);
}

#[test]
fn the_fairisle_placements_pin_the_plate_and_art_boxes() {
    let identity = fairisle_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 374.);
    assert_eq!(expanded.rect.height(), 108.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    assert_eq!(expanded.mask, fairisle::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!(expanded.mask.width(), 372.);
    let room = expanded.rect.width() - fairisle::TEXT_LEAD - fairisle::TEXT_TRAIL;
    assert_eq!(room, fairisle::NAME_MAX);
    // The folded tab keeps the 26 px art box at the leading inset.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, fairisle::tab_box(tab.rect, fairisle::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    let frame = fairisle::Frame::expanded(expanded.rect);
    assert_eq!(frame.x, expanded.rect.left);
    assert_eq!(frame.y, expanded.rect.top);
    assert_eq!(frame.u, 1.);
    // A plate grown for larger text centres the 108-unit canvas vertically.
    let grown = fairisle::Frame::expanded(Rect::new(0., 0., 374., 132.));
    assert_eq!(grown.y, 12.);
}

#[test]
fn the_project_is_fitted_to_the_atlas_188_column() {
    let identity = fairisle_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.display.project.as_deref(), Some("agent-tubes"));
    let heading = fairisle_identity("Sidebar rewrite and verification sweep");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(!project.is_empty(), "{project:?}");
    // The host line is fitted inside the same 188-unit room, never dropping
    // the ordinal or the code.
    assert_eq!(text(&elided.display, Role::Ordinal), Some("#1"));
    assert_eq!(text(&elided.display, Role::Code), Some("KJ"));
}

#[test]
fn fairisle_is_style_thirty_and_pins_the_sibling_fallbacks() {
    // Treatment 30 is Fair Isle, 29 is Gold Seam, 28 is Bower, 27 is
    // Breakwater, 26 is Herbarium, 25 stays Phase Portrait, 36 is WindowShade
    // 37 and 38 keep Callsign and 39 is Tracker. (The card's `ix = 15` is the same template off-by-one
    // as Breakwater's; the Atlas table and `Style::of` are the source of
    // truth.)
    assert_eq!(Style::of(Treatment::new(30).unwrap()), Style::FairIsle);
    assert_eq!(Style::of(Treatment::new(29).unwrap()), Style::GoldSeam);
    assert_eq!(Style::of(Treatment::new(28).unwrap()), Style::Bower);
    assert_eq!(Style::of(Treatment::new(27).unwrap()), Style::Breakwater);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
    assert_eq!(
        Style::FairIsle.metrics(Density::Expanded),
        fairisle::EXPANDED
    );
    assert_eq!(Style::FairIsle.metrics(Density::Tab), fairisle::TAB);
    assert_eq!(Style::FairIsle.stub(), 0.);
    assert!((Style::FairIsle.project_size(15.) - 29.).abs() < 1e-4);
    assert_eq!(Style::FairIsle.lead(), fairisle::TEXT_LEAD);
    assert_eq!(Style::FairIsle.trail(), fairisle::TEXT_TRAIL);
    assert_eq!(Style::FairIsle.pad(), fairisle::V_PAD);
}

#[test]
fn out_of_range_forms_and_cuts_clamp_to_the_first_design() {
    assert_eq!(fairisle::clamped_form(5), 0);
    assert_eq!(fairisle::clamped_form(u8::MAX), 0);
    assert_eq!(fairisle::clamped_cut(4), 0);
    assert_eq!(fairisle::clamped_cut(u8::MAX), 0);
    assert_eq!(fairisle::flare(u8::MAX), 3);
    assert_eq!(fairisle::cut_radius(u8::MAX), fairisle::CUT_RADII[0]);
    for row in 0..fairisle::STITCH_ROWS {
        for column in 0..fairisle::STITCH_COLUMNS {
            assert_eq!(
                fairisle::stitch_kind(u8::MAX, u8::MAX, column, row),
                fairisle::stitch_kind(0, 0, column, row)
            );
        }
    }
    // Out-of-range indices clamp to the field's last stitch.
    assert_eq!(
        fairisle::stitch_kind(0, 0, usize::MAX, usize::MAX),
        fairisle::stitch_kind(0, 0, 61, 17)
    );
    assert_eq!(
        fairisle::stitch_centre(usize::MAX, usize::MAX),
        (370., 105.)
    );
    assert_eq!(
        fairisle::bright_centre(u8::MAX),
        fairisle::bright_centre(61)
    );
    assert_eq!(
        fairisle::mini_burst(u8::MAX, u8::MAX),
        fairisle::mini_burst(0, 0)
    );
    assert_eq!(fairisle::mini_disk_radius(u8::MAX), 3.);
    assert!(!fairisle::mini_has_core(u8::MAX));
    assert!(fairisle::mini_has_core(3));
    assert_eq!(fairisle::mirror_row(usize::MAX), 0);
    assert_eq!(fairisle::pattern_column(usize::MAX), usize::MAX % 12);
}
