//! The Theme page grid's keys: the row they land on, the row they leave
//! alone, and the field they leave the typing in.
use super::*;

/// Puts the keys in the browser's field and draws the frame they travel
/// through, the way opening the page does.
fn open_page(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let focus = view.read(cx).themes.search.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// A grid key as the field in front of it delivers one.
fn press_key(
    view: &mut SettingsWindow,
    window: &mut Window,
    cx: &mut Context<SettingsWindow>,
    key: &str,
) {
    view.theme_browser_key(
        &KeyDownEvent {
            keystroke: spaceport_keymap::parse_keystroke(key).unwrap(),
            is_held: false,
            prefer_character_input: false,
        },
        window,
        cx,
    );
}

/// The draft the page shows and the theme it would save: what a key must not
/// move unless it takes a row.
fn standing(
    view: &Entity<SettingsWindow>,
    cx: &mut VisualTestContext,
) -> (Option<Choice>, String, Theme) {
    view.read_with(cx, |view, _| {
        (
            view.theme_intent
                .as_ref()
                .map(|intent| intent.choice.clone()),
            view.config.theme.clone(),
            view.theme.clone(),
        )
    })
}

#[gpui::test]
fn the_opened_grid_starts_on_a_row_its_keys_can_take(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture);
    open_page(&view, &mut cx);
    let columns = view.read_with(cx, |view, _| {
        assert_eq!(view.themes.selected, Some(0));
        view.themes.grid.columns
    });
    cx.simulate_keystrokes("down");
    view.read_with(cx, |view, _| {
        assert_eq!(view.themes.selected, Some(columns))
    });
}

#[gpui::test]
fn a_step_stops_at_the_edges_of_the_listing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.themes.names = vec!["Nord".into(), "Dracula".into(), "Solarized".into()];
            view.themes.sources.herdr = false;
            view.themes.filter(None);
            // Dracula, Nord, Solarized: one row across every width.
            press_key(view, window, cx, "up");
            assert_eq!(view.themes.selected, Some(0));
            press_key(view, window, cx, "down");
            press_key(view, window, cx, "down");
            assert_eq!(view.themes.selected, Some(2), "the last row is the end");
            press_key(view, window, cx, "up");
            press_key(view, window, cx, "up");
            assert_eq!(view.themes.selected, Some(0), "the first row is the end");
        });
    });
}

#[gpui::test]
fn escape_dismisses_the_query_without_taking_a_theme(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture);
    open_page(&view, &mut cx);
    view.update(cx, |view, cx| {
        view.themes
            .search
            .update(cx, |search, cx| search.set_text_selected("catalog 399", cx));
    });
    cx.run_until_parked();
    cx.update(|window, cx| view.update(cx, |view, cx| press_key(view, window, cx, "enter")));
    let before = standing(&view, &mut cx);
    assert!(before.0.is_some(), "a picked row leaves a draft to keep");
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |view, cx| {
        assert_eq!(view.themes.search.read(cx).text(), "");
        assert_eq!(view.themes.query, "");
        assert_eq!(view.themes.selected, Some(0));
        assert_eq!(
            view.theme_intent
                .as_ref()
                .map(|intent| intent.choice.clone()),
            before.0,
            "dismissing the query drafts nothing"
        );
        assert_eq!(view.config.theme, before.1);
        assert_eq!(view.theme, before.2);
        assert!(!view.persistence.saving());
    });
}

#[gpui::test]
fn enter_takes_the_row_shown_and_leaves_the_keys_in_the_field(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture);
    open_page(&view, &mut cx);
    view.update(cx, |view, _| {
        view.themes.sources.herdr = false;
        view.themes.filter(None);
    });
    cx.simulate_keystrokes("down down enter");
    cx.update(|window, cx| {
        view.read_with(cx, |view, cx| {
            assert!(view.themes.search.read(cx).focus.is_focused(window));
            let taken = view.themes.grid.columns * 2;
            assert_eq!(view.themes.selected, Some(taken));
            assert_eq!(
                view.theme_intent
                    .as_ref()
                    .map(|intent| intent.choice.clone()),
                view.themes.filtered.get(taken).cloned()
            );
        })
    });
}

#[gpui::test]
fn a_narrower_query_leaves_the_keys_on_its_own_rows(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture);
    open_page(&view, &mut cx);
    view.update(cx, |view, cx| {
        view.themes
            .search
            .update(cx, |search, cx| search.set_text_selected("catalog 399", cx));
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert_eq!(view.themes.filtered.len(), 1);
            // What a listing that shrank under the selection leaves behind.
            view.themes.selected = Some(399);
            press_key(view, window, cx, "up");
            press_key(view, window, cx, "enter");
            assert_eq!(
                view.themes.selected,
                Some(399),
                "a step never leaves the listing"
            );
            assert!(
                view.theme_intent.is_none(),
                "a key that lands nowhere takes nothing"
            );
            press_key(view, window, cx, "down");
            assert_eq!(view.themes.selected, Some(0));
            let intent = view.theme_intent.as_ref().map(|intent| &intent.choice);
            assert_eq!(
                intent.map(|choice| choice.name.as_str()),
                Some("Catalog 399")
            );
            assert_eq!(intent.map(|choice| choice.scope), Some(Scope::App));
        });
    });
}
