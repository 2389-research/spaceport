//! The numbered scene menu: the ten scenes in display order, the one on the
//! stage marked, a press on a row that swaps the picture, and the order the
//! arrows and the digits share with it.

use super::*;
use crate::about::catalog::Scene;
use crate::about::picker::row_selector;

/// Draws the box on the ordinary route at the reference's size.
fn draw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The bounds of `selector` on the frame just drawn.
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// Opens the menu the way the transport's picker does.
fn open_menu(cx: &mut VisualTestContext) {
    let picker = cx.debug_bounds("about-picker").unwrap();
    cx.simulate_click(picker.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The scene the stage draws, as the session holds it.
fn on_stage(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Scene {
    view.read_with(cx, |view, _| view.about.scene)
}

/// The ten rows the menu draws, in the order it draws them: a stage tall enough
/// for the whole menu draws all ten inside it, one under the one before.
#[gpui::test]
fn the_menu_lists_the_ten_scenes_in_display_order(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(1024.), px(768.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    open_menu(cx);
    view.read_with(cx, |view, _| assert!(view.about.picker));
    let mut down = None;
    for scene in Scene::ALL {
        let row = bounds(cx, row_selector(scene));
        let menu = bounds(cx, "about-picker-menu");
        assert!(row.top() >= menu.top() && row.bottom() <= menu.bottom());
        if let Some(above) = down {
            assert!(
                row.top() >= above,
                "{} is drawn above the scene before it",
                scene.name()
            );
        }
        down = Some(row.bottom());
    }
}

/// Each row announces the scene it chooses with its slot, its name and the tempo
/// of its score, and the one the stage draws is the selected row.
#[gpui::test]
fn every_row_announces_its_scene_and_the_one_in_use_is_selected(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    open_menu(cx);
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    let selected = on_stage(&view, cx);
    for scene in Scene::ALL {
        let label = crate::about::picker::label(scene);
        assert!(label.contains(scene.name()), "{label}");
        assert!(label.contains(&format!("{:.0}", scene.bpm())), "{label}");
    }
    assert!(
        tree.contains(&crate::about::picker::label(selected)),
        "the row on the stage is not announced"
    );
    // And the row in use is the one the tree marks selected: the announcement
    // names every row, the marking says which of them the stage draws.
    let parsed: serde_json::Value = serde_json::from_str(&tree).expect("the tree is JSON");
    let nodes = parsed["nodes"].as_object().expect("the tree has nodes");
    let marked: Vec<&serde_json::Value> = nodes
        .values()
        .filter(|node| {
            node["aria"]["role"] == "ListBoxOption"
                && node["aria"]["selected"].as_bool() == Some(true)
        })
        .collect();
    assert_eq!(
        marked.len(),
        1,
        "the tree marks {} rows selected",
        marked.len()
    );
    assert_eq!(
        marked[0]["aria"]["label"].as_str(),
        Some(crate::about::picker::label(selected).as_str()),
        "the selected row is not the scene on the stage"
    );
}

/// A press on a row swaps the picture and closes the menu: the row is a choice,
/// not a label.
#[gpui::test]
fn a_row_swaps_the_picture_and_closes_the_menu(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let before = on_stage(&view, cx);
    open_menu(cx);
    // The box opens on whichever scene this launch drew, so the row pressed is
    // the first one that is not it: the top row is always on screen, and the
    // press has to move the picture.
    let chosen = Scene::ALL
        .iter()
        .copied()
        .find(|scene| *scene != before)
        .expect("ten scenes, one of them not on the stage");
    assert_ne!(chosen, before, "the fixture must move the picture");
    let row = bounds(cx, row_selector(chosen));
    cx.simulate_click(row.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(on_stage(&view, cx), chosen);
    view.read_with(cx, |view, _| {
        assert!(!view.about.picker, "the menu stayed open")
    });
    assert!(
        cx.debug_bounds("about-picker-menu").is_none(),
        "the menu is still drawn"
    );
}

/// The arrows, the digits and the menu walk one order, and it wraps: Next from
/// the tenth scene is the first, Previous from the first is the tenth, and 0 is
/// the tenth scene's own key.
#[gpui::test]
fn the_arrows_and_the_digits_walk_the_catalog_order(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let last = Scene::ALL[Scene::ALL.len() - 1];
    let first = Scene::ALL[0];

    cx.simulate_keystrokes("0");
    assert_eq!(on_stage(&view, cx), last);
    cx.simulate_keystrokes("right");
    assert_eq!(on_stage(&view, cx), first, "Next from the last scene wraps");
    cx.simulate_keystrokes("left");
    assert_eq!(on_stage(&view, cx), last, "Previous from the first wraps");
    cx.simulate_keystrokes("1");
    assert_eq!(on_stage(&view, cx), first);
    for scene in Scene::ALL {
        cx.simulate_keystrokes(&format!("{}", scene.slot() % 10));
        assert_eq!(on_stage(&view, cx), scene, "{}", scene.name());
    }
}

/// The digits act on the picture alone: the menu closes so the reader sees the
/// scene they asked for, and the surface a digit leaves is not left over the art.
#[gpui::test]
fn a_digit_closes_the_menu_it_chose_from(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    open_menu(cx);
    cx.simulate_keystrokes("3");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(on_stage(&view, cx), Scene::ALL[2]);
    assert!(cx.debug_bounds("about-picker-menu").is_none());
}
