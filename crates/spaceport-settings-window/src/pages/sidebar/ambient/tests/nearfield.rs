//! The Nearfield's group in the gallery: the ten styles listed in the handoff's
//! own order under their own heading, the names they are listed under, a preview
//! in each tile's 2:1 box, and a click that picks one.

use super::*;

/// The Nearfield's ten styles, in the handoff's own picker order.
const LISTED: [Ambient; 10] = [
    Ambient::Keel,
    Ambient::Sounder,
    Ambient::Cantor,
    Ambient::Flashover,
    Ambient::Transfer,
    Ambient::Chit,
    Ambient::Pinion,
    Ambient::Caldera,
    Ambient::Cascade,
    Ambient::Ward,
];

/// A query for the group's name keeps its ten styles and nothing else, in the
/// order the handoff lists them.
#[test]
fn the_nearfield_s_ten_answer_to_its_name() {
    let listed: Vec<Ambient> = items("nearfield")
        .into_iter()
        .filter_map(|item| match item {
            Item::Tile(style) => Some(style),
            _ => None,
        })
        .collect();
    assert_eq!(listed, LISTED.to_vec(), "the Nearfield's ten");
    assert_eq!(
        listed,
        Ambient::ALL
            .iter()
            .copied()
            .filter(|style| section(*style) == Section::Nearfield)
            .collect::<Vec<_>>(),
        "a style's group is the one its own scene names"
    );
}

/// The Nearfield is one group holding its ten styles, the last the gallery
/// lists, in the handoff's own picker order.
#[test]
fn the_nearfield_section_lists_its_ten_studies_last() {
    let listed = items("");
    let heading = listed
        .iter()
        .position(|item| matches!(item, Item::Heading(Section::Nearfield)))
        .expect("the Nearfield is a heading");
    assert_eq!(section(Ambient::Keel), Section::Nearfield);
    assert_eq!(section(Ambient::Ward), Section::Nearfield);
    let tiles: Vec<Ambient> = listed[heading + 1..]
        .iter()
        .take_while(|item| !matches!(item, Item::Heading(_)))
        .filter_map(|item| match item {
            Item::Tile(style) => Some(*style),
            _ => None,
        })
        .collect();
    assert_eq!(tiles, LISTED.to_vec(), "the handoff's picker order");
    let names: Vec<String> = tiles
        .iter()
        .map(|style| message(style.message(), &[]))
        .collect();
    assert_eq!(
        names,
        [
            "Keel",
            "Sounder",
            "Cantor",
            "Flashover",
            "Transfer",
            "Chit",
            "Pinion",
            "Caldera",
            "Cascade",
            "Ward",
        ],
        "the handoff's own names"
    );
    // The group is the last one the gallery lists: its heading and its ten tiles
    // are the whole tail of the list.
    assert_eq!(heading, listed.len() - tiles.len() - 1);
}

/// The gallery draws the Nearfield's ten tiles, each with the study's own
/// preview in its 2:1 box, and a click on one picks the style it names.
#[gpui::test]
fn the_nearfield_tiles_draw_their_own_previews(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, items("nearfield"), "nearfield", 0);
    for style in LISTED {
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
    click(cx, "settings-ambient-tile-chit");
    assert!(
        matches!(reported(&reports), Some(Report::Pick(Ambient::Chit))),
        "{:?}",
        reports.borrow()
    );
}
