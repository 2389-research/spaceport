//! The Far Reach's group in the gallery: the twenty styles listed in the
//! handoff's own order under their own heading, the names they are listed
//! under, a preview in each tile's 2:1 box, and a click that picks one.

use super::*;

/// The Far Reach is one group holding its twenty studies, listed after the Duty
/// Cycle's seven and before the Night Shift's ten, in the handoff's own order.
#[test]
fn the_far_reach_section_lists_its_twenty_studies() {
    let listed = items("");
    let heading = listed
        .iter()
        .position(|item| matches!(item, Item::Heading(Section::FarReach)))
        .expect("the Far Reach is a heading");
    assert_eq!(section(Ambient::Pelagia), Section::FarReach);
    assert_eq!(section(Ambient::Pennon), Section::FarReach);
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
            Ambient::Pelagia,
            Ambient::Tempest,
            Ambient::Snowpack,
            Ambient::Roost,
            Ambient::Fenlight,
            Ambient::Hotwork,
            Ambient::Brocade,
            Ambient::Grist,
            Ambient::Rinse,
            Ambient::Resonance,
            Ambient::Carillon,
            Ambient::Stacks,
            Ambient::Bunting,
            Ambient::Stillwater,
            Ambient::Concourse,
            Ambient::Regatta,
            Ambient::Buoyancy,
            Ambient::Seine,
            Ambient::Auger,
            Ambient::Pennon,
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
            "Pelagia",
            "Tempest",
            "Snowpack",
            "Roost",
            "Fenlight",
            "Hotwork",
            "Brocade",
            "Grist",
            "Rinse",
            "Resonance",
            "Carillon",
            "Stacks",
            "Bunting",
            "Stillwater",
            "Concourse",
            "Regatta",
            "Buoyancy",
            "Seine",
            "Auger",
            "Pennon",
        ],
        "the handoff's own names"
    );
    // The group sits between two others: its heading and its twenty tiles are
    // a whole run of the list, the Duty Cycle's heading comes before it and
    // the Night Shift's heading follows its last tile.
    let following = Ambient::ALL
        .iter()
        .filter(|style| matches!(section(**style), Section::NightShift | Section::Nearfield))
        .count();
    // Two groups follow, each with its heading and its tiles.
    assert_eq!(heading, listed.len() - tiles.len() - 1 - following - 2);
    assert!(
        listed[..heading]
            .iter()
            .any(|item| matches!(item, Item::Heading(Section::DutyCycle)))
    );
    assert!(matches!(
        listed[heading + tiles.len() + 1],
        Item::Heading(Section::NightShift)
    ));
}

/// The gallery draws the Far Reach's twenty tiles, each with the study's own
/// preview in its 2:1 box, and a click on one picks the style it names.
#[gpui::test]
fn the_far_reach_tiles_draw_their_own_previews(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, items("far reach"), "far reach", 0);
    for style in [
        Ambient::Pelagia,
        Ambient::Tempest,
        Ambient::Snowpack,
        Ambient::Roost,
        Ambient::Fenlight,
        Ambient::Hotwork,
        Ambient::Brocade,
        Ambient::Grist,
        Ambient::Rinse,
        Ambient::Resonance,
        Ambient::Carillon,
        Ambient::Stacks,
        Ambient::Bunting,
        Ambient::Stillwater,
        Ambient::Concourse,
        Ambient::Regatta,
        Ambient::Buoyancy,
        Ambient::Seine,
        Ambient::Auger,
        Ambient::Pennon,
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
    click(cx, "settings-ambient-tile-pelagia");
    assert!(
        matches!(reported(&reports), Some(Report::Pick(Ambient::Pelagia))),
        "{:?}",
        reports.borrow()
    );
}
