//! The version and its copy affordance: the version alone reaches the
//! clipboard, and what came of the copy is said in the row's own words, in the
//! line it already had.

use super::*;
use crate::about::session::Copy;

/// Every row of the document, in the order the box says them.
const ROWS: [&str; 15] = [
    "about-name",
    "about-version",
    "about-publisher",
    "about-repository",
    "about-summary",
    "about-upstream-credits",
    "about-unaffiliated",
    "about-website",
    "about-upstream-repository",
    "about-modifications",
    "about-original-copyright",
    "about-license",
    "about-notices",
    "about-greets",
    "about-close",
];

/// The bounds of `selector` on the frame just drawn.
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// Every row's bounds, to prove a copy moved nothing.
fn rows(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    ROWS.iter().map(|row| bounds(cx, row)).collect()
}

/// The box, drawn on the ordinary route at the reference's size.
fn draw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The version alone is copied, and the row says so in the line it already
/// took: no other row moves, and the accessible name says what happened rather
/// than offering the action again.
#[gpui::test]
fn the_version_copies_and_says_so_without_moving_a_row(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let before = rows(cx);
    let version = bounds(cx, "about-version");
    cx.simulate_click(version.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(crate::APP_VERSION),
        "the version alone is copied"
    );
    view.read_with(cx, |view, _| assert_eq!(view.about.copy, Copy::Copied));
    assert_eq!(rows(cx), before, "a copy moved a row");
}

/// A clipboard that refuses the write leaves the version on screen to be
/// selected instead: the row says what failed, the state is recorded, and
/// nothing moves.
#[gpui::test]
fn a_refused_copy_marks_the_version_and_moves_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let before = rows(cx);
    view.update(cx, |view, cx| {
        let outcome = view.about.copy(crate::APP_VERSION, |_| false);
        assert_eq!(outcome, Copy::Failed);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| assert_eq!(view.about.copy, Copy::Failed));
    assert_eq!(rows(cx), before, "a refused copy moved a row");

    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    let says = crate::i18n::fl!("about-version-copy-failed", version = crate::APP_VERSION);
    assert!(
        tree.contains(says.as_str()),
        "the version is not announced as failed to copy"
    );
}

/// The row the copy affordance is on announces the action, and announces the
/// result once there is one: a screen reader is never told "copy" twice the
/// same way.
#[gpui::test]
fn the_version_announces_the_action_then_its_result(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let action = crate::i18n::fl!("about-copy-version", version = crate::APP_VERSION);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    assert!(tree.contains(action.as_str()), "{action} is not announced");

    let version = bounds(cx, "about-version");
    cx.simulate_click(version.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let copied = crate::i18n::fl!("about-version-copied", version = crate::APP_VERSION);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    assert!(tree.contains(copied.as_str()), "{copied} is not announced");
    assert!(
        !tree.contains(action.as_str()),
        "a copied version still offers the copy"
    );
}
