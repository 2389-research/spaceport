//! The ambient gallery the main window opens beside the sidebar from the
//! `ambient_style` command: the popover hangs past the sidebar, the keys draw
//! the style they step to on the live sidebar before anything is written, a
//! pick keeps only `[sidebar] ambient`, and a dismissal puts the style in force
//! back with the config file left as it was.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::SpaceportWindow;
use crate::controls::Command;
use crate::menu::Page;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use gpui::{Entity, TestAppContext, VisualTestContext, point, px, size};
use spaceport_settings::Ambient;
use spaceport_settings_window::pages::sidebar::ambient;
use std::path::PathBuf;

/// A window whose sidebar draws `ambient`, at a comfortable panel size.
fn gallery_window(
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = ambient;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.update(|window, _| window.activate_window());
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    (view, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// Runs the command the gallery opens from, as the palette, a key or
/// `spaceport run ambient_style` does.
fn open(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update_in(cx, |view, window, cx| {
        view.command(Command::AmbientStyle, window, cx)
    });
    draw(cx);
}

/// The style the sidebar draws now, previewed or kept.
fn ambient(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Ambient {
    view.read_with(cx, |view, _| view.config.sidebar_style.ambient)
}

/// A window whose collapsed mode took the sidebar away entirely, as
/// `ui.sidebar_collapsed_mode = "hidden"` leaves it: no column beside the
/// terminal and no bar holding it.
fn hidden_gallery_window(
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = gallery_window(ambient, cx);
    view.update(cx, |view, cx| {
        view.settings.shared = Some(
            crate::herdr_settings::Settings::parse_text(
                "[ui]\nsidebar_collapsed_mode = 'hidden'\n",
            )
            .expect("the shared settings"),
        );
        view.sidebar_visible = false;
        cx.notify();
    });
    draw(cx);
    (view, cx)
}

/// A config file this test owns, seeded with the style in force and a key no
/// pick touches, and the text it held. The window writes that file and reloads
/// it, so a pick lands in a file of the test's own rather than the overrides
/// file every test in this binary would otherwise share.
fn seed(ambient: Ambient) -> (tempfile::TempDir, PathBuf, String) {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let path = dir.path().join("config.local.toml");
    let text = format!(
        "[sidebar]\nambient = \"{}\"\nactivity_bar = true\n",
        ambient.as_str()
    );
    std::fs::write(&path, &text).expect("the seeded overrides");
    (dir, path, text)
}

/// The command opens the gallery past the sidebar, and its field takes the
/// typing that narrows it.
#[gpui::test]
fn the_command_opens_the_gallery_beside_the_sidebar(cx: &mut TestAppContext) {
    let (view, cx) = gallery_window(Ambient::Off, cx);
    assert!(
        cx.debug_bounds("sidebar-ambient-popover").is_none(),
        "the gallery opens closed"
    );
    open(&view, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AmbientStyle))
    });
    let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
    let popover = cx
        .debug_bounds("sidebar-ambient-popover")
        .expect("the gallery opens");
    assert!(
        popover.left() >= sidebar.right(),
        "{popover:?} covers the sidebar it previews in {sidebar:?}"
    );
    assert!(
        cx.debug_bounds("settings-ambient-gallery").is_some(),
        "the gallery lists the styles"
    );
    assert!(cx.debug_bounds("settings-ambient-tile-off").is_some());
    // The field that filters the gallery holds the keyboard the window opened
    // it with.
    cx.simulate_input("vigil");
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-tile-vigil").is_some());
    assert!(
        cx.debug_bounds("settings-ambient-tile-strata").is_none(),
        "the query narrowed the gallery"
    );
}

/// Opening the gallery with the sidebar collapsed away brings it back, so the
/// style the keys step to is on screen beside the gallery, and a sidebar the
/// window already shows keeps its place.
#[gpui::test]
fn opening_with_a_hidden_sidebar_brings_it_back_to_preview_on(cx: &mut TestAppContext) {
    let (view, cx) = hidden_gallery_window(Ambient::Lock, cx);
    view.read_with(cx, |view, _| {
        assert!(
            view.sidebar_column_width(1000.).is_none(),
            "the collapsed mode took the whole column away"
        )
    });
    assert!(cx.debug_bounds("sidebar").is_none(), "the sidebar is gone");
    assert!(
        cx.debug_bounds("sidebar-ambient").is_none(),
        "so is the scene it paints"
    );
    open(&view, cx);
    let sidebar = cx
        .debug_bounds("sidebar")
        .expect("the gallery brought the sidebar back");
    assert_eq!(sidebar.left(), px(0.), "the column is where it belongs");
    let anchor = view.read_with(cx, |view, _| view.menu.anchor);
    assert!(
        anchor.x >= sidebar.right(),
        "{anchor:?} leaves the gallery beside the column in {sidebar:?}"
    );
    let popover = cx
        .debug_bounds("sidebar-ambient-popover")
        .expect("the gallery opens");
    assert!(
        popover.left() >= sidebar.right(),
        "{popover:?} covers the sidebar it previews in {sidebar:?}"
    );
    assert!(
        cx.debug_bounds("sidebar-ambient").is_some(),
        "the scene in force draws on screen behind the rows"
    );
    // A sidebar the window already shows keeps its place: reopening the
    // gallery moves neither the column nor the gallery's anchor.
    cx.simulate_keystrokes("escape");
    draw(cx);
    let shown = cx.debug_bounds("sidebar").expect("the sidebar stays shown");
    open(&view, cx);
    assert_eq!(cx.debug_bounds("sidebar"), Some(shown));
    assert_eq!(view.read_with(cx, |view, _| view.menu.anchor), anchor);
}

/// A right-to-left window hangs the gallery past the sidebar's other edge, so
/// it never covers the scene it previews there either.
#[gpui::test]
fn a_right_to_left_window_opens_the_gallery_on_the_other_side(cx: &mut TestAppContext) {
    let previous = crate::direction::current();
    crate::direction::set(crate::direction::Direction::Rtl);
    let (view, cx) = gallery_window(Ambient::Lock, cx);
    open(&view, cx);
    let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
    let popover = cx
        .debug_bounds("sidebar-ambient-popover")
        .expect("the gallery opens");
    crate::direction::set(previous);
    assert!(
        popover.right() <= sidebar.left(),
        "{popover:?} covers the sidebar it previews in {sidebar:?}"
    );
}

/// The whole contract of the gallery: the keys draw the style they step to on
/// the live sidebar, a dismissal — Escape or a click outside — puts back the
/// style that was in force and writes nothing at all, and a pick keeps only
/// what the gallery changed: `[sidebar] ambient`, and nothing else in the file
/// while no colour disc was pressed.
///
/// Every phase is one test, because they share the window and the file it
/// writes; the file is this test's own, so no other test's pick can land in it.
#[gpui::test]
fn the_gallery_previews_writes_only_what_it_changed_and_never_saves_on_a_dismissal(
    cx: &mut TestAppContext,
) {
    // Anything else the window resolves stays off the developer's own settings.
    spaceport_client::isolate_config_home_for_tests();
    let (_dir, path, opened) = seed(Ambient::Lock);
    let (view, cx) = gallery_window(Ambient::Lock, cx);
    view.update(cx, |view, _| view.preference_overrides = Some(path.clone()));
    let written = || std::fs::read_to_string(&path).expect("the overrides");
    open(&view, cx);
    assert!(
        cx.debug_bounds("sidebar-ambient").is_some(),
        "the scene in force draws behind the rows"
    );
    assert_eq!(written(), opened, "opening the gallery writes nothing");
    // The keys draw what they step to on the live sidebar, before any pick.
    cx.simulate_keystrokes("right");
    draw(cx);
    let preview = ambient(&view, cx);
    assert_ne!(
        preview,
        Ambient::Lock,
        "the key stepped off the style in force"
    );
    assert!(
        cx.debug_bounds("sidebar-ambient").is_some(),
        "the preview draws on the live sidebar"
    );
    assert_eq!(written(), opened, "a preview writes nothing");
    // Escape gives the style in force back and writes nothing.
    cx.simulate_keystrokes("escape");
    draw(cx);
    view.read_with(cx, |view, _| {
        assert!(view.menu.page.is_none(), "Escape closes the gallery")
    });
    assert_eq!(
        ambient(&view, cx),
        Ambient::Lock,
        "the style in force is back"
    );
    assert_eq!(written(), opened, "a dismissal writes nothing");
    // So does a click outside it.
    open(&view, cx);
    cx.simulate_keystrokes("right");
    draw(cx);
    assert_ne!(
        ambient(&view, cx),
        Ambient::Lock,
        "the keys previewed a style"
    );
    let popover = cx
        .debug_bounds("sidebar-ambient-popover")
        .expect("the gallery is open");
    cx.simulate_click(
        point(popover.center().x, popover.bottom() + px(40.)),
        Default::default(),
    );
    draw(cx);
    view.read_with(cx, |view, _| {
        assert!(view.menu.page.is_none(), "the click closed the gallery")
    });
    assert_eq!(
        ambient(&view, cx),
        Ambient::Lock,
        "the style in force is back"
    );
    assert_eq!(written(), opened, "a dismissal writes nothing");
    // A pick keeps the style the keys reached, in that one key.
    open(&view, cx);
    cx.simulate_keystrokes("right");
    draw(cx);
    let picked = ambient(&view, cx);
    assert_ne!(picked, Ambient::Lock, "the keys previewed a style");
    cx.simulate_keystrokes("enter");
    draw(cx);
    view.read_with(cx, |view, _| {
        assert!(view.menu.page.is_none(), "the pick closes the gallery")
    });
    assert_eq!(
        ambient(&view, cx),
        picked,
        "the pick keeps the previewed style"
    );
    let saved = written();
    let changed: Vec<(&str, &str)> = opened
        .lines()
        .zip(saved.lines())
        .filter(|(before, after)| before != after)
        .collect();
    assert_eq!(
        changed,
        [(
            "ambient = \"lock\"",
            format!("ambient = \"{}\"", picked.as_str()).as_str()
        )],
        "the pick rewrote one key: {saved}"
    );
    assert_eq!(
        opened.lines().count(),
        saved.lines().count(),
        "the pick added no key: {saved}"
    );
    assert!(
        saved.contains("activity_bar = true"),
        "the pick left the rest of the table alone: {saved}"
    );
}

/// A colour disc on a study's tile changes only the study list in the preview:
/// the style stays as it is, nothing is written before a pick, a dismissal
/// restores both the style and the empty list without writing, and a pick
/// writes the style first and the list second when a disc changed it.
#[gpui::test]
fn a_colour_disc_changes_only_the_list_and_a_pick_writes_both_in_order(cx: &mut TestAppContext) {
    spaceport_client::isolate_config_home_for_tests();
    let (_dir, path, opened) = seed(Ambient::Lock);
    let (view, cx) = gallery_window(Ambient::Lock, cx);
    view.update(cx, |view, _| view.preference_overrides = Some(path.clone()));
    let written = || std::fs::read_to_string(&path).expect("the overrides");
    let studies = |view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            view.config.sidebar_style.ambient_colour_studies.clone()
        })
    };
    // A query keeps the tile at the top of the popover, where a click lands.
    let press = |view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext| {
        open(view, cx);
        cx.simulate_input("strata");
        draw(cx);
        let before = ambient(view, cx);
        let disc = cx
            .debug_bounds("settings-ambient-tile-strata-colours")
            .expect("Strata's tile carries a colour disc");
        cx.simulate_click(disc.center(), Default::default());
        draw(cx);
        before
    };

    let previewed = press(&view, cx);
    assert_eq!(studies(&view, cx), [Ambient::Strata]);
    assert_eq!(
        ambient(&view, cx),
        previewed,
        "pressing a disc does not change the style"
    );
    assert_eq!(written(), opened, "pressing a disc writes nothing");
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert_eq!(studies(&view, cx), [], "Escape puts the empty list back");
    assert_eq!(ambient(&view, cx), Ambient::Lock);
    assert_eq!(written(), opened, "a dismissal writes nothing");

    press(&view, cx);
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert_eq!(
        ambient(&view, cx),
        Ambient::Strata,
        "Enter keeps the style the query left"
    );
    assert_eq!(
        studies(&view, cx),
        [Ambient::Strata],
        "the pick keeps the list the disc set"
    );
    let saved = written();
    let style_at = saved.find("ambient = \"strata\"").expect("the style key");
    let list_at = saved
        .find("ambient_colour_studies = [\"strata\"]")
        .expect("the list key");
    assert!(
        style_at < list_at,
        "the style is written first and the list after it: {saved}"
    );
    assert!(
        saved.contains("activity_bar = true"),
        "the pick left the rest of the table alone: {saved}"
    );
}

/// The last frame's accessibility tree, drawn with accessibility on.
fn drawn_tree(cx: &mut VisualTestContext) -> serde_json::Value {
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was activated, so the tree exists"));
    serde_json::from_str(&json).unwrap_or_else(|_| panic!("the tree is JSON"))
}

/// The node of `tree` that `id` names.
fn node<'a>(tree: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
    tree["nodes"]
        .get(id)
        .unwrap_or_else(|| panic!("{id} names a node in the tree"))
}

/// The style one Right steps to from `ambient`: the tile after it among the
/// gallery's tiles, which is a step and not a jump to the end.
fn stepped_from(ambient: Ambient) -> Ambient {
    let tiles: Vec<Ambient> = ambient::items("")
        .into_iter()
        .filter_map(|item| match item {
            ambient::Item::Tile(style) => Some(style),
            _ => None,
        })
        .collect();
    let index = tiles
        .iter()
        .position(|style| *style == ambient)
        .unwrap_or_else(|| panic!("{ambient:?} is one of the gallery's tiles"));
    tiles[index + 1]
}

/// The cursor the popover's keys step is announced as well as the Settings
/// page's: the gallery takes the keyboard from the field on the first cursor
/// key, so the tile it lands on is the list's active descendant — the node
/// assistive technology reads out (reported against #1219).
#[gpui::test]
fn the_popover_announces_the_cursor_its_keys_step(cx: &mut TestAppContext) {
    let (view, cx) = gallery_window(Ambient::Lock, cx);
    open(&view, cx);
    cx.simulate_accessibility_activation();
    draw(cx);
    let unstepped = drawn_tree(cx);
    assert!(
        unstepped["active_descendant_focus"].is_null(),
        "the field holds the keyboard while its query is typed, so no cursor is claimed yet"
    );
    cx.simulate_keystrokes("right");
    draw(cx);
    let tree = drawn_tree(cx);
    let list = tree["gpui_focus"]
        .as_str()
        .map(|id| node(&tree, id))
        .unwrap_or_else(|| panic!("the gallery holds the keyboard the keys stepped in"));
    assert_eq!(
        list["aria"]["role"], "ListBox",
        "the container the cursor lives in is the focused one"
    );
    let cursor = tree["active_descendant_focus"]
        .as_str()
        .map(|id| node(&tree, id))
        .unwrap_or_else(|| panic!("the key's cursor is announced"));
    assert_eq!(cursor["aria"]["role"], "ListBoxOption");
    assert_eq!(
        cursor["aria"]["selected"], true,
        "the cursor reads as the style the pick would keep"
    );
    let stepped = stepped_from(Ambient::Lock);
    assert_eq!(
        cursor["aria"]["label"],
        spaceport_i18n::message(stepped.message(), &[]),
        "the cursor names the style one Right stepped to"
    );
}

/// The popover hands the keys its gallery does not answer back to its field, so
/// a reader who steps the cursor with the keys and then types filters the
/// gallery again instead of typing into a list that takes nothing.
#[gpui::test]
fn the_popover_applies_the_keys_its_gallery_does_not_answer(cx: &mut TestAppContext) {
    let (view, cx) = gallery_window(Ambient::Lock, cx);
    open(&view, cx);
    cx.simulate_keystrokes("down");
    draw(cx);
    cx.simulate_keystrokes("v");
    draw(cx);
    assert!(
        cx.debug_bounds("settings-ambient-tile-vigil").is_some(),
        "the character the gallery handed back filtered the gallery"
    );
    assert!(
        cx.debug_bounds("settings-ambient-tile-strata").is_none(),
        "the query narrowed the gallery to the styles its character names"
    );
}

/// Space on the tile the keys are on is the colour disc's press: the previewed
/// list takes the study and nothing else moves, and Space on a tile with no
/// study belongs to the field, which types it as a character.
#[gpui::test]
fn space_toggles_the_cursor_study_and_leaves_other_tiles_to_the_field(cx: &mut TestAppContext) {
    let (view, cx) = gallery_window(Ambient::Lock, cx);
    open(&view, cx);
    // The keys step into the gallery, which holds them from here on; one
    // Right from the gallery's open style is the tile Space lands on.
    cx.simulate_keystrokes("right");
    draw(cx);
    let style = stepped_from(Ambient::Lock);
    cx.simulate_keystrokes("space");
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.config.sidebar_style.ambient_colour_studies,
            vec![style],
            "Space pressed the study's disc: it joined the previewed list"
        );
        assert_eq!(
            view.config.sidebar_style.ambient, style,
            "the step previewed the cursor tile; the press changed only the list"
        );
    });

    // A query lands the keys on Off, which has no study: Space is the field's
    // own key there, and it types the character into the query (the typed
    // space itself is asserted in the Settings host's test, which reads the
    // field).
    cx.simulate_keystrokes("o");
    draw(cx);
    cx.simulate_keystrokes("space");
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.config.sidebar_style.ambient_colour_studies,
            vec![style],
            "a tile with no study takes no toggle"
        );
        assert_eq!(
            view.config.sidebar_style.ambient,
            Ambient::Off,
            "the query previews its first match; Space typed into the field"
        );
    });
    // The gallery is a preview: Escape puts the list back and writes nothing.
    cx.simulate_keystrokes("escape");
    draw(cx);
    view.read_with(cx, |view, _| {
        assert!(
            view.config.sidebar_style.ambient_colour_studies.is_empty(),
            "the dismissal restores the list the gallery opened on"
        );
    });
}
