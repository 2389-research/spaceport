// ABOUTME: Pins the footer menu's rows: their order, selectors and labels.
// ABOUTME: Guards against a row that shows its raw key or does nothing.
//! The in-window app menu's rows. Their order is what users see, and their
//! `menu-{selector}` debug selectors are what tests and native checks find
//! them by, so both are pinned here.
#![allow(clippy::unwrap_used)]

use super::chrome::Item;
use crate::{
    SpaceportWindow,
    i18n::fl,
    i18n::leak_tests::{draw, under_en_xa},
    sidebar::layout_tests::fixture_window,
};
use gpui::{point, px, size};
use spaceport_i18n::pseudo::is_marked;
use std::collections::HashSet;

/// The rows a window that has never connected offers, top to bottom: the
/// navigation picker, then the application commands, then the rows that have
/// no catalog command.
const DEFAULT_ROWS: &[&str] = &[
    "workspaces",
    "settings",
    "shortcuts",
    "themes",
    "increase font size",
    "decrease font size",
    "reset font size",
    "command palette",
    "about",
    "reconnect",
    "reload GUI config",
];

fn selectors(view: &SpaceportWindow) -> Vec<&'static str> {
    view.menu_items().into_iter().map(Item::selector).collect()
}

#[gpui::test]
fn the_default_menu_lists_its_rows_in_order(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    assert_eq!(view.read_with(cx, |view, _| selectors(view)), DEFAULT_ROWS);

    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_menu(window, cx));
        window.draw(cx).clear(cx);
    });
    for row in DEFAULT_ROWS {
        let selector: &'static str = format!("menu-{row}").leak();
        assert!(cx.debug_bounds(selector).is_some(), "{selector} not drawn");
    }
}

/// English labels happen to spell the same as the rows' keys, so a row that
/// fell back to its key is only visible under the accented pseudo-locale.
#[test]
fn every_offered_row_draws_a_translated_label_not_its_key() {
    under_en_xa("footer menu labels", |cx, recorder| {
        // GPUI reuses shaped text. Keep the sidebar from shaping the menu's Workspaces label first.
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut view = fixture_window(window, cx);
            view.config.layout.mode = crate::config::LayoutMode::Devices;
            view
        });
        cx.simulate_resize(size(px(1000.), px(800.)));
        draw(cx);
        recorder.take();

        let rows = view.read_with(cx, |view, _| selectors(view));
        cx.update(|window, cx| view.update(cx, |view, cx| view.open_menu(window, cx)));
        draw(cx);
        let shown = recorder.take();

        for row in &rows {
            // A row now shows its catalog command's own name under the label;
            // where that name is the row's selector too, the line is data, not
            // a label that fell back to its key (the marked-label count below
            // is what holds the labels to translated messages).
            let catalog_names: Vec<&str> = Item::ALL
                .iter()
                .filter_map(|item| item.command_name())
                .collect();
            assert!(
                !shown.iter().any(|line| {
                    let line = line.trim();
                    line == *row && !catalog_names.contains(&line)
                }),
                "{row} is drawn as its raw key: {shown:#?}"
            );
        }
        let labels = shown
            .iter()
            .filter(|line| !line.trim().is_empty() && is_marked(line))
            .count();
        assert!(
            labels >= rows.len(),
            "{} rows drew {labels} translated labels: {shown:#?}",
            rows.len()
        );
    });
}

/// The rows offered only while connected, or when the daemon has news.
const CONDITIONAL_ROWS: &[&str] = &[
    "reload daemon config",
    "update ready",
    "what's new",
    "detach",
];

#[test]
fn every_item_has_its_own_pinned_selector() {
    let selectors: Vec<_> = Item::ALL.iter().map(|item| item.selector()).collect();
    let distinct: HashSet<_> = selectors.iter().copied().collect();
    assert_eq!(distinct.len(), selectors.len(), "{selectors:?}");
    let pinned: HashSet<_> = DEFAULT_ROWS
        .iter()
        .chain(CONDITIONAL_ROWS)
        .copied()
        .collect();
    assert_eq!(distinct, pinned);
}

/// Each item's own label, including the rows only a connected window or a
/// daemon with news offers.
#[test]
fn every_item_has_a_translated_label_under_en_xa() {
    under_en_xa("footer menu item labels", |_, _| {
        for item in Item::ALL {
            let label = item.label();
            assert!(!label.trim().is_empty(), "{item:?} has no label");
            assert!(is_marked(&label), "{item:?} shows {label:?}");
            assert_ne!(label, item.selector(), "{item:?} shows its raw key");
        }
    });
}

/// The menu's three groups, top to bottom: the navigation picker, the
/// application rows the catalog names, and the rows with no command to be.
/// The headings are accessible labels above the rows they group.
#[gpui::test]
fn the_menu_groups_its_rows_under_the_catalogs_headings(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    let sections: Vec<(String, Vec<Item>)> = view.read_with(cx, |view, _| {
        view.menu_sections()
            .into_iter()
            .map(|section| (section.heading, section.items))
            .collect()
    });
    assert_eq!(
        sections,
        vec![
            (
                fl!("menu-chrome-section-navigation"),
                vec![Item::Workspaces]
            ),
            (
                fl!("menu-chrome-section-application"),
                vec![
                    Item::Settings,
                    Item::Shortcuts,
                    Item::Themes,
                    Item::IncreaseFontSize,
                    Item::DecreaseFontSize,
                    Item::ResetFontSize,
                    Item::CommandPalette,
                    Item::About,
                    Item::Reconnect,
                ]
            ),
            (
                fl!("menu-chrome-section-no-command"),
                vec![Item::ReloadGuiConfig]
            ),
        ]
    );
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_menu(window, cx));
        window.draw(cx).clear(cx);
    });
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    for (heading, _) in &sections {
        let node = nodes
            .values()
            .find(|node| node["aria"]["label"] == heading.as_str())
            .unwrap_or_else(|| panic!("no node named {heading}"));
        assert_eq!(node["aria"]["role"], "Label", "{heading}");
    }
}

/// Every row with a catalog command announces the command's own name and the
/// shortcut it runs by; each row with no command announces why it has none.
/// One accessible node covers a whole two-line row.
#[gpui::test]
fn the_menu_rows_announce_their_command_shortcut_or_their_reason(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.simulate_accessibility_activation();
    let rows: Vec<(String, String, Option<String>)> = view.read_with(cx, |view, _| {
        view.menu_items()
            .into_iter()
            .map(|item| {
                let keys = item
                    .command()
                    .map(|command| view.keymap().primary(command).to_owned())
                    .filter(|keys| !keys.is_empty());
                let description = match (item.command_name(), &keys) {
                    (Some(name), Some(keys)) => format!(
                        "{name} — {}",
                        spaceport_menu::keybinds::render::keycaps(keys)
                            .collect::<Vec<_>>()
                            .join(" ")
                    ),
                    (Some(name), None) => name.to_owned(),
                    _ => item.why().unwrap(),
                };
                (item.label(), description, keys)
            })
            .collect()
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_menu(window, cx));
        window.draw(cx).clear(cx);
    });
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    for (label, description, keys) in &rows {
        let node = nodes
            .values()
            .find(|node| node["aria"]["label"] == label.as_str())
            .unwrap_or_else(|| panic!("no node named {label}"));
        assert_eq!(node["aria"]["role"], "MenuItem", "{label}");
        assert_eq!(node["aria"]["description"], description.as_str(), "{label}");
        match keys {
            Some(keys) => assert_eq!(node["aria"]["keyboard_shortcut"], keys.as_str(), "{label}"),
            None => assert!(node["aria"]["keyboard_shortcut"].is_null(), "{label}"),
        }
    }
    let labels: Vec<&str> = rows.iter().map(|(label, _, _)| label.as_str()).collect();
    let carried: Vec<&str> = nodes
        .values()
        .filter(|node| node["aria"]["role"] == "MenuItem")
        .filter_map(|node| node["aria"]["label"].as_str())
        .filter(|label| labels.contains(label))
        .collect();
    let mut distinct = carried.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), rows.len(), "one node per row: {carried:?}");
}

/// Every command row draws its catalog name under its label and the keymap's
/// own caps beside it; a row with no command draws the named-exception line.
#[test]
fn every_row_draws_its_command_name_and_shortcut_caps() {
    under_en_xa("footer menu command rows", |cx, recorder| {
        let (view, cx) = cx.add_window_view(fixture_window);
        cx.simulate_resize(size(px(1000.), px(800.)));
        draw(cx);
        recorder.take();
        let items = view.read_with(cx, |view, _| view.menu_items());
        cx.update(|window, cx| view.update(cx, |view, cx| view.open_menu(window, cx)));
        draw(cx);
        let shown = recorder.take();
        for item in &items {
            let id: &'static str = format!("menu-{}-id", item.selector()).leak();
            assert!(cx.debug_bounds(id).is_some(), "{id} not drawn");
            match item.command_name() {
                Some(name) => {
                    assert!(
                        shown.iter().any(|line| line.trim() == name),
                        "{name} not drawn for {item:?}: {shown:#?}"
                    );
                    if item.command().is_some_and(|command| {
                        !view.read_with(cx, |view, _| view.keymap().primary(command).is_empty())
                    }) {
                        let keys: &'static str = format!("menu-{}-keys", item.selector()).leak();
                        assert!(
                            cx.debug_bounds(keys).is_some(),
                            "the {name} caps are not drawn ({keys})"
                        );
                    }
                }
                None => assert!(item.why().is_some(), "{item:?} says no reason"),
            }
        }
    });
}

/// Keyboard selection keeps the row it takes in view when the window is too
/// short to stand all three groups at once.
#[gpui::test]
fn the_selected_row_scrolls_into_view_in_a_short_window(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(1000.), px(420.)));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_menu(window, cx);
            view.menu.anchor = point(px(56.), px(400.));
        });
        window.draw(cx).clear(cx);
    });
    let rows = view.read_with(cx, |view, _| view.menu_items());
    let last: &'static str = format!("menu-{}", rows.last().unwrap().selector()).leak();
    let panel = cx.debug_bounds("menu-panel").unwrap();
    let before = cx.debug_bounds(last).map(|bounds| bounds.bottom());
    assert!(
        before.is_none_or(|bottom| bottom > panel.bottom()),
        "the last row is already in view: {before:?} in {panel:?}"
    );
    for _ in 0..rows.len() {
        cx.simulate_keystrokes("down");
    }
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let panel = cx.debug_bounds("menu-panel").unwrap();
    let row = cx.debug_bounds(last).unwrap();
    assert!(
        row.top() >= panel.top() && row.bottom() <= panel.bottom(),
        "the last row stays in view: {row:?} in {panel:?}"
    );
}

/// In a window drawing a Rex surface the footer's command rows run through the
/// same route a key press does: Detach is "Elsewhere" there, so the row closes
/// the panel and leaves the Herdr connection alone.
#[gpui::test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn a_rex_window_refuses_the_detach_row_like_a_key_press(cx: &mut gpui::TestAppContext) {
    let peer = crate::window::MockPeer::new();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = crate::rex::tests::spaces::rex_device();
        monitor.publish(crate::rex::tests::spaces::workspace_sample());
        monitor.register(cx);
        cx.set_global(crate::menu::devices::RexDevices::default());
        fixture_window(window, cx)
    });
    cx.simulate_resize(size(px(1280.), px(780.)));
    view.update(cx, |view, _| {
        view.endpoints[0].connection.handle = Some(peer.client.handle.clone());
    });
    draw(cx);
    assert!(view.read_with(cx, |view, cx| view.rex_visible(cx)));
    view.read_with(cx, |view, _| {
        assert!(
            view.menu_items().contains(&Item::Detach),
            "the detach row is offered while the connection is held"
        );
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_menu(window, cx);
            view.activate_menu(Item::Detach, window, cx);
        });
    });
    view.read_with(cx, |view, _| {
        assert!(view.menu.page.is_none(), "the panel closes on the row");
        assert!(
            view.endpoints[0].connection.handle.is_some(),
            "Detach is refused in a Rex window, as its shortcut is"
        );
    });

    // Control: the same row with no Rex surface detaches the held connection.
    let peer = crate::window::MockPeer::new();
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(1280.), px(780.)));
    view.update(cx, |view, _| {
        view.endpoints[0].connection.handle = Some(peer.client.handle.clone());
    });
    assert!(!view.read_with(cx, |view, cx| view.rex_visible(cx)));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_menu(window, cx);
            view.activate_menu(Item::Detach, window, cx);
        });
    });
    view.read_with(cx, |view, _| {
        assert!(view.menu.page.is_none(), "the panel closes on the row");
        assert!(
            view.endpoints[0].connection.handle.is_none(),
            "Detach runs with no Rex surface"
        );
    });
}

/// A command row that does nothing in a Rex window says so to a reader: the
/// Detach row's accessible description carries the refusal clause there, and a
/// window with no Rex surface announces its row without it.
#[gpui::test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn a_rex_window_says_the_detach_row_is_unavailable_to_a_reader(cx: &mut gpui::TestAppContext) {
    let peer = crate::window::MockPeer::new();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = crate::rex::tests::spaces::rex_device();
        monitor.publish(crate::rex::tests::spaces::workspace_sample());
        monitor.register(cx);
        cx.set_global(crate::menu::devices::RexDevices::default());
        fixture_window(window, cx)
    });
    cx.simulate_resize(size(px(1280.), px(780.)));
    view.update(cx, |view, _| {
        view.endpoints[0].connection.handle = Some(peer.client.handle.clone());
    });
    draw(cx);
    assert!(view.read_with(cx, |view, cx| view.rex_visible(cx)));
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_menu(window, cx));
        window.draw(cx).clear(cx);
    });
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let node = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|node| node["aria"]["label"] == fl!("menu-chrome-detach"))
        .unwrap_or_else(|| panic!("the detach row is drawn"));
    let description = node["aria"]["description"].as_str().unwrap_or_default();
    assert!(
        description.ends_with(fl!("menu-chrome-rex-refused").as_str()),
        "a Rex window hid the refusal from a reader: {description}"
    );

    // Control: a window with no Rex surface announces the row without it.
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(1280.), px(780.)));
    draw(cx);
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_menu(window, cx));
        window.draw(cx).clear(cx);
    });
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let node = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|node| node["aria"]["label"] == fl!("menu-chrome-reconnect"))
        .unwrap_or_else(|| panic!("the reconnect row is drawn"));
    let description = node["aria"]["description"].as_str().unwrap_or_default();
    assert!(
        !description.contains(fl!("menu-chrome-rex-refused").as_str()),
        "a window with no Rex surface announced the refusal: {description}"
    );
}
