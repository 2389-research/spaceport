// ABOUTME: Pins Departures (PRD §34): the 379 × 92 split-flap board, its arrow table, housings, lamps and folded tab.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::departures;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use palette::{DYES, Field, Reading, Wash};
use spaceport_client::protocol::AgentStatus;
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

/// One owner at treatment 09, with the owner's accepted slot and code.
pub(super) fn departures_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(departures::TREATMENT).unwrap())
}

/// The board's material on the deep field Departures keeps (PRD §34).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(wash), field, theme)
}

#[test]
fn the_departures_sheet_fixture_is_row_one_at_treatment_nine() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 09 prints P = 21430 (PRD §11 table, §34), so P = [2, 1, 4, 3,
    // 0] and R = 0 reads F = 2, C = 0, E = 2 with D = 1504848168 (PRD §34).
    let treatment = Treatment::new(9).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 1, 4, 3, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "21430");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_504_848_168,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    // F = 2 is the northwest arrow in the bare flap (C = 0): no housing, and the
    // arrow keeps the soft ink rather than reversing.
    assert_eq!(
        departures::direction(inputs.form),
        departures::Direction::NorthWest
    );
    assert!(
        departures::housing(
            inputs.cut,
            departures::HOUSING_CENTRE,
            departures::HOUSING_RADIUS
        )
        .is_empty()
    );
    assert!(!departures::reversed(inputs.cut));
}

#[test]
fn the_departures_board_pins_the_379_by_92_plate() {
    let expanded = departures::EXPANDED;
    assert_eq!(expanded.width, 379.);
    assert_eq!(expanded.height, 92.);
    assert_eq!((expanded.narrowest, expanded.widest), (379., 379.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (8., 8., 8.)
    );
    assert_eq!(expanded.gap, 8.);
    assert_eq!(expanded.inset, departures::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(departures::V_PAD, 12.);
    assert_eq!(departures::CANVAS_WIDTH, 380.);
    assert_eq!(departures::CANVAS_HEIGHT, 108.);
    assert_eq!(departures::PLATE_WIDTH, 379.);
    assert_eq!(departures::PLATE_HEIGHT, 92.);
    // 8.8% of the 379 px plate against the sheet's 15 px host.
    assert_eq!(departures::PROJECT_SCALE, 2.2235);
    assert!((departures::PROJECT_SCALE - 379. * 0.088 / 15.).abs() < 1e-4);
}

#[test]
fn the_departures_lead_trail_and_flap_cell_pin_the_sheet() {
    // The text column starts at 4% of the plate and stops before the sheet's
    // 248th unit, the left edge of the widest housing: 132 sheet units at the
    // plate's own scale.
    assert!((departures::TEXT_LEAD - 15.16).abs() < 1e-4);
    assert!((departures::TEXT_LEAD - 379. * 0.04).abs() < 1e-4);
    assert_eq!(departures::ART_LEFT, 248.);
    assert!((departures::TEXT_TRAIL - 131.6526).abs() < 1e-3);
    assert!((departures::TEXT_TRAIL - 132. * 379. / 380.).abs() < 1e-4);
    // A flap is 7.5% of the plate wide, 28.425 px, on a 2 px pitch with 3 px
    // corners, and holds a glyph up to 80% of its size.
    assert!((departures::CELL_WIDTH - 28.425).abs() < 1e-4);
    assert!((departures::CELL_WIDTH - 379. * 0.075).abs() < 1e-4);
    assert!((departures::CELL_TEXT_MAX - 28.425 / 0.8).abs() < 1e-4);
    assert_eq!(departures::CELL_GAP, 2.);
    assert_eq!(departures::CELL_RADIUS, 3.);
}

#[test]
fn departures_is_style_nine_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 09 is Departures, and the treatments this test names beside it
    // are their own: 10 is Waterfall, 11 is Ex Libris, 12 is Gridline, 13 is
    // Truss, 14 is Rose Window, 15 is Cassette, 16 is Primary, 20 is Afterimage,
    // 22 is Flyback, 23 is Contact Sheet, 24 is Patchbay, and 17–19 and 21 are
    // not drawn yet.
    assert_eq!(Style::of(Treatment::new(9).unwrap()), Style::Departures);
    assert_eq!(Style::of(Treatment::new(8).unwrap()), Style::Relief);
    assert_eq!(Style::of(Treatment::new(10).unwrap()), Style::Waterfall);
    assert_eq!(Style::of(Treatment::new(11).unwrap()), Style::ExLibris);
    assert_eq!(Style::of(Treatment::new(12).unwrap()), Style::Gridline);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(
        Style::Departures.metrics(Density::Expanded),
        departures::EXPANDED
    );
    assert_eq!(Style::Departures.stub(), 0.);
    assert_eq!(Style::Departures.project_size(16.), 16. * 2.2235);
    assert_eq!(Style::Departures.lead(), departures::TEXT_LEAD);
    assert_eq!(Style::Departures.trail(), departures::TEXT_TRAIL);
    assert_eq!(Style::Departures.pad(), departures::V_PAD);
}

#[test]
fn the_folded_tab_keeps_the_sheet_corners_and_the_twenty_six_px_departure_box() {
    let tab = departures::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Departures.metrics(Density::Tab), departures::TAB);
    // The sheet scales its 26 × 26 mini canvas into the 26 px art box, so one
    // mini unit is one logical pixel.
    let frame = departures::Frame::tab(tab);
    assert_eq!(frame.ux, 1.);
    assert_eq!(frame.uy, 1.);
    assert_eq!(departures::TAB_BOX, 26.);
    // The arrow is centred in the 26 px box and its split is a single 1-unit
    // line across the whole box.
    assert_eq!(departures::TAB_CENTRE, (13., 13.));
    assert_eq!(departures::TAB_SPLIT, (12., 13.));
    assert_eq!(frame.point(0., departures::TAB_SPLIT.0), (0., 12.));
    assert_eq!(
        frame.point(departures::TAB_BOX, departures::TAB_SPLIT.1),
        (26., 13.)
    );
    // The bare flap's tile and the 12-unit housing both sit inside the box.
    let (x, y, width, height) = departures::TAB_FLAP;
    assert_eq!(
        frame.point(x + width, y + height),
        (departures::TAB_BOX - 1., departures::TAB_BOX - 1.)
    );
    assert!(x <= departures::TAB_CENTRE.0 - departures::TAB_RADIUS);
    assert!(departures::TAB_CENTRE.0 + departures::TAB_RADIUS <= departures::TAB_BOX);
    for shape in departures::housing(3, departures::TAB_CENTRE, departures::TAB_RADIUS) {
        let departures::Shape::Rect { y, height, .. } = shape else {
            panic!("the rails are rectangles");
        };
        assert!(
            y >= 0. && y + height <= departures::TAB_BOX,
            "{y} + {height}"
        );
    }
}

#[test]
fn the_board_lands_on_the_plate_frame_where_the_sheet_stretches_it() {
    let frame = departures::Frame::expanded(Rect::new(0., 0., 379., 92.));
    assert!((frame.ux - 379. / 380.).abs() < 1e-6);
    assert!((frame.uy - 92. / 108.).abs() < 1e-6);
    assert_eq!(frame.y, 0.);
    let (x, y) = frame.point(departures::CANVAS_WIDTH, departures::CANVAS_HEIGHT);
    assert!((x - 379.).abs() < 1e-3, "{x}");
    assert!((y - 92.).abs() < 1e-3, "{y}");
    // The housing sits at the sheet's (265, 78).
    let (hx, hy) = frame.point(departures::HOUSING_CENTRE.0, departures::HOUSING_CENTRE.1);
    assert!((hx - 264.30).abs() < 0.05, "{hx}");
    assert!((hy - 66.44).abs() < 0.05, "{hy}");
    // A plate grown for larger text keeps the sheet's scale and anchors the art
    // to its lower edge, so the arrow and its lamps stay where the sheet draws
    // them and the text column above them grows.
    let tall = departures::Frame::expanded(Rect::new(0., 0., 379., 140.));
    assert!((tall.uy - 92. / 108.).abs() < 1e-6);
    assert_eq!(tall.y, 48.);
    let (_, bottom) = tall.point(0., departures::CANVAS_HEIGHT);
    assert!((bottom - 140.).abs() < 1e-3, "{bottom}");
}

#[test]
fn the_form_chooses_the_five_directions_and_the_cut_the_four_housings() {
    use departures::Direction;
    assert_eq!(departures::direction(0), Direction::North);
    assert_eq!(departures::direction(1), Direction::SouthEast);
    assert_eq!(departures::direction(2), Direction::NorthWest);
    assert_eq!(departures::direction(3), Direction::East);
    assert_eq!(departures::direction(4), Direction::South);
    // Past the sheet's five forms the first direction is read, and past its
    // four cuts the bare flap.
    assert_eq!(departures::direction(5), Direction::North);
    assert_eq!(departures::clamped_form(9), 0);
    assert_eq!(departures::clamped_cut(4), 0);
    // The bare flap draws no housing at all.
    let (centre, radius) = (departures::HOUSING_CENTRE, departures::HOUSING_RADIUS);
    assert!(departures::housing(0, centre, radius).is_empty());
    // The round housing is the sheet's 17-unit disc at (265, 78).
    assert_eq!(
        departures::housing(1, centre, radius),
        vec![departures::Shape::Disc { centre, radius }]
    );
    // The square housing is 34 × 34 from (248, 61).
    assert_eq!(
        departures::housing(2, centre, radius),
        vec![departures::Shape::Rect {
            x: 248.,
            y: 61.,
            width: 34.,
            height: 34.,
        }]
    );
    // The rails are 34 × 3 at the square's top and bottom edges.
    assert_eq!(
        departures::housing(3, centre, radius),
        vec![
            departures::Shape::Rect {
                x: 248.,
                y: 61.,
                width: 34.,
                height: 3.,
            },
            departures::Shape::Rect {
                x: 248.,
                y: 92.,
                width: 34.,
                height: 3.,
            },
        ]
    );
    // The arrow reverses to the ground over the filled housings and keeps the
    // soft ink over the bare flap and between the rails.
    assert!(!departures::reversed(0));
    assert!(departures::reversed(1));
    assert!(departures::reversed(2));
    assert!(!departures::reversed(3));
    assert!(!departures::reversed(4));
}

#[test]
fn the_split_leaves_both_arrowhead_strokes_visible_in_the_tab() {
    let (top, bottom) = departures::TAB_SPLIT;
    assert_eq!((top, bottom), (12., 13.));
    for form in 0..5u8 {
        let direction = departures::direction(form);
        let [shaft, left, right] = departures::placed_strokes(
            direction,
            departures::TAB_CENTRE,
            departures::TAB_ARROW_REACH,
        );
        // The arrow stays inside the 26 px box with room for its stroke.
        for point in [shaft[0], shaft[1], left[0], left[1], right[0], right[1]] {
            let inset = departures::TAB_ARROW_STROKE / 2.;
            assert!(
                point.0 >= inset && point.0 <= 26. - inset,
                "{direction:?} x {}",
                point.0
            );
            assert!(
                point.1 >= inset && point.1 <= 26. - inset,
                "{direction:?} y {}",
                point.1
            );
        }
        // Both arrowhead strokes keep a visible length clear of the split band,
        // east above all: its head reaches across the box's middle.
        for (name, stroke) in [("left", left), ("right", right)] {
            let outside = departures::outside_band(stroke, (top, bottom));
            assert!(
                outside >= 2.,
                "{direction:?} {name} head: {outside} units clear of the split"
            );
        }
    }
    // The east arrow's shaft lies along the split's own y, so the band does
    // cross the arrow rather than miss it; the head is what stays readable.
    let [shaft, ..] = departures::placed_strokes(
        departures::Direction::East,
        departures::TAB_CENTRE,
        departures::TAB_ARROW_REACH,
    );
    assert_eq!(shaft[0].1, 13.);
    assert_eq!(departures::outside_band(shaft, (top, bottom)), 0.);
    // A stroke wholly clear of the band keeps all its length.
    let level = [(0., 5.), (10., 5.)];
    assert_eq!(departures::outside_band(level, (top, bottom)), 10.);
    // A vertical stroke of ten units through the band keeps the nine that lie
    // clear of its one-unit thickness.
    let crossing = [(0., 7.), (0., 17.)];
    assert!((departures::outside_band(crossing, (top, bottom)) - 9.).abs() < 1e-4);
    // A stroke entirely inside the band keeps nothing.
    let inside = [(0., 12.5), (4., 12.5)];
    assert_eq!(departures::outside_band(inside, (top, bottom)), 0.);
}

#[test]
fn the_six_lamps_advance_two_steps_a_second_and_never_the_arrow() {
    assert_eq!(departures::LAMPS, 6);
    assert_eq!(departures::LAMP_STEPS_PER_SECOND, 2.);
    for index in 0..departures::LAMPS {
        let (x, y, width, height) = departures::lamp_rect(index);
        assert_eq!(x, 284. + 12. * index as f32);
        assert_eq!((y, width, height), (79., 8., 4.));
    }
    // The lamps sit beyond the widest housing and inside the canvas.
    let (last_x, ..) = departures::lamp_rect(departures::LAMPS - 1);
    assert!(284. > departures::HOUSING_CENTRE.0 + departures::HOUSING_RADIUS);
    assert!(last_x + departures::LAMP_WIDTH <= departures::CANVAS_WIDTH);
    // Two steps a second: the lit lamp is floor(2t) mod 6.
    assert_eq!(departures::lit_at(0.), 0);
    assert_eq!(departures::lit_at(0.499), 0);
    assert_eq!(departures::lit_at(0.5), 1);
    assert_eq!(departures::lit_at(1.), 2);
    assert_eq!(departures::lit_at(1.5), 3);
    assert_eq!(departures::lit_at(2.99), 5);
    assert_eq!(departures::lit_at(3.), 0);
    assert_eq!(departures::lit_at(1000.), departures::lit_at(1003.));
    assert!(departures::lit_at(1000.) < departures::LAMPS);
    // Every one of the six lamps takes its turn in one cycle of three seconds.
    let mut seen = std::collections::BTreeSet::new();
    for step in 0..12 {
        seen.insert(departures::lit_at(step as f64 * 0.5));
    }
    assert_eq!(seen.len(), departures::LAMPS);
    // A plate that may not animate stands with the first lamp lit.
    assert_eq!(departures::lit(false), 0);
    assert!(departures::lit(true) < departures::LAMPS);
    // The arrow never animates: its direction reads `F` alone and takes no
    // clock, so the five forms are five fixed points. The lamps do not move it.
    use departures::Direction;
    assert_eq!(
        (0..5u8).map(departures::direction).collect::<Vec<_>>(),
        vec![
            Direction::North,
            Direction::SouthEast,
            Direction::NorthWest,
            Direction::East,
            Direction::South,
        ]
    );
}

#[test]
fn the_flap_cells_are_fixed_width_uppercase_cells() {
    assert_eq!(departures::cells("Sidebar rewrite").len(), 15);
    assert_eq!(
        departures::cells("Sidebar rewrite"),
        "SIDEBAR REWRITE".chars().collect::<Vec<char>>()
    );
    // One fixed width per character whatever the glyph: W and I take one cell.
    assert_eq!(
        departures::project_width("WWW"),
        departures::project_width("III")
    );
    assert_eq!(departures::project_width("A"), departures::CELL_WIDTH);
    assert!(
        (departures::project_width("AB") - (2. * departures::CELL_WIDTH + departures::CELL_GAP))
            .abs()
            < 1e-4
    );
    assert_eq!(departures::project_width(""), 0.);
    // A case expansion is cells too, as the uppercasing is what is drawn.
    assert_eq!(
        departures::project_width("ß"),
        departures::project_width("SS")
    );
    // The cell text is the sheet's 8.8cqw of the body and is capped where a
    // capital 80% of its size fills the cell, so 200% text stays inside.
    let small = departures::cell_text_size(TEXT_SIZE);
    assert!((small - TEXT_SIZE * 2.2235).abs() < 1e-3, "{small}");
    assert!(small < departures::CELL_TEXT_MAX);
    let big = departures::cell_text_size(TEXT_SIZE * 2.);
    assert_eq!(big, departures::CELL_TEXT_MAX);
    assert!(big <= departures::CELL_WIDTH / 0.8);
    assert!(0.8 * big <= departures::CELL_WIDTH);
    // The cell is the Atlas 1.12 line with 2 px above and below.
    assert!((departures::cell_height(small) - (small * 1.12 + 4.)).abs() < 1e-4);
    assert!(departures::cell_height(big) < departures::PLATE_HEIGHT - 2. * departures::V_PAD);
}

#[test]
fn the_departures_placements_pin_the_board_the_lead_and_the_departure_box() {
    let identity = departures_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 379.);
    assert_eq!(expanded.rect.height(), 92.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The words have 232.19 px beside the 15.16 px lead and the 131.65 px the
    // arrow and its lamps reserve.
    assert!(
        (expanded.rect.width() - departures::TEXT_LEAD - departures::TEXT_TRAIL - 232.19).abs()
            < 0.05
    );
    // The mask is the board inside its 1 px border.
    assert_eq!(expanded.mask, departures::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!((expanded.mask.width(), expanded.mask.height()), (377., 90.));
    // The folded tab keeps the 26 px departure box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, departures::tab_box(tab.rect, departures::TAB));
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
fn the_project_is_fitted_to_the_cells_the_room_holds() {
    let identity = departures_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - departures::TEXT_LEAD - departures::TEXT_TRAIL;
    let project = expanded
        .display
        .project
        .as_deref()
        .expect("the expanded board draws the project");
    let count = departures::cells(project).len();
    // The flap cells, not the shaped advance, are what the fit measures: seven
    // 28.425 px cells and six 2 px gaps take 210.975 px of the 232.19 px room,
    // and an eighth cell would not fit.
    assert_eq!(count, 7, "{project:?}");
    assert!(departures::project_width(project) <= text_room + 1e-3);
    assert!(departures::project_width(project) > text_room - departures::CELL_WIDTH);
    assert!(
        departures::project_width("SIDEBARX") > text_room,
        "an eighth cell would cross into the arrow"
    );
    // The frozen cells take the same room at 200% text.
    let big = Inputs {
        text_size: TEXT_SIZE * 2.,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let grown = place(&identity, &big).expect("the board fits at 200% text");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown board draws the project");
    assert_eq!(departures::cells(project).len(), count);
    // A project the cells hold is drawn whole.
    let short = departures_identity("Ops");
    let short = placed(&short, Density::Expanded);
    assert_eq!(short.display.project.as_deref(), Some("Ops"));
}

#[test]
fn departures_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = departures_identity("Sidebar rewrite");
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

#[test]
fn twenty_fixtures_draw_twenty_distinct_departures() {
    let treatment = Treatment::new(9).unwrap();
    let theme = Theme::builtin("Default").expect("the default theme");
    let mut shapes = std::collections::BTreeSet::new();
    let mut devices = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        shapes.insert((inputs.form, inputs.cut));
        // The device is the direction, the housing and the ink the housing
        // leaves the arrow, as the board draws them.
        let arrow: Vec<u32> = departures::placed_strokes(
            departures::direction(inputs.form),
            departures::HOUSING_CENTRE,
            departures::ARROW_REACH,
        )
        .iter()
        .flatten()
        .flat_map(|(x, y)| [x.to_bits(), y.to_bits()])
        .collect();
        devices.insert((
            arrow,
            departures::clamped_cut(inputs.cut),
            departures::reversed(inputs.cut),
        ));
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            departures::soft(reading),
            departures::flap_ink(reading),
        ));
    }
    assert_eq!(shapes.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(devices.len(), 20, "the fixtures repeat a device");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // The arrows themselves: five directions, twenty distinct shapes of stroke.
    let arrows: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
        .map(|form| {
            departures::placed_strokes(
                departures::direction(form),
                departures::HOUSING_CENTRE,
                departures::ARROW_REACH,
            )
            .iter()
            .flatten()
            .flat_map(|(x, y)| [x.to_bits(), y.to_bits()])
            .collect()
        })
        .collect();
    assert_eq!(arrows.len(), 5);
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_departures() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let boarded = callsign.at_treatment(Treatment::new(9).unwrap());
    assert_eq!(boarded.owner, callsign.owner);
    assert_eq!(boarded.slot, callsign.slot);
    assert_eq!(boarded.suffix, callsign.suffix);
    assert_eq!(boarded.label, callsign.label);
    assert_eq!(boarded.art.treatment, Treatment::new(9).unwrap());
    let inputs = boarded.art.inputs.expect("the fixture holds a slot");
    assert_eq!((inputs.form, inputs.cut, inputs.index), (2, 0, 2));
    assert_eq!(boarded.art.hash, callsign.art.hash);
}

#[test]
fn an_empty_workspace_keeps_the_departures_board_and_words_with_no_device() {
    let treatment = Treatment::new(9).unwrap();
    let mut identity = departures_identity("Sidebar rewrite");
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
    assert_eq!(placed.rect.width(), 379.);
    assert_eq!(placed.rect.height(), 92.);
    // The board is still measured; only its arrow, housing and lamps go.
    assert_eq!(placed.mask, departures::art_box(placed.rect));
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(9).unwrap();
    let owner = Owner::new(SCOPE, "twenty-first-owner");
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
    assert_eq!(placed.rect.width(), 379.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn departures_grows_its_plate_at_two_hundred_percent_text() {
    let identity = departures_identity("Sidebar rewrite");
    let big = TEXT_SIZE * 2.;
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let placement = place(&identity, &inputs).expect("the grown board still fits");
    let gap = departures::EXPANDED.gap;
    let content =
        measure::body_height(big * departures::PROJECT_SCALE) + measure::body_height(big) + gap;
    let expected = content + 2. * departures::V_PAD;
    assert!(expected > departures::EXPANDED.height);
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), departures::EXPANDED.width);
    // The grown board holds both lines: the flap cell, capped so its glyph
    // stays inside its cell, and the host rail's line.
    let cell = departures::cell_height(departures::cell_text_size(big));
    let drawn = cell + gap + measure::body_height(big);
    assert!(
        drawn <= placement.rect.height() - 2. * departures::V_PAD,
        "the words {drawn} must fit the {:.2} px board",
        placement.rect.height()
    );
    assert!(
        cell <= measure::body_height(big * departures::PROJECT_SCALE),
        "the flap {cell} fits the project line the measure step kept"
    );
    assert_eq!(placement.mask, departures::art_box(placement.rect));
    // The tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > departures::TAB.height);
}

#[test]
fn the_corner_band_covers_the_departures_board() {
    let style = Style::Departures;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        departures::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), departures::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), departures::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - departures::EXPANDED.width,
        0.,
        departures::EXPANDED.width,
        departures::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The device stays inside the band: the arrow, its housing and the last
    // lamp all sit within the plate's right edge.
    assert!(
        departures::lamp_rect(departures::LAMPS - 1).0 + departures::LAMP_WIDTH
            <= departures::CANVAS_WIDTH
    );
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the board meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > departures::EXPANDED.height,
        "the board grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_departures_art_stays_on_the_physical_left_under_rtl() {
    let identity = departures_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The board's canvas is the whole plate and its departure box leads from
    // the physical left in both directions.
    assert_eq!(ltr.mask.left, ltr.rect.left + 1.);
    assert_eq!(rtl.mask.left, rtl.rect.left + 1.);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + departures::TAB.inset);
}

#[test]
fn departures_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(9).unwrap();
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
    // Reconnect on another boot and let the agent go idle: the art stands and
    // the paused corner animates nothing. A theme is not an input this model
    // holds, so a theme change reaches no parameter here; the colour proofs
    // cover both themes.
    window.connect("boot-2");
    window.agent = Some(AgentStatus::Idle);
    assert_eq!(art(&mut window), before);
    let paused = window.claim();
    assert!(!paused.animates, "an idle agent animates nothing");
    // A rename and a renumbered tab move the words and nothing else.
    window.rename(left, "agent-tubes nightlies");
    window.renumber("t0", 2);
    assert_eq!(art(&mut window), before);
    // Removing the neighbour leaves the survivor's board untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
}
