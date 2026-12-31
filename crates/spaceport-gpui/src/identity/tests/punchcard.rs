// ABOUTME: Pins Punchcard (PRD §32): the 380 × 104 warm-stock card, its punch table, matrix, read head and folded tab.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::punchcard;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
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

/// One owner at treatment 07, with the owner's accepted slot and code.
fn punchcard_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ")).at_treatment(Treatment::new(7).unwrap())
}

/// Punchcard's material for one dye on its pale warm-stock field, as the
/// painter's `wash` and `Reading::of` derive it.
fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(punchcard::stock(wash, mode)), field, theme)
}

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

/// The fixture row's holes as three-character columns, top row first.
fn columns(cells: &punchcard::Cells, count: usize) -> Vec<String> {
    cells
        .iter()
        .take(count)
        .map(|rows| {
            rows.iter()
                .map(|&set| if set { '#' } else { '.' })
                .collect()
        })
        .collect()
}

#[test]
fn the_punchcard_sheet_fixture_is_row_one_at_treatment_seven() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 07 prints P = 24130 (PRD §11 table, §32), so P = [2, 4, 1, 3,
    // 0] and R = 0 reads F = 2, C = 0, E = 2 with D = 2695809351 (PRD §32).
    let treatment = Treatment::new(7).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 4, 1, 3, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "24130");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 2_695_809_351,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    // E = 2 reads the punch table's third word, 0x842.
    assert_eq!(punchcard::punched_word(inputs.index), 0x842);
    assert_eq!(punchcard::PUNCHES[2], 0x842);
}

#[test]
fn the_punchcard_plate_pins_the_380_by_104_card_and_its_cut_corner() {
    let expanded = punchcard::EXPANDED;
    assert_eq!(expanded.width, 380.);
    assert_eq!(expanded.height, 104.);
    assert_eq!(expanded.narrowest, 380.);
    assert_eq!(expanded.widest, 380.);
    // The card has square corners and a 12 px cut at its upper-left corner.
    assert_eq!(expanded.corners_left, 0.);
    assert_eq!(expanded.corners_right, 0.);
    assert_eq!(expanded.corners_bottom_right, 0.);
    assert_eq!(punchcard::CORNER_CUT, 12.);
    assert_eq!(expanded.gap, 5.);
    assert_eq!(expanded.inset, punchcard::TEXT_LEAD);
    assert_eq!(punchcard::TEXT_LEAD, 19.);
    assert_eq!(punchcard::TEXT_TRAIL, 121.);
    assert_eq!(punchcard::V_PAD, 12.);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(punchcard::CANVAS_WIDTH, 380.);
    assert_eq!(punchcard::CANVAS_HEIGHT, 108.);
    assert_eq!(punchcard::PLATE_WIDTH, 380.);
    assert_eq!(punchcard::PLATE_HEIGHT, 104.);
    assert_eq!(punchcard::PROJECT_SCALE, 2.0629);
    assert_eq!(punchcard::HOST_CODE_SCALE, 2.1429);
    assert_eq!(
        punchcard::plate_outline(380., 104.),
        vec![(0., 12.), (12., 0.), (380., 0.), (380., 104.), (0., 104.),]
    );
}

#[test]
fn punchcard_is_style_seven_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 07 is Punchcard, and the treatments this test names beside it
    // are their own.
    assert_eq!(Style::of(Treatment::new(7).unwrap()), Style::Punchcard);
    assert_eq!(Style::of(Treatment::new(6).unwrap()), Style::Pennant);
    assert_eq!(
        Style::Punchcard.metrics(Density::Expanded),
        punchcard::EXPANDED
    );
    assert_eq!(Style::Punchcard.stub(), 0.);
    assert_eq!(Style::Punchcard.project_size(16.), 16. * 2.0629);
    assert_eq!(Style::Punchcard.lead(), punchcard::TEXT_LEAD);
    assert_eq!(Style::Punchcard.trail(), punchcard::TEXT_TRAIL);
    assert_eq!(Style::Punchcard.pad(), punchcard::V_PAD);
}

#[test]
fn the_folded_tab_keeps_the_first_four_columns_as_4_by_6_holes_on_6_by_8_pitch() {
    let tab = punchcard::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 8.));
    assert_eq!(Style::Punchcard.metrics(Density::Tab), punchcard::TAB);
    // The sheet scales its 26 × 26 mini canvas into the 26 px art box.
    let frame = punchcard::Frame::tab(tab);
    assert_eq!(frame.ux, 1.);
    assert_eq!(frame.uy, 1.);
    assert_eq!(
        frame.point(punchcard::FOLDED_X, punchcard::FOLDED_Y),
        (1., 1.)
    );
    // 4 × 6 holes on a 6 × 8 pitch: the last hole ends at 23 in both axes.
    let last_x = punchcard::FOLDED_X + 3. * punchcard::FOLDED_PITCH_X;
    let last_y = punchcard::FOLDED_Y + 2. * punchcard::FOLDED_PITCH_Y;
    assert_eq!(
        frame.point(
            last_x + punchcard::FOLDED_HOLE_WIDTH,
            last_y + punchcard::FOLDED_HOLE_HEIGHT
        ),
        (23., 23.)
    );
    assert_eq!(
        (punchcard::FOLDED_PITCH_X, punchcard::FOLDED_PITCH_Y),
        (6., 8.)
    );
    assert_eq!(
        (punchcard::FOLDED_HOLE_WIDTH, punchcard::FOLDED_HOLE_HEIGHT),
        (4., 6.)
    );
    // Fixture 01's word 0x842 punches (0, 0), (1, 1) and (2, 2).
    let folded = punchcard::folded(2);
    assert_eq!(punchcard::word_of(&folded), 0x842);
    assert_eq!(
        columns(
            &{
                let mut cells = [[false; punchcard::ROWS]; punchcard::COLUMNS];
                for (column, rows) in folded.into_iter().enumerate() {
                    cells[column] = rows;
                }
                cells
            },
            4
        ),
        vec!["#..", ".#.", "..#", "..."]
    );
}

#[test]
fn every_folded_word_is_the_full_cards_leading_holes() {
    for index in 0..20u8 {
        let folded = punchcard::folded(index);
        assert_eq!(
            punchcard::word_of(&folded),
            punchcard::PUNCHES[usize::from(index)],
            "E={index}"
        );
        let full = punchcard::matrix(index, 0);
        for column in 0..punchcard::WORD_COLUMNS {
            assert_eq!(full[column], folded[column], "E={index} column {column}");
        }
    }
    // The twenty fixtures' folds compare against their own full cards' leading
    // holes for the assigned E and D.
    let treatment = Treatment::new(7).unwrap();
    for (row, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(row));
        let folded = punchcard::folded(inputs.index);
        let full = punchcard::matrix(inputs.index, inputs.detail);
        for column in 0..punchcard::WORD_COLUMNS {
            assert_eq!(full[column], folded[column], "row {:02}", row + 1);
        }
    }
}

#[test]
fn the_punch_table_pins_the_twenty_words_from_page_thirteen() {
    const TABLE: [u16; 20] = [
        0xEEE, 0x299, 0x842, 0x6F6, 0xC63, 0x888, 0x3C3, 0x99F, 0x666, 0xAB5, 0x4E4, 0xFF0, 0x939,
        0x50A, 0x7E1, 0x0FF, 0xF0F, 0xA69, 0x15F, 0xD27,
    ];
    assert_eq!(punchcard::PUNCHES, TABLE);
    let unique: std::collections::BTreeSet<u16> = TABLE.into_iter().collect();
    assert_eq!(unique.len(), 20);
    for (index, word) in TABLE.into_iter().enumerate() {
        assert_eq!(punchcard::punched_word(index as u8), word);
    }
    // 0x842 = 1000 0100 0010: bits 11, 6 and 1, at (0,0), (1,1) and (2,2).
    let word = 0x842;
    let mut set = Vec::new();
    for x in 0..punchcard::WORD_COLUMNS {
        for y in 0..punchcard::ROWS {
            if punchcard::punched(word, x, y) {
                set.push((x, y));
            }
        }
    }
    assert_eq!(set, vec![(0, 0), (1, 1), (2, 2)]);
    assert!(!punchcard::punched(word, 4, 0));
    assert!(!punchcard::punched(word, 0, 3));
    // Past the table the first word is read, as the other treatments do.
    assert_eq!(punchcard::clamped_index(20), 0);
    assert_eq!(punchcard::punched_word(20), TABLE[0]);
}

#[test]
fn the_remaining_columns_come_from_d_in_column_major_order() {
    // Fixture 01: the first four columns are E = 2's word, and the first 123
    // Park-Miller samples from D = 2695809351 fill columns 4 through 44 in
    // column-major order, punching when a sample exceeds 0.72.
    let cells = punchcard::matrix(2, 2_695_809_351);
    assert_eq!(
        columns(&cells, 10),
        vec![
            "#..", ".#.", "..#", "...", "...", "..#", ".##", "..#", ".#.", "...",
        ]
    );
    assert_eq!(
        columns(&cells, 45)[40..45],
        ["...", "...", "...", "...", "..."]
    );
    let total: usize = cells.iter().flatten().filter(|&&set| set).count();
    assert_eq!(total, 36);
    // Column-major order: column 4 takes the first three samples
    // (.399, .286, .239, all under 0.72), column 5 the next three
    // (.476, .522, .991, punching only the bottom row), and column 6 the next
    // three (.305, .798, .955, punching rows 1 and 2).
    assert_eq!(columns(&cells, 7)[4..7], ["...", "..#", ".##"]);
    // The word's columns do not read D: another detail leaves them alone.
    let other = punchcard::matrix(2, 42);
    for column in 0..punchcard::WORD_COLUMNS {
        assert_eq!(cells[column], other[column]);
    }
    assert_ne!(cells[4..], other[4..]);
    // The matrix is a pure function of E and D.
    assert_eq!(cells, punchcard::matrix(2, 2_695_809_351));
    assert_ne!(
        punchcard::matrix(2, 2_695_809_351),
        punchcard::matrix(3, 2_695_809_351)
    );
}

#[test]
fn the_read_head_sweeps_over_five_seconds_and_never_inverts_a_column() {
    assert_eq!(punchcard::SWEEP_SECONDS, 5.);
    assert_eq!(punchcard::HEAD_STEPS, 44);
    assert_eq!(punchcard::phase_at(0.), 0.);
    assert!((punchcard::phase_at(1.) - 0.2).abs() < 1e-6);
    assert!((punchcard::phase_at(5.)).abs() < 1e-6);
    assert!((punchcard::phase_at(1.25) - 0.25).abs() < 1e-6);
    assert!((0. ..1.).contains(&punchcard::phase_at(1000.)));
    assert_eq!(punchcard::head_x(0.), 9.);
    assert_eq!(punchcard::head_x(0.25), 97.);
    assert_eq!(punchcard::head_x(0.5), 185.);
    assert_eq!(punchcard::head_x(0.9999), 353.);
    assert_eq!(punchcard::head_x(1.), 9.);
    // Every one of the 44 positions is reachable and monotone across the run.
    let mut previous = 0.;
    for step in 0..punchcard::HEAD_STEPS {
        let phase = (step as f32 + 0.5) / punchcard::HEAD_STEPS as f32;
        assert_eq!(punchcard::head_step(phase), step);
        let x = punchcard::head_x(phase);
        assert!(x >= previous, "step {step}");
        assert_eq!(
            x,
            punchcard::READER_LEFT + step as f32 * punchcard::HOLE_PITCH_X
        );
        previous = x;
    }
    // The head is a translucent overlay narrower than the 8-unit column pitch:
    // the word is immutable and no column is ever inverted.
    assert_eq!(punchcard::HEAD_ALPHA, 0x9f);
    const {
        assert!(punchcard::HEAD_ALPHA < 0xff);
        assert!(punchcard::READER_WIDTH < punchcard::HOLE_PITCH_X);
    }
    // A plate that may not move stands at phase zero over the first column.
    assert_eq!(punchcard::phase(false), 0.);
    assert_eq!(punchcard::head_x(punchcard::phase(false)), 9.);
    let running = punchcard::phase(true);
    assert!((0. ..1.).contains(&running), "{running}");
}

#[test]
fn the_punchcard_placements_pin_the_card_the_lead_and_the_hole_patch() {
    let identity = punchcard_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 380.);
    assert_eq!(expanded.rect.height(), 104.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The words have 240 px beside the 19 px lead and the 121 px host-code
    // cell.
    assert!(
        (expanded.rect.width() - punchcard::TEXT_LEAD - punchcard::TEXT_TRAIL - 240.).abs() < 0.05
    );
    // The mask is the card's own canvas.
    assert_eq!(expanded.mask, punchcard::card_box(expanded.rect));
    assert_eq!(expanded.mask, expanded.rect);
    // The folded tab keeps the 26 px hole patch at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, punchcard::tab_box(tab.rect, punchcard::TAB));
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
fn punchcard_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = punchcard_identity("Sidebar rewrite");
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
fn the_punchcard_host_code_is_the_hosts_first_three_letters_uppercased() {
    assert_eq!(punchcard::host_code("tinyboi"), "TIN");
    assert_eq!(punchcard::host_code("local"), "LOC");
    assert_eq!(punchcard::host_code("ab"), "AB");
    assert_eq!(punchcard::host_code(""), "");
    // The code is the host's word, not the suffix code allocated to an alike
    // label: a rename of the headline leaves it as the host's letters.
    let identity = punchcard_identity("Sidebar rewrite");
    assert_eq!(identity.label.host, "tinyboi");
    assert_eq!(punchcard::host_code(&identity.label.host), "TIN");
}

#[test]
fn the_host_code_stays_inside_its_cell_at_two_hundred_percent_text() {
    let cell = 2. * (punchcard::CODE_CENTER_X - punchcard::RULE_X);
    let base = punchcard::host_code_size(14., 380.);
    assert!((base - 14. * punchcard::HOST_CODE_SCALE).abs() < 0.01);
    let big = punchcard::host_code_size(28., 380.);
    assert!(big < 28. * punchcard::HOST_CODE_SCALE, "{big}");
    assert!(big <= cell / 2., "{big} in {cell}");
    // Three letters at the widest mono advance (2/3 of the size) fit the cell.
    assert!(3. * (big * 2. / 3.) <= cell);
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_punchcards() {
    let treatment = Treatment::new(7).unwrap();
    let theme = Theme::builtin("Default").expect("the default theme");
    let mut shapes = std::collections::BTreeSet::new();
    let mut words = std::collections::BTreeSet::new();
    let mut cards = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        shapes.insert((inputs.form, inputs.cut));
        words.insert(punchcard::punched_word(inputs.index));
        let cells = punchcard::matrix(inputs.index, inputs.detail);
        let signature: Vec<u8> = cells.iter().flatten().map(|&set| u8::from(set)).collect();
        cards.insert(signature);
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            punchcard::deep(reading),
            punchcard::with_alpha(reading.mark, punchcard::HEAD_ALPHA),
        ));
    }
    assert_eq!(shapes.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(words.len(), 20, "the fixtures repeat a punch word");
    assert_eq!(cards.len(), 20, "the fixtures repeat a card");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_punchcard() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let punched = callsign.at_treatment(Treatment::new(7).unwrap());
    assert_eq!(punched.owner, callsign.owner);
    assert_eq!(punched.slot, callsign.slot);
    assert_eq!(punched.suffix, callsign.suffix);
    assert_eq!(punched.label, callsign.label);
    assert_eq!(punched.art.treatment, Treatment::new(7).unwrap());
    let inputs = punched.art.inputs.expect("the fixture holds a slot");
    assert_eq!((inputs.form, inputs.cut, inputs.index), (2, 0, 2));
    assert_eq!(punched.art.hash, callsign.art.hash);
}

#[test]
fn punchcard_colours_hold_their_contrast_in_every_mode_on_both_themes() {
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    assert_ne!(
        crate::caption::dark(&themes[0]),
        crate::caption::dark(&themes[1]),
        "one dark theme and one light one"
    );
    for theme in &themes {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let tints: &[Tint] = match mode {
                ColorMode::Tinted => &[
                    Tint::Theme,
                    Tint::Custom(0x000000),
                    Tint::Custom(0xffffff),
                    Tint::Custom(0x4544EE),
                ],
                _ => &[Tint::Theme],
            };
            for tint in tints {
                for dye in 0..20u8 {
                    let reading = reading_of(dye, mode, *tint, theme);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    assert!(
                        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
                        "{label}: text on the card"
                    );
                    assert!(
                        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
                        "{label}: muted text on the card"
                    );
                    assert!(
                        ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the dye on the card"
                    );
                    assert!(
                        ratio(punchcard::deep(reading), reading.ground)
                            >= palette::GRAPHIC_CONTRAST,
                        "{label}: the holes and rules on the card"
                    );
                    // A pale card over a dark page cannot take one pole that
                    // clears both sides; the edge inks on the card's own stock
                    // while the pale fill carries the page boundary.
                    assert!(
                        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the card's edge on its stock"
                    );
                    assert!(
                        ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the card's edge on the page (edge {:06x} bg {:06x} ground {:06x}, ratios {:.2}/{:.2})",
                        reading.edge,
                        theme.background,
                        reading.ground,
                        ratio(reading.edge, theme.background),
                        ratio(reading.edge, reading.ground)
                    );
                    // The card stands on a light stock in both themes, even
                    // dark ones.
                    assert!(
                        luminance(reading.ground) > 0.5,
                        "{label}: the card on {:.2} luminance",
                        luminance(reading.ground)
                    );
                    if mode == ColorMode::Monochrome {
                        for colour in [
                            reading.ground,
                            reading.stock,
                            reading.mark,
                            reading.edge,
                            punchcard::deep(reading),
                        ] {
                            assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_punchcard_on_the_warm_stock() {
    let config = crate::config::Config::default();
    let placement = placed(&punchcard_identity("Sidebar rewrite"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
    // The warm stock before AX-02 is the Atlas's `#f3e9cc` with 16% dye in
    // Full colour, and the mapped dye mixed 86% to white in Mono and Tinted.
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let field = Field::Pale;
        let theme = Theme::builtin("Default").expect("the default theme");
        let wash =
            Wash::of(dye, mode, field, Tint::Theme, theme.primary()).expect("the fixture dye");
        let stocked = punchcard::stock(wash, mode);
        let expected = match mode {
            ColorMode::Full => {
                palette::blend(punchcard::WARM_STOCK, wash.mark, punchcard::STOCK_SHARE)
            }
            ColorMode::Monochrome | ColorMode::Tinted => {
                palette::blend(wash.mark, 0xffffff, punchcard::MODE_STOCK_SHARE)
            }
        };
        assert_eq!(stocked.ground, expected, "{mode:?}");
    }
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).expect(name);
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
                reading_of(dye, mode, Tint::Theme, &theme),
                "{name} {mode:?}: the production reading is the warm stock"
            );
            assert!(
                ratio(punchcard::deep(reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the holes read on the stock"
            );
        }
        // With no accepted slot the plate keeps the theme's fallback surface
        // and its words still read.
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
fn an_empty_workspace_keeps_the_punchcard_plate_and_words_with_no_holes() {
    let treatment = Treatment::new(7).unwrap();
    let mut identity = punchcard_identity("Sidebar rewrite");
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
    assert_eq!(placed.rect.width(), 380.);
    assert_eq!(placed.rect.height(), 104.);
    // The card is still measured; only its holes and read head go.
    assert_eq!(placed.mask, punchcard::card_box(placed.rect));
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(7).unwrap();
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
    assert_eq!(placed.rect.width(), 380.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn punchcard_grows_its_plate_at_two_hundred_percent_text() {
    let identity = punchcard_identity("Sidebar rewrite");
    let big = TEXT_SIZE * 2.;
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let placement = place(&identity, &inputs).expect("the grown card still fits");
    let content = measure::body_height(big * punchcard::PROJECT_SCALE)
        + measure::body_height(big)
        + punchcard::EXPANDED.gap;
    let expected = content + 2. * punchcard::V_PAD + punchcard::matrix_height(380.);
    assert!(expected > punchcard::EXPANDED.height);
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), punchcard::EXPANDED.width);
    // The card's canvas follows the grown card, and the title area grows while
    // the matrix keeps its own scale along the bottom. The grown title area is
    // at least as tall as the words it centres.
    assert_eq!(placement.mask, punchcard::card_box(placement.rect));
    assert_eq!(placement.mask.height(), placement.rect.height());
    let grown_title = punchcard::title_height(placement.rect.width(), placement.rect.height());
    assert!(
        grown_title >= content,
        "the title area {grown_title} must hold the words {content}"
    );
    assert!(
        grown_title > punchcard::title_height(380., 104.) + 20.,
        "{grown_title}"
    );
    // The tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > punchcard::TAB.height);
}

#[test]
fn the_corner_band_covers_the_punchcard_card() {
    let style = Style::Punchcard;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        punchcard::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), punchcard::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), punchcard::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - punchcard::EXPANDED.width,
        0.,
        punchcard::EXPANDED.width,
        punchcard::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The cut corner stays inside the band.
    assert!(anchored.left + punchcard::CORNER_CUT >= band.left && anchored.bottom <= band.bottom);
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the cut corner meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > punchcard::EXPANDED.height,
        "the card grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_punchcard_art_stays_on_the_physical_left_under_rtl() {
    let identity = punchcard_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The card's canvas is the whole plate and its hole patch leads from the
    // physical left in both directions.
    assert_eq!(ltr.mask.left, ltr.rect.left);
    assert_eq!(rtl.mask.left, rtl.rect.left);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + punchcard::TAB.inset);
}

#[test]
fn punchcard_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(7).unwrap();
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
    // Removing the neighbour leaves the survivor's card untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
}
