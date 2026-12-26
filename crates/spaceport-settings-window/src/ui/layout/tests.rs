// ABOUTME: Checks shared Settings rows with labels, descriptions and controls.
// ABOUTME: Measures wrapping and verifies the help that screen readers announce.
#![allow(clippy::unwrap_used)]
//! The shared layout is one path: a catalogued row and a row built from data
//! draw the same title, description and trailing control in the same places,
//! a source tag stays on the title line, and a disabled row's reason is the
//! help a screen reader reads.
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use crate::ui::{row, toggle};
use core::prelude::v1::test;
use spaceport_i18n::message;
use spaceport_settings::Theme;
use spaceport_settings::catalog;

/// Every row shape the layout draws: a catalogued row and the same row built
/// from data, a catalogued row whose entry has no description, a tagged row
/// and a disabled one.
struct Rows;

impl Render for Rows {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let described = &catalog::STATUS_NETWORK_QUALITY;
        div()
            .flex()
            .flex_col()
            .w(px(480.))
            .child(row(look, described).control(toggle(&theme, "catalog-toggle", true, true)))
            .child(
                data_row(look, "data-row", message(described.title, &[]))
                    .description(message(described.description, &[]))
                    .control(toggle(&theme, "data-toggle", true, true)),
            )
            .child(row(look, &catalog::STATUS_THEME).control(wide_control("theme-control")))
            .child(data_row(look, "tagged-row", "Tagged").tag(Source::Spaceport))
            .child(
                data_row(look, "disabled-row", "Disabled")
                    .description("Original")
                    .disabled("Read-only here")
                    .control(wide_control("disabled-control")),
            )
    }
}

fn wide_control(id: &'static str) -> Div {
    div()
        .debug_selector(move || id.into())
        .w(px(360.))
        .h(px(24.))
}

#[gpui::test]
fn wide_controls_wrap_for_help_but_leave_a_short_title_inline(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Rows);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let reason = cx.debug_bounds("disabled-row-reason").unwrap();
    let control = cx.debug_bounds("disabled-control").unwrap();
    assert!(
        control.top() >= reason.bottom(),
        "{control:?} below {reason:?}"
    );
    let title = cx.debug_bounds("status-theme-title").unwrap();
    let theme = cx.debug_bounds("theme-control").unwrap();
    assert!(theme.left() >= title.right(), "{theme:?} beside {title:?}");
}

/// The last frame's accessibility tree, drawn with accessibility on.
fn drawn_tree(cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// The one node of `tree` a screen reader hears as `label`.
fn node_labelled<'a>(tree: &'a str, label: &str) -> &'a str {
    let wanted = format!("\"label\": \"{label}\"");
    let mut found = tree
        .split("\"accesskit_id\": \"")
        .skip(1)
        .filter(|node| node.contains(wanted.as_str()));
    let node = found
        .next()
        .unwrap_or_else(|| panic!("no node labelled {label}"));
    assert!(found.next().is_none(), "{label} is announced twice");
    node
}

/// A catalogued row and a row built from data draw through one layout: the
/// same title, description and trailing control land in the same places.
#[gpui::test]
fn a_catalogued_row_and_a_data_row_share_one_layout(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Rows);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let shapes = [
        (
            "status-network-quality",
            "status-network-quality-title",
            "status-network-quality-description",
            "catalog-toggle",
        ),
        (
            "data-row",
            "data-row-title",
            "data-row-description",
            "data-toggle",
        ),
    ]
    .map(|(id, title_id, description_id, control_id)| {
        let row = cx.debug_bounds(id).unwrap();
        let title = cx.debug_bounds(title_id).unwrap();
        let description = cx.debug_bounds(description_id).unwrap();
        let control = cx.debug_bounds(control_id).unwrap();
        assert!(
            control.left() >= row.left() && control.right() <= row.right(),
            "{control_id} sits inside the row's trailing edge: {control:?} in {row:?}"
        );
        (
            row.size,
            title.top() - row.top(),
            title.left() - row.left(),
            description.top() - row.top(),
            row.right() - control.right(),
            control.top() - row.top(),
        )
    });
    assert_eq!(
        shapes[0], shapes[1],
        "a catalogued row and a data row take one layout"
    );
}

/// The catalog decides whether a description is drawn; the layout only draws
/// what the entry lookup hands it.
#[gpui::test]
fn a_catalogued_row_draws_a_description_only_where_its_entry_has_one(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Rows);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("status-network-quality-description")
            .is_some(),
        "the entry's description is drawn"
    );
    assert!(
        cx.debug_bounds("status-theme-description").is_none(),
        "an entry with no description draws none"
    );
}

/// A source tag is part of the title line, inside the row and centred on it.
#[gpui::test]
fn a_source_tag_stays_on_the_title_line(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Rows);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let row = cx.debug_bounds("tagged-row").unwrap();
    let title = cx.debug_bounds("tagged-row-title").unwrap();
    let tag = cx.debug_bounds("tagged-row-tag").unwrap();
    assert!(
        tag.left() >= row.left() && tag.right() <= row.right(),
        "{tag:?} inside {row:?}"
    );
    let middle = tag.center().y;
    assert!(
        middle >= title.top() && middle <= title.bottom(),
        "{tag:?} on the title line {title:?}"
    );
}

/// A disabled row replaces its description with its reason, and the screen
/// reader reads the reason as the group's help, not the description it hides.
#[gpui::test]
fn a_disabled_row_announces_its_reason_in_place_of_its_description(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Rows);
    cx.simulate_accessibility_activation();
    let tree = drawn_tree(cx);
    let disabled = node_labelled(&tree, "Disabled");
    assert!(disabled.contains("\"role\": \"Group\""), "{disabled}");
    assert!(
        disabled.contains("\"description\": \"Read-only here\""),
        "{disabled}"
    );
    assert!(
        !disabled.contains("\"description\": \"Original\""),
        "{disabled}"
    );
}
