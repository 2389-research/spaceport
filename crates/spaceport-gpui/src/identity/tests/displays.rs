// ABOUTME: Pins the two display lists: what each size states, and that it states resolved facts.
// ABOUTME: Both lists read one commit, so changing size repaints rather than resolving again.
use super::*;

use display::{Density, Display, Role};
use fixtures::{FIRST, commit};

/// The identity one owner shows in a window: the project, the machine, the tab
/// the sidebar numbers it and the code ID-02 gave it.
fn prepared() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"))
}

/// The roles of `line`, in painting order.
fn roles(display: &Display) -> Vec<Role> {
    display.line.iter().map(|part| part.role).collect()
}

/// The text that states `role` in `display`.
fn text(display: &Display, role: Role) -> Option<&str> {
    display
        .line
        .iter()
        .find(|part| part.role == role)
        .map(|part| part.text.as_str())
}

#[test]
fn the_expanded_plate_states_the_project_above_the_host_and_the_ordinal() {
    let identity = prepared();
    let display = Display::of(&identity, Density::Expanded, false);
    assert_eq!(display.project.as_deref(), Some("Sidebar rewrite"));
    assert_eq!(roles(&display), vec![Role::Host, Role::Ordinal, Role::Code]);
    assert_eq!(text(&display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&display, Role::Ordinal), Some("#3"));
    assert_eq!(text(&display, Role::Code), Some("KJ"));
}

#[test]
fn the_folded_tab_states_the_initials_before_the_host_and_keeps_the_code() {
    let identity = prepared();
    let display = Display::of(&identity, Density::Tab, false);
    assert_eq!(
        display.project, None,
        "a title card is never shrunk into a tab"
    );
    assert_eq!(
        roles(&display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&display, Role::Initials), Some("SR"));
    assert_eq!(text(&display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&display, Role::Code), Some("KJ"));
}

#[test]
fn a_density_change_repaints_the_same_resolved_facts() {
    let identity = prepared();
    let expanded = Display::of(&identity, Density::Expanded, false);
    let folded = Display::of(&identity, Density::Tab, false);
    assert_eq!(expanded.commit, folded.commit);
    assert_eq!(expanded.commit.slot, identity.slot);
    assert_eq!(text(&expanded, Role::Host), text(&folded, Role::Host));
    assert_eq!(text(&expanded, Role::Ordinal), text(&folded, Role::Ordinal));
    assert_eq!(text(&expanded, Role::Code), text(&folded, Role::Code));
}

#[test]
fn a_label_without_a_tab_or_a_code_states_neither() {
    let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", None, None);
    for density in [Density::Expanded, Density::Tab] {
        let display = Display::of(&identity, density, false);
        assert_eq!(text(&display, Role::Ordinal), None, "{density:?}");
        assert_eq!(text(&display, Role::Code), None, "{density:?}");
        assert!(roles(&display).contains(&Role::Host), "{density:?}");
    }
}

#[test]
fn each_density_carries_the_published_geometry() {
    let expanded = Density::Expanded.metrics();
    assert_eq!(expanded.width, 283.);
    assert_eq!(expanded.height, 78.);
    assert_eq!(expanded.inset, 14.);
    assert_eq!(expanded.corners_left, 13.);
    assert_eq!(expanded.corners_right, 13.);
    assert_eq!(expanded.corners_bottom_right, 13.);
    assert_eq!(expanded.mark, 49.);
    assert_eq!(expanded.narrowest, expanded.widest);
    let tab = Density::Tab.metrics();
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!(tab.widest, 240.);
    assert_eq!(tab.narrowest, 112.);
    assert_eq!(tab.mark, 19.);
    assert_eq!(tab.corners_bottom_right, tab.corners_right);
}

#[test]
fn a_right_to_left_interface_composes_the_same_list_mirrored() {
    let identity = prepared();
    let left = Display::of(&identity, Density::Tab, false);
    let right = Display::of(&identity, Density::Tab, true);
    assert_eq!(left.line, right.line);
    assert!(!left.rtl);
    assert!(right.rtl);
}
