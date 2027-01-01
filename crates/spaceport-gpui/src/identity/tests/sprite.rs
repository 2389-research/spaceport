// ABOUTME: Pins Sprite (PRD §29): the stepped chassis, the creature table and the bitmap project font.
// ABOUTME: Headless: the placements are the measure step's, so the pins need no window.
use super::*;

use crate::identity::sprite;
use display::{Density, Role, Style};
use fixtures::{FIRST, commit};
use measure::{Inputs, Rect, place, visible_text};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::contrast::ratio;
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

/// The Sprite identity of fixture row 01 at treatment 04.
fn sprite_identity() -> state::Commit {
    commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(sprite::TREATMENT).unwrap())
}

/// The reading the deep field gives fixture 01's dye in one colour mode.
fn deep(dye: u8, mode: ColorMode, theme: &Theme) -> Reading {
    let wash = Wash::of(dye, mode, Field::Deep, Tint::Theme, theme.primary());
    Reading::of(wash, Field::Deep, theme)
}

/// The distinct cell signatures a fixture's creature makes at rest.
fn signature(form: u8, cut: u8) -> Vec<(u8, u8, sprite::CellInk)> {
    sprite::cells(form, cut, 0., false, true)
        .into_iter()
        .map(|cell| (cell.x, cell.y, cell.ink))
        .collect()
}

#[test]
fn the_sprite_sheet_fixture_is_row_one_at_treatment_four() {
    let fixture = &fixtures::FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(fixture.hash, 2_563_757_760);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 04 prints P = 13420, so R = 0 reads F = 1, C = 0, E = 1 and
    // D = 4100921467.
    let treatment = Treatment::new(4).unwrap();
    assert_eq!(permutation::permutation(treatment), [1, 3, 4, 2, 0]);
    let inputs = permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 4_100_921_467,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
}

#[test]
fn the_sprite_expanded_geometry_pins_the_chassis_and_the_art_box() {
    let expanded = sprite::EXPANDED;
    assert_eq!(expanded.width, 368.);
    assert_eq!(expanded.height, 103.);
    assert_eq!(expanded.narrowest, 368.);
    assert_eq!(expanded.widest, 368.);
    assert_eq!(sprite::ART_LEFT, 12.);
    assert_eq!(sprite::ART_TOP, 10.);
    assert_eq!(sprite::GRID, 21);
    assert_eq!(sprite::CELL, 4.);
    assert_eq!(sprite::ART, 84.);
    assert_eq!(Style::Sprite.lead(), 100.);
    assert_eq!(Style::Sprite.trail(), 12.);
    assert_eq!(Style::Sprite.pad(), 12.);
    assert_eq!(Style::Sprite.project_size(TEXT_SIZE), 18.);
    assert_eq!(Style::Sprite.stub(), 0.);

    let rect = Rect::new(10., 20., 368., 103.);
    assert_eq!(sprite::art_box(rect), Rect::new(22., 30., 84., 84.));

    // The Atlas's stepped chassis: 10 px cuts with 5 px steps at each corner.
    assert_eq!(
        sprite::chassis_points(368., 103.),
        vec![
            (0., 10.),
            (5., 10.),
            (5., 5.),
            (10., 5.),
            (10., 0.),
            (368., 0.),
            (368., 93.),
            (363., 93.),
            (363., 98.),
            (358., 98.),
            (358., 103.),
            (0., 103.),
        ]
    );
}

#[test]
fn the_sprite_tab_geometry_pins_the_square_folded_tab_and_its_orb_box() {
    let tab = sprite::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!(tab.narrowest, 112.);
    assert_eq!(tab.widest, 240.);
    assert_eq!(tab.mark, 22.);
    assert_eq!(tab.inset, 8.);
    assert_eq!(tab.gap, 7.);
    assert_eq!(tab.corners_left, 0.);
    assert_eq!(tab.corners_right, 0.);
    assert_eq!(tab.corners_bottom_right, 0.);
    let tab_box = sprite::tab_art_box(Rect::new(100., 40., 148., 32.), tab);
    assert_eq!(tab_box, Rect::new(108., 45., 22., 22.));
}

#[test]
fn the_sheet_tables_have_the_heads_and_suits_the_sheet_names() {
    assert_eq!(sprite::HEADS.len(), 5);
    for head in &sprite::HEADS {
        assert_eq!(head.len(), sprite::HEAD_ROWS);
        for row in head {
            assert_eq!(row.chars().count(), 10);
            assert!(row.chars().all(|ch| matches!(ch, ' ' | '.' | '#' | '+')));
        }
    }
    assert_eq!(sprite::SUITS.len(), 4);
    for suit in &sprite::SUITS {
        assert_eq!(suit.len(), sprite::SUIT_ROWS);
        for row in suit {
            assert_eq!(row.chars().count(), 10);
            assert!(row.chars().all(|ch| matches!(ch, ' ' | '.' | '#' | '+')));
        }
    }
    // The four suits are distinct from one another.
    let signatures: Vec<String> = sprite::SUITS.iter().map(|suit| suit.join("/")).collect();
    let unique: std::collections::BTreeSet<_> = signatures.iter().collect();
    assert_eq!(unique.len(), 4);
    // The five heads are distinct.
    let heads: Vec<String> = sprite::HEADS.iter().map(|head| head.join("/")).collect();
    let unique: std::collections::BTreeSet<_> = heads.iter().collect();
    assert_eq!(unique.len(), 5);
}

#[test]
fn the_sheet_style_table_maps_treatments_to_drawing() {
    // Treatment 04 is Sprite; the published drawings are Waybill, Orrery, Silk,
    // Pennant, Punchcard, Relief, Departures, Waterfall, Ex Libris, Gridline,
    // Truss, Rose Window, Cassette, Primary, Afterimage, Interchange, Flyback,
    // Contact Sheet and Patchbay, and everything else keeps Callsign.
    assert_eq!(Style::of(Treatment::new(4).unwrap()), Style::Sprite);
    assert_eq!(Style::of(Treatment::new(2).unwrap()), Style::Waybill);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
    assert_eq!(Style::of(Treatment::new(3).unwrap()), Style::Orrery);
    assert_eq!(Style::of(Treatment::new(5).unwrap()), Style::Silk);
    assert_eq!(Style::of(Treatment::new(6).unwrap()), Style::Pennant);
    assert_eq!(Style::of(Treatment::new(7).unwrap()), Style::Punchcard);
    assert_eq!(Style::of(Treatment::new(8).unwrap()), Style::Relief);
    assert_eq!(Style::of(Treatment::new(9).unwrap()), Style::Departures);
    assert_eq!(Style::of(Treatment::new(10).unwrap()), Style::Waterfall);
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
}

#[test]
fn the_fixture_creature_pins_the_head_the_suit_and_the_mirror() {
    let cells = sprite::cells(1, 0, 0., false, false);
    // Every cell is inside the 21 × 21 grid and the creature is mirrored about
    // column 10: every cell at x has its partner at 20 - x with the same ink
    // (the eyes themselves are symmetric: columns 7/8 and 12/13).
    let mut mirror = std::collections::BTreeMap::new();
    for cell in &cells {
        assert!(cell.x < sprite::GRID && cell.y < sprite::GRID);
        let partner = cells
            .iter()
            .find(|other| other.x == 20 - cell.x && other.y == cell.y)
            .unwrap_or_else(|| panic!("no mirrored cell for {cell:?}"));
        assert_eq!(partner.ink, cell.ink, "mirror ink at {cell:?}");
        mirror.insert((cell.x, cell.y), cell.ink);
    }
    // Fixture 01, F = 1, C = 0: the ears at the top and left of the selected
    // half-head, the three row eyes and the dyed lower rows from row 15.
    assert_eq!(
        mirror.get(&(2, 0)),
        Some(&sprite::CellInk::Body),
        "head 1's first ear"
    );
    assert_eq!(mirror.get(&(18, 0)), Some(&sprite::CellInk::Body));
    for column in [7, 8, 12, 13] {
        for row in [9, 10, 11] {
            assert_eq!(
                mirror.get(&(column, row)),
                Some(&sprite::CellInk::Highlight),
                "the open eye at ({column}, {row})"
            );
        }
    }
    // The standard suit's first row (`  ##......`) sits at row 9 and is
    // narrower than the head; the dye takes over at row 15.
    assert_eq!(mirror.get(&(2, 9)), Some(&sprite::CellInk::Body));
    assert_eq!(mirror.get(&(4, 9)), None);
    assert_eq!(mirror.get(&(4, 16)), Some(&sprite::CellInk::Dye));
    // The third spark sits outside the creature at (18, 15), drawn in the
    // body ink; its cross twinkle is at rest at t = 0, so the cell beside it
    // at (19, 15) stays empty. Sparks are not mirrored.
    let sparks = sprite::cells(1, 0, 0., false, true);
    let spark = |x: u8, y: u8| {
        sparks
            .iter()
            .find(|cell| cell.x == x && cell.y == y)
            .map(|cell| cell.ink)
    };
    assert_eq!(spark(18, 15), Some(sprite::CellInk::Body));
    assert_eq!(spark(19, 15), None);
}

#[test]
fn the_folded_tab_keeps_the_silhouette_without_sparks_or_motion() {
    let expanded = sprite::cells(1, 0, 0., false, true);
    let tab = sprite::cells(1, 0, 0., false, false);
    // The tab drops the decorative sparks entirely: the spark-only cell at
    // (18, 15) and its twinkle arms are drawn on the expanded plate and never
    // on the tab, while the creature's own cells stay.
    let at = |cells: &[sprite::Cell], x: u8, y: u8| {
        cells
            .iter()
            .find(|cell| cell.x == x && cell.y == y)
            .map(|cell| cell.ink)
    };
    assert_eq!(at(&expanded, 18, 15), Some(sprite::CellInk::Body));
    assert_eq!(at(&tab, 18, 15), None);
    assert_eq!(at(&tab, 19, 15), None);
    assert_eq!(at(&expanded, 2, 0), at(&tab, 2, 0));
    assert_eq!(at(&tab, 2, 9), Some(sprite::CellInk::Body));
    // The folded tab ignores the motion clock: it is the same at any time, and
    // the eyes stay open three rows high.
    for seconds in [0., 0.8, 3.7] {
        assert_eq!(sprite::cells(1, 0, seconds, false, false), tab);
    }
    let eye_rows: Vec<_> = tab
        .iter()
        .filter(|cell| cell.x == 7 && cell.y >= 9 && cell.ink == sprite::CellInk::Highlight)
        .map(|cell| cell.y)
        .collect();
    assert_eq!(eye_rows, vec![9, 10, 11]);
}

#[test]
fn the_creature_bobs_by_a_cell_and_blinks_for_180_ms_every_3_8_s() {
    let bob = |seconds: f32| sprite::BOB * (sprite::BOB_RATE * seconds).sin();
    let rest = sprite::cells(1, 0, 0., true, true);
    let open: Vec<_> = rest
        .iter()
        .filter(|cell| cell.y == 9 && (cell.x == 7 || cell.x == 8))
        .collect();
    assert_eq!(open.len(), 2, "eyes open at rest");

    // At 3.7 s the eyes are closed: one row at y = 10 for each eye column.
    let blink = sprite::cells(1, 0, 3.7, true, true);
    let closed: Vec<_> = blink
        .iter()
        .filter(|cell| cell.x == 7 && cell.y < 15 && cell.ink == sprite::CellInk::Highlight)
        .map(|cell| cell.y)
        .collect();
    let closed_row = (10_i32 + (bob(3.7) + 0.5).floor() as i32) as u8;
    assert_eq!(closed, vec![closed_row]);
    // At 3.5 s they are still open; at 0.5 s too. The eyes ride the bob.
    for seconds in [0., 0.5, 3.5] {
        let shift = (bob(seconds) + 0.5).floor() as i32;
        let expected: Vec<u8> = [9_i32, 10, 11]
            .iter()
            .map(|row| (row + shift) as u8)
            .collect();
        let cells = sprite::cells(1, 0, seconds, true, true);
        let eye_rows: Vec<_> = cells
            .iter()
            .filter(|cell| cell.x == 7 && cell.y < 15 && cell.ink == sprite::CellInk::Highlight)
            .map(|cell| cell.y)
            .collect();
        assert_eq!(eye_rows, expected, "open at {seconds}");
    }
    // The bob rounds `.76 · sin 3t` to whole cells: at pi/6 (sin 3t = 1) it
    // moves down one cell; at pi/2 (sin 3t = -1) it moves up one cell, so a
    // top-row cell leaves the grid.
    let level = sprite::cells(1, 0, 0., true, false);
    let row_of = |cells: &[sprite::Cell], x: u8, y: u8| {
        cells
            .iter()
            .find(|cell| cell.x == x && cell.y == y)
            .map(|cell| cell.y)
    };
    assert!(row_of(&level, 2, 0).is_some());
    let down = sprite::cells(1, 0, std::f32::consts::FRAC_PI_6, true, false);
    assert_eq!(row_of(&down, 2, 0), None);
    assert!(down.iter().any(|cell| cell.x == 2 && cell.y == 1));
    let up = sprite::cells(1, 0, std::f32::consts::PI / 2., true, false);
    assert!(up.iter().all(|cell| cell.y < sprite::GRID));
    // Frozen, the creature stands level with eyes open at any time.
    let frozen = sprite::cells(1, 0, 3.7, false, true);
    let eye_rows: Vec<_> = frozen
        .iter()
        .filter(|cell| cell.x == 7 && cell.y >= 9 && cell.ink == sprite::CellInk::Highlight)
        .map(|cell| cell.y)
        .collect();
    assert_eq!(eye_rows, vec![9, 10, 11]);

    // The clock helper freezes where motion may not run.
    assert_eq!(sprite::elapsed(false), 0.);
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_sprties() {
    let treatment = Treatment::new(sprite::TREATMENT).unwrap();
    let mut forms = std::collections::BTreeSet::new();
    let mut drawings = std::collections::BTreeSet::new();
    for (index, fixture) in fixtures::FIXTURES.iter().enumerate() {
        let inputs =
            permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(index));
        forms.insert((inputs.form, inputs.cut));
        drawings.insert(format!("{:?}", signature(inputs.form, inputs.cut)));
        // The art reads F and C only; D is still the fixture's own hash.
        assert_eq!(
            inputs.detail,
            hash::detail_seed(fixtures::SCOPE, fixture.id, 4)
        );
    }
    assert_eq!(forms.len(), 20, "the five heads × four suits");
    assert_eq!(drawings.len(), 20, "twenty distinct shapes at rest");
}

#[test]
fn the_bitmap_project_font_carries_only_the_atlas_glyphs() {
    assert_eq!(sprite::GLYPHS.len(), 15);
    let letters: String = sprite::GLYPHS.iter().map(|(ch, _)| *ch).collect();
    assert_eq!(letters, "AGENT-UBSPCORIF");
    for (character, rows) in sprite::GLYPHS {
        assert_eq!(rows.len(), sprite::GLYPH_ROWS);
        // Every row is five bits wide (bits 4 through 0).
        assert!(rows.iter().all(|row| row & 0xe0 == 0), "{character}");
        assert!(
            rows.iter().any(|row| *row != 0),
            "{character}: draws something"
        );
    }
    // A sparse row's bits are the first row of A: column 1, 2 and 3.
    assert_eq!(sprite::glyph('A').unwrap()[0], 0x0e);
}

#[test]
fn the_bitmap_project_font_supports_whole_runs_and_measures_cells() {
    // Lower case maps to the same glyph; anything else is unsupported.
    assert_eq!(sprite::glyph('g'), sprite::glyph('G'));
    assert_eq!(sprite::glyph('W'), None);
    assert_eq!(sprite::glyph(' '), None);
    assert_eq!(sprite::glyph('é'), None);
    // Whole-run shaping: a name made only of the table's characters is bitmap;
    // any other character sends the whole run to native shaping.
    assert!(sprite::bitmap_supports("agent-tubes"));
    assert!(sprite::bitmap_supports("SPACEPORT"));
    assert!(!sprite::bitmap_supports("agent tubes"));
    assert!(!sprite::bitmap_supports("Sidebar rewrite"));
    assert!(!sprite::bitmap_supports(""));
    assert_eq!(sprite::bitmap_width("agent-tubes", 18.), Some(65. * 3.));
    assert_eq!(sprite::bitmap_width("Sidebar rewrite", 18.), None);
    assert_eq!(sprite::bitmap_unit(18.), 3.);
    assert_eq!(sprite::bitmap_height(18.), 21.);
    assert_eq!(sprite::bitmap_height(24.), 21.);
    assert_eq!(sprite::bitmap_height(36.), 35.);
    // A tiny size still draws a 1 px cell per bitmap pixel.
    assert_eq!(sprite::bitmap_unit(2.), 1.);
    assert_eq!(sprite::bitmap_height(2.), 7.);
}

#[test]
fn the_project_line_measures_its_bitmap_and_elides_a_native_fallback() {
    // A name the bitmap carries takes its measured cell width in the room the
    // 368 px plate leaves (368 - 100 - 12 = 256).
    let identity = sprite_identity();
    let placement = placed(&identity, Density::Expanded);
    assert_eq!(placement.display.project.as_deref(), Some("agent-tubes"));
    assert_eq!(placement.rect.width(), 368.);

    // A name with an unsupported character keeps native shaping; at 12 px the
    // native 0.6 × 18 advance measures each character at 10.8 px.
    let native = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(sprite::TREATMENT).unwrap());
    let placement = placed(&native, Density::Expanded);
    let project = placement.display.project.as_deref().unwrap_or("");
    assert!(project.starts_with("Sidebar"), "{project}");
    assert!(project.chars().count() <= "Sidebar rewrite".chars().count());

    // A bitmap title too long for the 256 px room elides with the middle mark;
    // the mark is not in the bitmap table, so the elided run shapes natively.
    let long = commit(
        FIRST,
        "agent-tubes-agent-tubes-agent-tubes",
        "tinyboi",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(sprite::TREATMENT).unwrap());
    let placement = placed(&long, Density::Expanded);
    let project = placement.display.project.as_deref().unwrap_or("");
    assert!(project.contains(spaceport_truncate::ELLIPSIS), "{project}");
    assert_eq!(sprite::bitmap_width(project, 18.), None);
    assert!(visible_text(&placement).contains("agent"));
}

#[test]
fn the_measure_step_puts_sprite_on_its_plate_and_in_its_art_box() {
    let identity = sprite_identity();
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 368.);
    assert_eq!(expanded.rect.height(), 103.);
    assert_eq!(expanded.mask.width(), 84.);
    assert_eq!(expanded.mask.height(), 84.);
    assert_eq!(
        expanded.mask,
        Rect::new(expanded.rect.left + 12., expanded.rect.top + 10., 84., 84.)
    );
    assert_eq!(
        expanded
            .display
            .line
            .iter()
            .map(|part| part.role)
            .collect::<Vec<_>>(),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(expanded.display.stub, None);

    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32.);
    assert_eq!(tab.mask, sprite::tab_art_box(tab.rect, sprite::TAB));
    assert_eq!(tab.display.project, None);
    assert_eq!(
        tab.display.line.iter().map(|part| part.role).next(),
        Some(Role::Initials)
    );

    // The art stays on the physical left under a right-to-left interface, and
    // the plate stays at the anchor's right edge.
    let rtl = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let mirrored = place(&identity, &rtl).unwrap_or_else(|| panic!("RTL fits"));
    assert_eq!(mirrored.mask.left, mirrored.rect.left + 12.);
    assert_eq!(mirrored.rect.right, 1200. - 12.);

    // The plate grows at 200% text rather than clipping the bitmap line.
    let doubled = Inputs {
        text_size: 24.,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let grown = place(&identity, &doubled).unwrap_or_else(|| panic!("200% fits"));
    assert!(grown.rect.height() > 103., "{}", grown.rect.height());
    assert!(grown.display.project.is_some());
    assert!(grown.mask.height() == 84.);
}

#[test]
fn an_empty_workspace_keeps_the_sprite_plate_and_its_words() {
    let mut identity = sprite_identity();
    identity.slot = None;
    identity.art = state::Art::of(&identity.owner, None, identity.art.treatment);
    let placement = placed(&identity, Density::Expanded);
    assert_eq!(placement.rect.width(), 368.);
    assert_eq!(placement.mask.width(), 84.);
    assert!(placement.display.commit.art.inputs.is_none());
}

#[test]
fn the_sprite_colours_hold_their_contrast_in_every_mode_on_both_themes() {
    for theme in [
        Theme::default(),
        Theme::builtin("Catppuccin Latte").unwrap(),
    ] {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for dye in [0_u8, 4, 9, 17, 19] {
                let reading = deep(dye, mode, &theme);
                let highlight = sprite::highlight(reading);
                // The body, the dye and the brow/eye highlight answer the
                // graphic contrast floor over the chassis and its stock.
                for (label, colour) in [
                    ("body", sprite::soft(reading)),
                    ("dye", reading.mark),
                    ("highlight", highlight),
                ] {
                    assert!(
                        ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST
                            || ratio(colour, reading.stock) >= palette::GRAPHIC_CONTRAST,
                        "{label} {colour:06x} on dye {dye} {mode:?}"
                    );
                }
                // Text and muted host ink clear the text floor.
                assert!(ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST);
                assert!(ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST);
                if mode == ColorMode::Monochrome {
                    for colour in [reading.ground, reading.stock, reading.mark, reading.edge] {
                        let (red, green, blue) =
                            (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
                        let spread = red.max(green).max(blue) - red.min(green).min(blue);
                        assert!(spread <= 1, "{colour:06x} carries a hue");
                    }
                }
                // The highlight is a lighter soft ink, never darker than it.
                assert!(palette::tone(highlight) >= palette::tone(sprite::soft(reading)));
                assert!(palette::tone(sprite::soft(reading)) >= palette::tone(reading.mark));
            }
        }
    }
}

#[test]
fn a_waybill_or_callsign_identity_is_not_drawn_as_sprite() {
    let callsign = commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ"));
    let placement = placed(&callsign, Density::Expanded);
    assert_eq!(placement.rect.width(), 283.);
    assert_eq!(placement.mask.width(), 49.);

    let waybill = callsign.at_treatment(Treatment::new(2).unwrap());
    let placement = placed(&waybill, Density::Expanded);
    assert_eq!(placement.rect.width(), 376.);
    assert!(placement.display.stub.is_some());
}
