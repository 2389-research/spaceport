//! The state a screen reader reads off a control comes from the node the
//! element builds: its role, its name, its actions and whether it is expanded.
//! These tests read that node back out of GPUI's accessibility tree, before and
//! after a toggle, and check a listener's update reaches the view it names.
//!
//! What they cannot read is AccessKit's `disabled` flag. GPUI prints role,
//! actions, label and expansion for each node, but no disabled state, and
//! nothing on our side drops an action either: a screen reader over a real
//! window is still what proves an unavailable control says so and offers
//! nothing.

use super::*;
use gpui::{FocusHandle, Role, TestAppContext, VisualTestContext, div, prelude::*, px};
use std::{cell::Cell, rc::Rc};

/// One row of each kind these helpers are asked for: an available control, one
/// that is not, and a section that folds. Each row binds a click, and the
/// section binds the same toggle its Expand and Collapse actions run.
struct Harness {
    collapsed: Rc<Cell<bool>>,
    focus: FocusHandle,
    toggles: Rc<Cell<u8>>,
}

impl Harness {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            collapsed: Rc::new(Cell::new(true)),
            focus: cx.focus_handle(),
            toggles: Rc::new(Cell::new(0)),
        }
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let collapsed = self.collapsed.clone();
        let flip = move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
            collapsed.set(!collapsed.get());
            this.toggles.set(this.toggles.get() + 1);
            cx.notify();
        };
        let fold_click = {
            let flip = flip.clone();
            cx.listener(move |this, _, window, cx| flip(this, window, cx))
        };
        let row = |id: &'static str, name: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.to_owned())
                .role(Role::Button)
                .aria_label(name)
                .w(px(200.))
                .h(px(24.))
                .on_click(|_, _, _| {})
        };
        let section = expandable(
            row("worktrees", "Worktrees")
                .track_focus(&self.focus)
                .on_click(fold_click),
            !self.collapsed.get(),
            view,
            flip,
        );
        div()
            .size(px(300.))
            .child(disabled(row("reload", "Reload"), false))
            .child(disabled(row("remove", "Remove"), true))
            .child(section)
    }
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

/// Each node of `tree`, as the text from its own id to the next node's. GPUI
/// prints the tree as JSON and gives every node an `accesskit_id`, so splitting
/// on that id keeps one node's fields from being read as another's.
fn nodes(tree: &str) -> impl Iterator<Item = &str> {
    tree.split("\"accesskit_id\": \"").skip(1)
}

/// The one node of `tree` that a listener hears as `name`. Two nodes of one
/// name are two announcements of it.
fn named<'a>(tree: &'a str, name: &str) -> &'a str {
    let label = format!("\"label\": \"{name}\"");
    let found = nodes(tree)
        .filter(|node| node.contains(&label))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{name} is announced {} times", found.len());
    found[0]
}

/// A node's own id, which stays put while the state on it changes.
fn node_id(node: &str) -> &str {
    node.split('"').next().unwrap_or_default()
}

/// The actions the tree offers on one node.
fn actions(node: &str) -> Vec<&str> {
    let Some(list) = node
        .split("\"on_action\": [")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
    else {
        return Vec::new();
    };
    list.split('"').skip(1).step_by(2).collect()
}

#[gpui::test]
fn a_control_reads_the_same_whether_it_is_available_or_not(cx: &mut TestAppContext) {
    let (_view, cx) = cx.add_window_view(|_, cx| Harness::new(cx));
    cx.simulate_accessibility_activation();
    let tree = drawn_tree(cx);

    for name in ["Reload", "Remove"] {
        let node = named(&tree, name);
        assert!(node.contains("\"role\": \"Button\""), "{name}: {node}");
        // The name sits on the row itself, so one stop says one thing: no
        // built node repeats it, which a screen reader would read twice.
        assert!(!node.contains("\"children\""), "{name} adds a node: {node}");
        // Suppressing these is the platform's, once it reads the flag, so the
        // control keeps the action its caller bound.
        assert_eq!(actions(node), ["Click"], "{name}");
    }
}

#[gpui::test]
fn a_folding_section_moves_the_state_a_listener_reads_on_one_node(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Harness::new(cx));
    let focus = view.read_with(cx, |harness, _| harness.focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    cx.simulate_accessibility_activation();

    let before = drawn_tree(cx);
    let folded = named(&before, "Worktrees");
    assert!(folded.contains("\"expanded\": false"), "{folded}");
    // AccessKit asks for the action that changes the state, so both toggle.
    assert_eq!(actions(folded), ["Click", "Focus", "Collapse", "Expand"]);
    // One focus target, and it is the named row, so its stop says its own name.
    assert!(!before.contains("\"gpui_focus\": null"), "{before}");
    assert_eq!(
        nodes(&before)
            .filter(|node| actions(node).contains(&"Focus"))
            .count(),
        1,
        "{before}"
    );

    let row = cx
        .debug_bounds("worktrees")
        .unwrap_or_else(|| panic!("no row to click"));
    cx.simulate_click(row.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |harness, _| harness.toggles.get()), 1);

    let after = drawn_tree(cx);
    let open = named(&after, "Worktrees");
    assert!(open.contains("\"expanded\": true"), "{open}");
    // The same node, updated with the new state, not a second folded row.
    assert_eq!(node_id(open), node_id(folded), "one node, before and after");
    assert_eq!(actions(open), actions(folded));
}

#[gpui::test]
fn a_listener_updates_the_view_that_is_still_there(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Harness::new(cx));
    let mut listener = update(view.downgrade(), |harness, window, cx| {
        window.refresh();
        harness.toggles.set(harness.toggles.get() + 1);
        cx.notify();
    });
    cx.update(|window, cx| listener(None, window, cx));
    assert_eq!(view.read_with(cx, |harness, _| harness.toggles.get()), 1);

    // A closed menu's listener runs against nothing, and must not panic.
    let closed = cx.update(|_, cx| cx.new(Harness::new));
    let gone = closed.downgrade();
    cx.update(|_, _| drop(closed));
    let ran = Rc::new(Cell::new(false));
    let mut listener = {
        let ran = ran.clone();
        update(gone, move |_, _, _| ran.set(true))
    };
    cx.update(|window, cx| listener(None, window, cx));
    assert!(!ran.get());
}
