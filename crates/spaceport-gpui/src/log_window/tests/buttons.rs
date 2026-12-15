//! The console's four header buttons, drawn by the kit's button: their
//! selectors, one press for one action, the pointer's hover, and the level
//! button's only keyboard activation.
use super::*;

/// A console that is not following the tail, so a press on Follow has one
/// direction to show.
fn console(cx: &mut TestAppContext) -> (Entity<LogWindow>, &mut VisualTestContext) {
    cx.add_window_view(|window, cx| {
        let mut view = LogWindow::new(window, cx);
        view.following = false;
        view
    })
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

#[gpui::test]
fn the_header_buttons_keep_their_selectors_and_their_heights(cx: &mut TestAppContext) {
    let (_view, cx) = console(cx);
    cx.simulate_resize(size(px(1100.), px(650.)));
    cx.run_until_parked();
    draw(cx);

    let follow = cx.debug_bounds("follow").unwrap();
    assert!(follow.size.width > px(0.), "{follow:?}");
    for selector in ["copy", "export"] {
        let bounds = cx.debug_bounds(selector).unwrap();
        assert!(bounds.size.width > px(0.), "{selector}: {bounds:?}");
        assert_eq!(
            bounds.size.height, follow.size.height,
            "{selector} keeps the row's one height"
        );
    }
    // The level button alone carries the border that shows its focus.
    let level = cx.debug_bounds("minimum-level").unwrap();
    assert_eq!(
        level.size.height,
        follow.size.height + px(2.),
        "one border's two pixels, above and below: {level:?}"
    );
}

/// A press is one action: the flag it flips would be back where it started if a
/// press ran its handler twice.
#[gpui::test]
fn one_press_on_follow_flips_the_console_once(cx: &mut TestAppContext) {
    let (view, cx) = console(cx);
    cx.run_until_parked();
    draw(cx);

    let follow = cx.debug_bounds("follow").unwrap();
    cx.simulate_click(follow.center(), Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(view.following, "Resume asks for the tail once")
    });

    draw(cx);
    let follow = cx.debug_bounds("follow").unwrap();
    cx.simulate_click(follow.center(), Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(!view.following, "Pause stops it once")
    });
}

/// Hover is paint, not layout: the fill may change, the box may not.
#[gpui::test]
fn a_hover_over_a_header_button_changes_no_room(cx: &mut TestAppContext) {
    let (_view, cx) = console(cx);
    cx.run_until_parked();
    draw(cx);

    let export = cx.debug_bounds("export").unwrap();
    cx.simulate_mouse_move(export.center(), None, Modifiers::default());
    draw(cx);
    assert_eq!(
        cx.debug_bounds("export").unwrap(),
        export,
        "the hover fill sits inside the same box"
    );
}

/// The level button is the console's one keyboard-reachable control. Opening the
/// menu is idempotent, so the claim a test can make is that one press or one
/// Enter opens the single menu on the filter in force and changes nothing else.
#[gpui::test]
fn the_level_button_opens_its_menu_once_by_pointer_and_by_enter(cx: &mut TestAppContext) {
    let (view, cx) = console(cx);
    cx.run_until_parked();
    draw(cx);

    let level = cx.debug_bounds("minimum-level").unwrap();
    cx.simulate_click(level.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.level_menu,
            Some(0),
            "the menu opens on the minimum in force"
        );
        assert_eq!(
            view.minimum,
            Level::TRACE,
            "opening the menu filters nothing"
        );
    });
    assert!(cx.debug_bounds("level-menu").is_some());

    // Escape leaves the menu and hands focus back to the button.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |view, _| assert!(view.level_menu.is_none()));
    cx.update(|window, cx| assert!(view.read(cx).level_focus.is_focused(window)));

    draw(cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.level_menu, Some(0), "Enter opens the same one menu");
        assert_eq!(view.minimum, Level::TRACE);
    });
    assert!(cx.debug_bounds("level-menu").is_some());
}

/// The last frame's accessibility tree, drawn with accessibility on.
fn a11y_tree(cx: &mut VisualTestContext) -> String {
    draw(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// The words inside a label: Fluent wraps a placeable in bidi isolates, and the
/// tree keeps them.
fn plain(text: &str) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

/// One node of `tree`, from its `accesskit_id` to the next node's.
fn nodes(tree: &str) -> impl Iterator<Item = &str> {
    tree.split("\"accesskit_id\": \"").skip(1)
}

/// The one node a listener hears as `label`; two are two announcements of it.
fn announced<'a>(tree: &'a str, label: &str) -> &'a str {
    let label = format!("\"label\": \"{label}\"");
    let found = nodes(tree)
        .filter(|node| node.contains(&label))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{label} is announced {} times", found.len());
    found[0]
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

/// Each button offers Click. Only the level selector also accepts focus.
#[gpui::test]
fn the_header_buttons_have_distinct_labels_and_only_the_level_takes_focus(cx: &mut TestAppContext) {
    let (_view, cx) = console(cx);
    cx.simulate_accessibility_activation();
    let tree = plain(&a11y_tree(cx));

    let minimum = crate::i18n::fl!("log-window-minimum", level = Level::TRACE.to_string());
    let selector = announced(&tree, &plain(&minimum));
    assert!(selector.contains("\"role\": \"Button\""));
    assert_eq!(actions(selector), ["Click", "Focus"]);

    for label in [
        crate::i18n::fl!("log-window-resume"),
        crate::i18n::fl!("log-window-copy"),
        crate::i18n::fl!("log-window-export"),
    ] {
        let node = announced(&tree, &plain(&label));
        assert!(node.contains("\"role\": \"Button\""), "{label}: {node}");
        assert_eq!(
            actions(node),
            ["Click"],
            "{label} offers one action: {node}"
        );
    }
}
