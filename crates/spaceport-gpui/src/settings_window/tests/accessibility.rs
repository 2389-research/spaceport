//! The Settings window's accessibility tree, drawn headlessly on every
//! platform: each page a tab panel named by its heading, each row a group named
//! by its title, and each switch, segmented choice and search result in the
//! role its control draws.
use super::*;

/// The last frame's accessibility tree, drawn with accessibility on.
fn drawn_tree(cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// Each node of `tree`, as the text from its own id to the next node's. GPUI
/// prints the tree as JSON and gives every node an `accesskit_id`, so splitting
/// on that id keeps one node's fields from being read as another's.
fn nodes(tree: &str) -> impl Iterator<Item = &str> {
    tree.split("\"accesskit_id\": \"").skip(1)
}

/// The nodes of `tree` a screen reader reads as `role` and `label`.
fn named<'a>(tree: &'a str, role: &str, label: &str) -> Vec<&'a str> {
    let role = format!("\"role\": \"{role}\"");
    let label = format!("\"label\": \"{label}\"");
    nodes(tree)
        .filter(|node| node.contains(&role) && node.contains(&label))
        .collect()
}

/// The one node of `tree` a screen reader reads as `role` and `label`; two are
/// two announcements of it.
fn one<'a>(tree: &'a str, role: &str, label: &str) -> &'a str {
    let found = named(tree, role, label);
    assert_eq!(
        found.len(),
        1,
        "{label} is a {role} {} times: {found:?}",
        found.len()
    );
    found[0]
}

/// Whether `node` states it is on, off, or states no state at all.
fn toggled(node: &str) -> Option<bool> {
    if node.contains("\"toggled\": \"True\"") {
        Some(true)
    } else if node.contains("\"toggled\": \"False\"") {
        Some(false)
    } else {
        None
    }
}

/// The text of the `label` a node announces, or `None` when it announces none.
fn label_of(node: &str) -> Option<&str> {
    node.split("\"label\": \"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
}

/// Every page is a tab panel named by its heading, and every row the page draws
/// is a group named by its title.
///
/// A catalogued entry is not always a row: [`catalog::ANCHORS`] names the ones
/// a page draws as a heading or a control.
#[gpui::test]
fn each_page_is_a_named_panel_of_named_row_groups(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(3000.)));
    cx.simulate_accessibility_activation();
    for section in Section::ALL.iter().copied() {
        view.update(cx, |view, cx| {
            view.section = section;
            cx.notify();
        });
        let tree = drawn_tree(cx);
        one(
            &tree,
            "TabPanel",
            &crate::i18n::message(section.message(), &[]),
        );
        let mut titles = Vec::new();
        for entry in catalog::CATALOG
            .iter()
            .filter(|entry| entry.section == section)
        {
            let available = view.read_with(cx, |view, cx| {
                PageState::of(view, cx).available(entry.availability)
            });
            if !available {
                continue;
            }
            let title = catalog::title(entry);
            if !catalog::ANCHORS.contains(&entry.id) {
                one(&tree, "Group", &title);
            }
            titles.push(title);
        }
        // A group the page draws for anything else is a row search cannot reach.
        for group in nodes(&tree).filter(|node| node.contains("\"role\": \"Group\"")) {
            let label = label_of(group).unwrap_or_default();
            assert!(
                titles.iter().any(|title| title == label),
                "{section:?} draws a group {label:?} that names no row"
            );
        }
    }
}

/// An enabled row reads its catalogued description as the group's help.
#[gpui::test]
fn a_row_group_reads_its_description_after_its_title(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(3000.)));
    cx.simulate_accessibility_activation();
    view.update(cx, |view, cx| {
        view.section = Section::StatusBar;
        cx.notify();
    });
    let tree = drawn_tree(cx);
    let entry = &catalog::STATUS_NETWORK_QUALITY;
    let row = one(&tree, "Group", &catalog::title(entry));
    assert!(
        row.contains(&format!(
            "\"description\": \"{}\"",
            catalog::description(entry)
        )),
        "{row}"
    );
}

/// A switch is named by its row's title and states the value it holds.
#[gpui::test]
fn a_switch_states_its_rows_title_and_its_value(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(3000.)));
    cx.simulate_accessibility_activation();
    view.update(cx, |view, cx| {
        view.section = Section::StatusBar;
        cx.notify();
    });
    let tree = drawn_tree(cx);
    let title = catalog::title(&catalog::STATUS_NETWORK_QUALITY);
    let shown = view.read_with(cx, |view, _| view.config.show_network_quality);
    let switch = one(&tree, "Switch", &title);
    assert_eq!(toggled(switch), Some(shown), "{switch}");
}

/// Each option of a segmented control is a radio button named by its own words,
/// and one of them is on.
#[gpui::test]
fn a_segmented_control_announces_named_radios(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(3000.)));
    cx.simulate_accessibility_activation();
    view.update(cx, |view, cx| {
        view.section = Section::Theme;
        cx.notify();
    });
    let tree = drawn_tree(cx);
    let mut chosen = 0;
    for id in [
        "settings-theme-light",
        "settings-theme-dark",
        "settings-theme-system",
    ] {
        let radio = one(&tree, "RadioButton", &crate::i18n::message(id, &[]));
        let state = toggled(radio);
        assert!(state.is_some(), "{id} states no state: {radio}");
        chosen += usize::from(state == Some(true));
    }
    assert_eq!(chosen, 1, "one brightness is chosen");
}

/// A search result is a button named by its page and row, with the row's
/// description as its help.
#[gpui::test]
fn a_search_result_is_a_button_named_by_its_page_and_row(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(3000.)));
    cx.simulate_accessibility_activation();
    let entry = &catalog::STATUS_NETWORK_QUALITY;
    view.update(cx, |view, cx| {
        view.set_search_query(&catalog::title(entry), cx)
    });
    let tree = drawn_tree(cx);
    let label = fl!(
        "settings-search-result",
        section = crate::i18n::message(entry.section.message(), &[]),
        title = catalog::title(entry)
    );
    let result = one(&tree, "Button", &label);
    assert!(
        result.contains(&format!(
            "\"description\": \"{}\"",
            catalog::description(entry)
        )),
        "{result}"
    );
}
