use super::*;

/// The find commands' own shortcuts step the same way the bar's keys do: the
/// shift goes to the newer match, as Shift-Enter and Down do.
#[gpui::test]
fn the_find_shortcuts_step_to_the_newer_and_older_matches(cx: &mut TestAppContext) {
    let (view, mut peer, cx) = open(cx, &["pane.copy_search", "pane.scroll"]);
    cx.update(|_, cx| crate::bind_keys(cx));
    find(&view, cx);
    cx.simulate_keystrokes("x");
    let first = next_request(&mut peer);
    // Every match is on screen, so the answer moves the view nowhere and the
    // connection is free for the next search.
    answer(
        &view,
        &mut peer,
        cx,
        &first,
        matches(&[(110, 0, 1), (115, 0, 1), (120, 0, 1)], 1, 1, 3),
    );
    let keys = |command| {
        spaceport_keymap::Keymap::default()
            .primary(command)
            .to_owned()
    };

    cx.simulate_keystrokes(&keys(Command::FindPrevious));
    let newer = next_request(&mut peer);
    assert_eq!(newer["method"], "pane.copy_search");
    assert_eq!(newer["params"]["direction"], "forward");
    answer(
        &view,
        &mut peer,
        cx,
        &newer,
        matches(&[(110, 0, 1), (115, 0, 1), (120, 0, 1)], 2, 2, 3),
    );

    cx.simulate_keystrokes(&keys(Command::FindNext));
    let older = next_request(&mut peer);
    assert_eq!(older["method"], "pane.copy_search");
    assert_eq!(older["params"]["direction"], "backward");
}
