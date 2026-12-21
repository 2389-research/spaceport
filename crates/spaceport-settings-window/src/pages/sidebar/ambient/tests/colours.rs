//! A study's own colours from the gallery: one listed study draws its palette
//! while another draws the theme ink in the same frame, each study's tile
//! carries the disc that lists it, the disc is checked and disabled while the
//! global setting owns the answer, and the tile stays one option with the disc
//! as its sibling rather than its child.

use super::*;

/// One tile draws its palette while another draws the theme ink in the same
/// gallery frame: a study listed in `ambient_colour_studies` paints its own
/// pair while the global `ambient_colours` is `"theme"`, and an unlisted study
/// paints the theme's. The same `Values` the gallery renders with resolves both.
#[gpui::test]
fn one_tile_draws_its_palette_while_another_draws_the_theme(cx: &mut TestAppContext) {
    let dark_theme = Theme::default();
    let light_theme = Theme {
        active: 0xe4e1d8,
        background: 0xf7f6f2,
        foreground: 0x23211d,
        muted: 0x8a847a,
        surface: 0xffffff,
        ..Theme::default()
    };
    for (theme, primary, muted) in [
        (&dark_theme, 0xff795c, 0xffde8d),
        (&light_theme, 0xa02e11, 0x705200),
    ] {
        let look = SettingsLook::new(theme, BASE_UI_SIZE);
        let values = Values {
            current: Ambient::Off,
            colours: AmbientColours::Theme,
            colour_studies: &[Ambient::Strata],
            ornaments: AmbientOrnaments::default(),
            items: &items(""),
            query: "",
            selected: 0,
            tile_width: tile_width(960.),
            gallery_height: gallery_height(900.),
        };
        let strata = values.colours_for(Ambient::Strata);
        let fold = values.colours_for(Ambient::Fold);
        assert_eq!(strata, AmbientColours::Own, "the listed study is its own");
        assert_eq!(fold, AmbientColours::Theme, "the unlisted study is themed");
        let own = preview_ink(look, Ambient::Strata, strata);
        assert_eq!(
            own,
            Ink::for_scene(
                theme,
                scene::study::scene(Ambient::Strata),
                AmbientColours::Own
            ),
            "Strata draws the pair the handoff authored for the panel's side"
        );
        assert_eq!(own.accent, primary, "Strata's own primary");
        assert_eq!(own.star, muted, "Strata's own muted");
        assert_eq!(
            preview_ink(look, Ambient::Fold, fold),
            Ink::of(theme),
            "the unlisted study draws the theme's two inks"
        );
        assert_ne!(own, Ink::of(theme), "the two tiles draw differently");
        assert_eq!(
            preview_ink(look, Ambient::Strata, AmbientColours::Theme),
            Ink::of(theme),
            "the theme's inks are the default"
        );
        // A style with no study keeps the window's own inks either way.
        for style in [
            Ambient::Off,
            Ambient::Beacon,
            Ambient::Garden,
            Ambient::Weather,
        ] {
            assert_eq!(
                preview_ink(look, style, AmbientColours::Own),
                Ink::of(theme),
                "{style:?}"
            );
        }
        // And the gallery renders both tiles in that one frame.
        let (_, cx) = harness_with(
            cx,
            items(""),
            "",
            0,
            theme.clone(),
            AmbientColours::Theme,
            vec![Ambient::Strata],
        );
        assert!(
            cx.debug_bounds("settings-ambient-tile-strata-thumb")
                .is_some()
        );
        assert!(
            cx.debug_bounds("settings-ambient-tile-fold-thumb")
                .is_some()
        );
    }
}

/// A study tile's colour disc reports the toggle that lists or unlists the
/// study, and a click on it does not pick the style under it. A tile with no
/// study has no disc to press.
#[gpui::test]
fn a_study_tile_toggle_reports_the_toggle_and_non_study_tiles_have_none(cx: &mut TestAppContext) {
    let (_reports, cx) = harness(cx, items(""), "", 0);
    for style in [
        Ambient::Off,
        Ambient::Beacon,
        Ambient::Garden,
        Ambient::Weather,
    ] {
        assert!(
            cx.debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}-colours",
                style.as_str()
            )))
            .is_none(),
            "{style:?} has no study palette, so no toggle"
        );
    }
    // The query keeps Strata at the top of the scrolled gallery, where a
    // click lands on it.
    let (reports, cx) = harness(cx, items("strata"), "strata", 0);
    let toggle = cx
        .debug_bounds("settings-ambient-tile-strata-colours")
        .expect("a study tile carries its colour toggle");
    let thumb = cx
        .debug_bounds("settings-ambient-tile-strata-thumb")
        .expect("the tile draws its preview");
    assert!(
        toggle.left() < thumb.center().x && toggle.top() < thumb.center().y,
        "the toggle sits at the top-left of the preview: {toggle:?} over {thumb:?}"
    );
    click(cx, "settings-ambient-tile-strata-colours");
    assert!(
        matches!(
            reported(&reports),
            Some(Report::ToggleColour(Ambient::Strata))
        ),
        "{:?}",
        reports.borrow()
    );
    // A listed study's disc reads pressed; an unlisted one reads unpressed.
    let (_, cx) = harness_with(
        cx,
        items(""),
        "",
        0,
        Theme::default(),
        AmbientColours::Theme,
        vec![Ambient::Strata],
    );
    cx.simulate_accessibility_activation();
    let tree = drawn_tree(cx);
    let listed = node_named(&tree, "Button", "Strata · its own colours");
    assert_eq!(listed["aria"]["toggled"], "True", "{listed}");
    let unlisted = node_named(&tree, "Button", "Fold Engine · its own colours");
    assert_eq!(unlisted["aria"]["toggled"], "False", "{unlisted}");
}

/// While `ambient_colours` is `"own"`, every study is its own anyway: each
/// study's disc is shown pressed and cannot be pressed, and the gallery says
/// why and points at the Scene colours row.
#[gpui::test]
fn the_colour_toggle_is_checked_and_disabled_while_scene_colours_is_own(cx: &mut TestAppContext) {
    let (reports, cx) = harness_with(
        cx,
        items("fold"),
        "fold",
        0,
        Theme::default(),
        AmbientColours::Own,
        Vec::new(),
    );
    assert!(
        cx.debug_bounds("settings-ambient-colour-studies-note")
            .is_some(),
        "the gallery says the global setting owns the answer"
    );
    click(cx, "settings-ambient-tile-fold-colours");
    assert!(
        reported(&reports).is_none(),
        "the disabled toggle reports nothing: {:?}",
        reports.borrow()
    );
    cx.simulate_accessibility_activation();
    let tree = drawn_tree(cx);
    let toggle = node_named(&tree, "Button", "Fold Engine · its own colours");
    assert_eq!(
        toggle["aria"]["toggled"], "True",
        "every study reads its own while the global setting says so: {toggle}"
    );
}

/// The tile stays one ListBoxOption whose pick and cursor announcement are its
/// own: the colour toggle is its sibling, never an interactive child, so the
/// accessibility tree names the option and the button apart.
#[gpui::test]
fn the_option_holds_no_interactive_child_and_the_toggle_is_a_named_button(cx: &mut TestAppContext) {
    let (_, cx) = harness_with(
        cx,
        items("strata"),
        "strata",
        0,
        Theme::default(),
        AmbientColours::Theme,
        vec![Ambient::Strata],
    );
    cx.simulate_accessibility_activation();
    let tree = drawn_tree(cx);
    let option = node_named(&tree, "ListBoxOption", "Strata");
    let toggle = node_named(&tree, "Button", "Strata · its own colours");
    let toggle_id = toggle["accesskit_id"]
        .as_str()
        .expect("the toggle has an id");
    let option_id = option["accesskit_id"]
        .as_str()
        .expect("the option has an id");
    let inside = descendants(&tree, option)
        .into_iter()
        .any(|node| node["accesskit_id"].as_str() == Some(toggle_id));
    assert!(
        !inside,
        "the toggle is a sibling of the option, not its child"
    );
    for node in descendants(&tree, option) {
        assert_ne!(
            node["aria"]["role"], "Button",
            "the option holds an interactive child: {node}"
        );
        assert!(
            node["aria"]["on_action"].is_null(),
            "the option holds an interactive child: {node}"
        );
    }
    assert_ne!(option_id, toggle_id);
    assert_eq!(
        toggle["aria"]["toggled"], "True",
        "a listed study's button reads pressed: {toggle}"
    );
    assert_eq!(
        option["aria"]["selected"], true,
        "the option keeps its selection state"
    );
}

/// The node of `tree` with `role` and `label`.
fn node_named<'a>(tree: &'a serde_json::Value, role: &str, label: &str) -> &'a serde_json::Value {
    tree["nodes"]
        .as_object()
        .unwrap_or_else(|| panic!("the tree holds nodes"))
        .values()
        .find(|node| {
            node["aria"]["role"] == role
                && node["aria"]["label"]
                    .as_str()
                    .map(|shown| shown.replace(['\u{2068}', '\u{2069}'], "") == label)
                    .unwrap_or(false)
        })
        .unwrap_or_else(|| panic!("no {role} named {label}"))
}

/// Every node under `parent` in `tree`, at any depth.
fn descendants<'a>(
    tree: &'a serde_json::Value,
    parent: &'a serde_json::Value,
) -> Vec<&'a serde_json::Value> {
    let mut found = Vec::new();
    let Some(children) = parent["children"].as_array() else {
        return found;
    };
    for child in children {
        let id = child.as_str().expect("a child names its node");
        let node = node(tree, id);
        found.push(node);
        found.extend(descendants(tree, node));
    }
    found
}
