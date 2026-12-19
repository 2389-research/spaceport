//! The gallery's groups: every style listed under the heading its own scene
//! names, the Exo Array's four families inside its group, and each family's
//! tiles drawn in the handoff's own picker order.
use super::*;
use core::prelude::v1::test;

/// Every group's heading and every family's caption lead the styles they hold,
/// and every style is one tile in [`Ambient::ALL`] order.
#[test]
fn the_gallery_lists_every_style_under_its_group() {
    let listed = items("");
    let headings: Vec<Section> = listed
        .iter()
        .filter_map(|item| match item {
            Item::Heading(section) => Some(*section),
            _ => None,
        })
        .collect();
    // A group whose styles have not landed yet lists no heading, because the
    // gallery skips a group with no tile in it: the Far Reach's group is listed
    // by the picker slice that gives it styles to draw.
    let with_styles: Vec<Section> = Section::ALL
        .iter()
        .copied()
        .filter(|group| Ambient::ALL.iter().any(|style| section(*style) == *group))
        .collect();
    assert_eq!(headings, with_styles);
    let captions: Vec<Family> = listed
        .iter()
        .filter_map(|item| match item {
            Item::Caption(family) => Some(*family),
            _ => None,
        })
        .collect();
    assert_eq!(captions, Family::ALL.to_vec());
    let styles: Vec<Ambient> = listed
        .iter()
        .filter_map(|item| match item {
            Item::Tile(style) => Some(*style),
            _ => None,
        })
        .collect();
    assert_eq!(styles, Ambient::ALL.to_vec(), "every style, once each");
}

/// A style's group and family come from the scene it draws, and every style is
/// in exactly one of the gallery's groups: the beacon has its own, rather than
/// landing under a fabricated Exo family.
#[test]
fn every_style_has_one_group_and_only_the_exo_array_has_families() {
    assert_eq!(section(Ambient::Off), Section::Off);
    assert_eq!(section(Ambient::Beacon), Section::Fleet);
    assert_eq!(section(Ambient::Garden), Section::Fleet);
    assert_eq!(section(Ambient::Lock), Section::Alien);
    assert_eq!(section(Ambient::Cleavage), Section::Exo);
    assert_eq!(family(Ambient::Beacon), None);
    assert_eq!(family(Ambient::Lock), None);
    // Every group holds the styles whose scene names it. The Far Reach's own
    // styles land with the picker slice that draws them, so its group holds none
    // yet and borrows none from another: a style's group comes from the scene it
    // draws and never from its neighbours in [`Ambient::ALL`].
    for listed in Section::ALL
        .iter()
        .copied()
        .filter(|group| *group != Section::FarReach)
    {
        assert!(
            Ambient::ALL.iter().any(|style| section(*style) == listed),
            "{listed:?} lists no style"
        );
    }
    assert!(
        !Ambient::ALL
            .iter()
            .any(|style| section(*style) == Section::FarReach)
    );
    for style in Ambient::ALL {
        let group = section(*style);
        assert!(Section::ALL.contains(&group), "{style:?}");
        assert_eq!(family(*style).is_some(), group == Section::Exo, "{style:?}");
        if let Some(family) = family(*style) {
            assert!(
                Ambient::ALL
                    .iter()
                    .filter(|other| self::family(**other) == Some(family))
                    .count()
                    == EXO_FAMILY,
                "{style:?} left {family:?} a family of another size"
            );
        }
    }
}

/// The Duty Cycle is one group holding its seven studies, listed after the Exo
/// Array's sixteen and before the Night Shift's ten, in the handoff's own order.
#[test]
fn the_duty_cycle_section_lists_its_seven_studies() {
    let listed = items("");
    let heading = listed
        .iter()
        .position(|item| matches!(item, Item::Heading(Section::DutyCycle)))
        .expect("the Duty Cycle is a heading");
    assert_eq!(section(Ambient::Branchia), Section::DutyCycle);
    assert_eq!(section(Ambient::Assay), Section::DutyCycle);
    let tiles: Vec<Ambient> = listed[heading + 1..]
        .iter()
        .take_while(|item| !matches!(item, Item::Heading(_)))
        .filter_map(|item| match item {
            Item::Tile(style) => Some(*style),
            _ => None,
        })
        .collect();
    assert_eq!(
        tiles,
        vec![
            Ambient::Branchia,
            Ambient::Detent,
            Ambient::Caduceus,
            Ambient::Sounding,
            Ambient::Selvage,
            Ambient::Umbra,
            Ambient::Assay,
        ],
        "the handoff's picker order"
    );
    let names: Vec<String> = tiles
        .iter()
        .map(|style| message(style.message(), &[]))
        .collect();
    assert_eq!(
        names,
        [
            "Branchia", "Detent", "Caduceus", "Sounding", "Selvage", "Umbra", "Assay"
        ],
        "the handoff's own names"
    );
    // The group sits between two others: its heading and its seven tiles are a
    // whole run of the list, the Exo Array's heading comes before it and the
    // Night Shift's follows its last tile.
    let night_shift = Ambient::ALL
        .iter()
        .filter(|style| section(**style) == Section::NightShift)
        .count();
    assert_eq!(heading, listed.len() - tiles.len() - 1 - night_shift - 1);
    assert!(
        listed[..heading]
            .iter()
            .any(|item| matches!(item, Item::Heading(Section::Exo)))
    );
    assert!(matches!(
        listed[heading + tiles.len() + 1],
        Item::Heading(Section::NightShift)
    ));
}

/// The Night Shift is one group holding its ten studies, the last the gallery
/// lists, in the handoff's own picker order.
#[test]
fn the_night_shift_section_lists_its_ten_studies_last() {
    let listed = items("");
    let heading = listed
        .iter()
        .position(|item| matches!(item, Item::Heading(Section::NightShift)))
        .expect("the Night Shift is a heading");
    let tiles: Vec<Ambient> = listed[heading + 1..]
        .iter()
        .filter_map(|item| match item {
            Item::Tile(style) => Some(*style),
            _ => None,
        })
        .collect();
    assert_eq!(
        tiles,
        vec![
            Ambient::Rainfall,
            Ambient::Nightline,
            Ambient::Shoal,
            Ambient::Dunnage,
            Ambient::Landfall,
            Ambient::Muster,
            Ambient::Brood,
            Ambient::Dispatch,
            Ambient::Orchard,
            Ambient::Galley,
        ],
        "the handoff's picker order"
    );
    let names: Vec<String> = tiles
        .iter()
        .map(|style| message(style.message(), &[]))
        .collect();
    assert_eq!(
        names,
        [
            "Rainfall",
            "Nightline",
            "Shoal",
            "Dunnage",
            "Landfall",
            "Muster",
            "Brood",
            "Dispatch",
            "Orchard",
            "Galley",
        ],
        "the handoff's own names"
    );
    // The group is the last one the gallery lists: its heading and its ten tiles
    // are the whole tail of the list.
    assert_eq!(heading, listed.len() - tiles.len() - 1);
}

/// The gallery draws the Night Shift's ten tiles, each with the study's own
/// preview in its 2:1 box, and a click on one picks the style it names.
#[gpui::test]
fn the_night_shift_tiles_draw_their_own_previews(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, items("night shift"), "night shift", 0);
    for style in [
        Ambient::Rainfall,
        Ambient::Nightline,
        Ambient::Shoal,
        Ambient::Dunnage,
        Ambient::Landfall,
        Ambient::Muster,
        Ambient::Brood,
        Ambient::Dispatch,
        Ambient::Orchard,
        Ambient::Galley,
    ] {
        assert!(
            cx.debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}",
                style.as_str()
            )))
            .is_some(),
            "{style:?} is a tile"
        );
        let thumb = cx
            .debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}-thumb",
                style.as_str()
            )))
            .unwrap_or_else(|| panic!("{style:?} has no preview"));
        assert!(
            (thumb.size.height * 2. - thumb.size.width).abs() <= px(1.),
            "{style:?} draws its preview off a 2:1 box: {thumb:?}"
        );
    }
    click(cx, "settings-ambient-tile-orchard");
    assert!(
        matches!(reported(&reports), Some(Report::Pick(Ambient::Orchard))),
        "{:?}",
        reports.borrow()
    );
}

/// The gallery draws the Duty Cycle's seven tiles, each with the study's own
/// preview in its 2:1 box, and a click on one picks the style it names.
#[gpui::test]
fn the_duty_cycle_tiles_draw_their_own_previews(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, items("duty cycle"), "duty cycle", 0);
    for style in [
        Ambient::Branchia,
        Ambient::Detent,
        Ambient::Caduceus,
        Ambient::Sounding,
        Ambient::Selvage,
        Ambient::Umbra,
        Ambient::Assay,
    ] {
        assert!(
            cx.debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}",
                style.as_str()
            )))
            .is_some(),
            "{style:?} is a tile"
        );
        let thumb = cx
            .debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}-thumb",
                style.as_str()
            )))
            .unwrap_or_else(|| panic!("{style:?} has no preview"));
        assert!(
            (thumb.size.height * 2. - thumb.size.width).abs() <= px(1.),
            "{style:?} draws its preview off a 2:1 box: {thumb:?}"
        );
    }
    click(cx, "settings-ambient-tile-umbra");
    assert!(
        matches!(reported(&reports), Some(Report::Pick(Ambient::Umbra))),
        "{:?}",
        reports.borrow()
    );
}
