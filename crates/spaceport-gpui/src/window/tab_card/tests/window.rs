// ABOUTME: Drives a tab's card through the drawn window with a real pointer and keys.
// ABOUTME: Passes each poll its own time, so the rest never waits on a clock.
use super::*;
use crate::{
    config::TabLayoutMode,
    controls::Command,
    sidebar::layout_tests::{fixture_window, full_draw},
};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size};
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};
use std::{sync::Arc, time::Duration};

/// A strip of three tabs: `w1:t1` with two panes, `lone` with one bare shell
/// and `pair` with two.
fn strip(
    cx: &mut TestAppContext,
    mode: TabLayoutMode,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    strip_in(cx, mode, fixture_window)
}

fn strip_in(
    cx: &mut TestAppContext,
    mode: TabLayoutMode,
    fixture: fn(&mut Window, &mut Context<SpaceportWindow>) -> SpaceportWindow,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        let mut view = fixture(window, cx);
        view.active = true;
        view.config.tab_layout = mode;
        view.live.status = crate::state::ConnectionStatus::Connected;
        let mut snapshot: ClientShellSnapshot = serde_json::from_str(include_str!(
            "../../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
        ))
        .unwrap();
        let first = snapshot.panes[0].clone();
        for (tab, pane) in [
            ("w1:t1", "w1:p2"),
            ("lone", "lone:p1"),
            ("pair", "pair:p1"),
            ("pair", "pair:p2"),
        ] {
            if !snapshot.tabs.iter().any(|known| known.tab_id == tab) {
                let mut added = snapshot.tabs[0].clone();
                added.tab_id = tab.into();
                added.label = format!("{tab} tab");
                added.focused = false;
                added.agent_status = AgentStatus::Unknown;
                snapshot.tabs.push(added);
            }
            let mut added = first.clone();
            added.pane_id = pane.into();
            added.tab_id = tab.into();
            added.label = None;
            added.cwd = Some("/work/docs".into());
            added.focused = false;
            snapshot.panes.push(added);
        }
        view.live.snapshot = Some(Arc::new(snapshot));
        view
    });
    cx.simulate_resize(size(px(1400.), px(700.)));
    for _ in 0..2 {
        draw(cx);
        view.update(cx, |view, _| view.settle_tabs());
    }
    draw(cx);
    (view, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

fn middle(cx: &mut VisualTestContext, selector: &'static str) -> Point<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
        .center()
}

/// One tick of the window, `later` milliseconds from now.
fn poll(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, later: u64) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let now = Instant::now() + Duration::from_millis(later);
            view.poll_tab_card(now, window, cx);
        });
    });
    draw(cx);
}

/// Brings the pointer to `at` from off the strip and rests it there.
fn rest_on(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(point(px(900.), px(600.)), None, Modifiers::default());
    poll(view, cx, 0);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    poll(view, cx, 0);
    poll(view, cx, 5_000);
}

fn shown(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<CardTab> {
    view.read_with(cx, |view, _| {
        view.tab_cards.open.as_ref().map(|open| open.tab.clone())
    })
}

fn herdr(id: &str) -> Option<CardTab> {
    Some(CardTab::Herdr(id.into()))
}

#[gpui::test]
fn resting_on_a_tab_lists_its_panes_and_leaves_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    view.update_in(cx, |view, window, cx| window.focus(&view.focus, cx));
    let tab = middle(cx, "tab-pair");
    rest_on(&view, cx, tab);
    assert_eq!(shown(&view, cx), herdr("pair"));
    let card = cx.debug_bounds("tab-card").unwrap();
    let strip = cx.debug_bounds("tab-pair").unwrap();
    assert!(card.top() >= strip.bottom(), "the card hangs below its tab");
    assert!(cx.debug_bounds("tab-card-row-1").is_some());
    assert!(cx.debug_bounds("tab-card-row-2").is_none());
    assert!(cx.debug_bounds("tab-card-folder-0").is_some());
    cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
}

#[gpui::test]
fn a_lone_shell_and_a_close_button_open_nothing(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    let lone = middle(cx, "tab-lone");
    rest_on(&view, cx, lone);
    assert_eq!(shown(&view, cx), None);
    let close = view.read_with(cx, |view, _| {
        let tab = view.tab_cards.spots.of(&herdr("pair").unwrap()).unwrap();
        let closes = view.tab_cards.spots.closes.borrow();
        closes
            .iter()
            .find(|close| tab.bounds.contains(&close.center()))
            .map(|close| close.center())
    });
    rest_on(&view, cx, close.unwrap());
    assert_eq!(shown(&view, cx), None);
}

/// Reaching a tab with no card closes the one that was open.
#[gpui::test]
fn moving_to_a_lone_shell_closes_the_card(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    let pair = middle(cx, "tab-pair");
    let lone = middle(cx, "tab-lone");
    rest_on(&view, cx, pair);
    assert_eq!(shown(&view, cx), herdr("pair"));
    cx.simulate_mouse_move(point(lone.x, pair.y), None, Modifiers::default());
    poll(&view, cx, 6_000);
    assert_eq!(shown(&view, cx), None);
}

#[gpui::test]
fn typing_closes_the_card_until_the_pointer_returns(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    view.update_in(cx, |view, window, cx| window.focus(&view.focus, cx));
    let tab = middle(cx, "tab-pair");
    for key in ["a", "escape"] {
        rest_on(&view, cx, tab);
        assert_eq!(shown(&view, cx), herdr("pair"), "{key}");
        cx.simulate_keystrokes(key);
        assert_eq!(shown(&view, cx), None, "{key}");
        poll(&view, cx, 20_000);
        assert_eq!(shown(&view, cx), None, "{key}");
    }
}

#[gpui::test]
fn a_press_on_the_tab_closes_the_card(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    let tab = middle(cx, "tab-pair");
    for button in [MouseButton::Left, MouseButton::Right] {
        rest_on(&view, cx, tab);
        assert_eq!(shown(&view, cx), herdr("pair"), "{button:?}");
        cx.simulate_mouse_down(tab, button, Modifiers::default());
        assert_eq!(shown(&view, cx), None, "{button:?}");
        cx.simulate_mouse_up(tab, button, Modifiers::default());
        view.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
        draw(cx);
    }
}

/// A pane that goes away under the pointer keeps its row and says so, and
/// choosing it explains itself instead of opening a neighbor.
#[gpui::test]
fn a_closed_pane_keeps_its_row_and_refuses(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    let tab = middle(cx, "tab-pair");
    rest_on(&view, cx, tab);
    view.update(cx, |view, _| {
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        snapshot.panes.retain(|pane| pane.pane_id != "pair:p1");
    });
    let row = middle(cx, "tab-card-row-0");
    cx.simulate_mouse_move(row, None, Modifiers::default());
    poll(&view, cx, 5_000);
    view.read_with(cx, |view, _| {
        let rows = &view.tab_cards.open.as_ref().unwrap().contents.rows;
        assert_eq!(
            rows.iter().map(|row| row.closed).collect::<Vec<_>>(),
            [true, false]
        );
    });
    cx.simulate_click(row, Modifiers::default());
    assert_eq!(shown(&view, cx), None);
    view.read_with(cx, |view, _| {
        let flash = view.flash.clone().map(|(flash, _)| flash);
        assert_eq!(flash, Some(Flash::warning(fl!("tab-card-pane-closed"))));
    });
}

/// Another connection reuses the same IDs for other panes.
#[gpui::test]
fn a_new_connection_closes_the_card(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    let tab = middle(cx, "tab-pair");
    rest_on(&view, cx, tab);
    view.update(cx, |view, _| view.endpoints[0].generation += 1);
    poll(&view, cx, 5_000);
    assert_eq!(shown(&view, cx), None);
}

/// The keyboard's menu lists even a lone shell, keeps its row through a
/// pointer elsewhere, and gives the terminal its keys back.
#[gpui::test]
fn the_command_lists_the_shown_tabs_panes_for_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    view.update_in(cx, |view, window, cx| {
        window.focus(&view.focus, cx);
        view.command(Command::ShowTabPanes, window, cx);
    });
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::TabPanes))
    });
    assert!(cx.debug_bounds("tab-card-row-0").is_some());
    let selected = |view: &SpaceportWindow| view.tab_cards.open.as_ref().unwrap().selected;
    cx.simulate_keystrokes("down");
    view.read_with(cx, |view, _| assert_eq!(selected(view), 1));
    cx.simulate_keystrokes("down");
    view.read_with(cx, |view, _| assert_eq!(selected(view), 0));
    cx.simulate_mouse_move(point(px(900.), px(600.)), None, Modifiers::default());
    poll(&view, cx, 9_000);
    assert!(shown(&view, cx).is_some());
    cx.simulate_keystrokes("escape");
    assert_eq!(shown(&view, cx), None);
    cx.update(|window, cx| {
        assert!(view.read(cx).menu.page.is_none());
        assert!(view.read(cx).focus.is_focused(window));
    });
}

/// Compact names an unselected tab only by its tooltip, which a card already
/// does; a tab with no card keeps it.
#[gpui::test]
fn compact_drops_the_tooltip_only_where_a_card_opens(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::Compact);
    view.read_with(cx, |view, cx| {
        for (id, card) in [("pair", true), ("lone", false)] {
            let tab = CardTab::Herdr(id.into());
            assert_eq!(view.replaces_tooltip(&tab, cx), card, "{id}");
        }
    });
}

/// Over a strip at the window's foot the card has no room below its tab.
#[gpui::test]
fn a_card_opens_upward_from_a_bottom_strip(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    view.update(cx, |view, cx| {
        let shared =
            crate::herdr_settings::Settings::parse_text("[ui]\ntab_bar_position = 'bottom'");
        view.settings.shared = Some(shared.unwrap());
        cx.notify();
    });
    draw(cx);
    draw(cx);
    let tab = middle(cx, "tab-pair");
    rest_on(&view, cx, tab);
    let card = cx.debug_bounds("tab-card").unwrap();
    let strip = cx.debug_bounds("tab-pair").unwrap();
    assert!(card.bottom() <= strip.top(), "{card:?} {strip:?}");
    // The way up to it crosses the gap without closing it.
    cx.simulate_mouse_move(card.center(), None, Modifiers::default());
    poll(&view, cx, 30_000);
    assert_eq!(shown(&view, cx), herdr("pair"));
}

/// Choosing a herdr-core pane shows its tab with that pane in use.
#[cfg(unix)]
#[gpui::test]
fn a_core_row_opens_its_exact_pane(cx: &mut TestAppContext) {
    let (view, cx) = strip_in(
        cx,
        TabLayoutMode::default(),
        crate::sidebar::layout_tests::fixture_core_window,
    );
    let id = |id: &str| spaceport_backend::TerminalId::new(id).unwrap();
    let mut panes = spaceport_panes::Panes::single(id("one"));
    panes
        .split(&id("one"), spaceport_panes::Axis::Row, id("two"))
        .unwrap();
    let tab = view.update(cx, |view, cx| {
        let (scope, workspace) = view.active_browser_key(cx).unwrap();
        let location = Location::CoreTerminal {
            name: None,
            observe: false,
            panes: panes.clone(),
        };
        let tab = crate::browser::Store::update(cx, |store| {
            store.open(scope, &workspace, Some(location), None)
        });
        view.core_terminals
            .adopt_for_test(tab.unwrap(), &panes, Vec::new());
        tab.unwrap()
    });
    for _ in 0..2 {
        draw(cx);
        view.update(cx, |view, _| view.settle_tabs());
    }
    draw(cx);
    let at = view.read_with(cx, |view, _| {
        let spot = view.tab_cards.spots.of(&CardTab::Page(tab));
        spot.unwrap().bounds.center()
    });
    rest_on(&view, cx, at);
    assert_eq!(shown(&view, cx), Some(CardTab::Page(tab)));
    view.update_in(cx, |view, window, cx| view.open_card_row(1, window, cx));
    view.read_with(cx, |view, _| {
        assert_eq!(view.core_terminals.active_pane(tab), Some(&id("two")));
    });
}

/// Gives `pair` enough panes to outgrow the card.
fn crowd(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update(cx, |view, _| {
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        let pane = snapshot.panes.last().unwrap().clone();
        for index in 3..40 {
            let mut pane = pane.clone();
            pane.pane_id = format!("pair:p{index}");
            snapshot.panes.push(pane);
        }
    });
}

#[gpui::test]
fn the_foot_of_a_scrolled_card_still_belongs_to_it(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    crowd(&view, cx);
    let tab = middle(cx, "tab-pair");
    rest_on(&view, cx, tab);
    view.read_with(cx, |view, _| {
        let scroll = &view.tab_cards.scroll;
        scroll.set_offset(point(px(0.), px(-150.)));
    });
    draw(cx);
    let rows = cx.debug_bounds("tab-card-rows").unwrap();
    let foot = point(rows.center().x, rows.bottom() - px(20.));
    cx.simulate_mouse_move(foot, None, Modifiers::default());
    poll(&view, cx, 9_000);
    assert_eq!(shown(&view, cx), herdr("pair"));
    cx.simulate_mouse_down(foot, MouseButton::Left, Modifiers::default());
    assert_eq!(
        shown(&view, cx),
        herdr("pair"),
        "a press inside is the row's"
    );
}

#[gpui::test]
fn the_keyboard_scrolls_its_row_into_view(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    crowd(&view, cx);
    view.update_in(cx, |view, window, cx| {
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        for pane in &mut snapshot.panes {
            pane.tab_id = "w1:t1".into();
        }
        view.command(Command::ShowTabPanes, window, cx);
    });
    draw(cx);
    cx.simulate_keystrokes("end");
    draw(cx);
    draw(cx);
    let list = cx.debug_bounds("tab-card-rows").unwrap();
    let last = view.read_with(cx, |view, _| view.tab_cards.open.as_ref().unwrap().selected);
    let row = cx
        .debug_bounds(Box::leak(format!("tab-card-row-{last}").into_boxed_str()))
        .unwrap();
    assert!(row.bottom() <= list.bottom() + px(1.), "{row:?} {list:?}");
    assert!(row.top() >= list.top(), "{row:?} {list:?}");
}

/// Its tab going away takes the keyboard's menu with it.
#[gpui::test]
fn the_menu_closes_with_its_tab(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    view.update_in(cx, |view, window, cx| {
        window.focus(&view.focus, cx);
        view.command(Command::ShowTabPanes, window, cx);
        assert_eq!(view.menu.page, Some(Page::TabPanes));
        view.endpoints[0].generation += 1;
    });
    poll(&view, cx, 0);
    cx.update(|window, cx| {
        assert_eq!(view.read(cx).menu.page, None);
        assert!(view.read(cx).focus.is_focused(window));
    });
}

/// GPUI hands a bound shortcut to its action before any key listener.
#[gpui::test]
fn a_command_closes_the_card(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    let tab = middle(cx, "tab-pair");
    rest_on(&view, cx, tab);
    assert_eq!(shown(&view, cx), herdr("pair"));
    view.update_in(cx, |view, window, cx| {
        view.command(Command::FocusLeft, window, cx);
    });
    assert_eq!(shown(&view, cx), None);
}

#[gpui::test]
fn the_default_layout_keeps_a_cards_scroll_position(cx: &mut TestAppContext) {
    check_scroll_after_redraw(cx, TabLayoutMode::default());
}

#[gpui::test]
fn compact_keeps_a_cards_scroll_position(cx: &mut TestAppContext) {
    check_scroll_after_redraw(cx, TabLayoutMode::Compact);
}

fn check_scroll_after_redraw(cx: &mut TestAppContext, layout: TabLayoutMode) {
    let (view, cx) = strip(cx, layout);
    crowd(&view, cx);
    let tab = middle(cx, "tab-pair");
    rest_on(&view, cx, tab);
    assert_eq!(shown(&view, cx), herdr("pair"));
    view.update(cx, |view, cx| {
        view.tab_cards.scroll.set_offset(point(px(0.), px(-150.)));
        cx.notify();
    });
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.tab_cards.scroll.offset().y,
            px(-150.),
            "the card lost its scroll position on redraw"
        );
    });
}

/// A press that began anywhere else, such as a selection in a herdr-core or
/// Rex pane or a sidebar being resized, only passes over the tabs.
#[gpui::test]
fn a_held_button_opens_no_card_and_neither_does_letting_go(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    let tab = middle(cx, "tab-pair");
    let elsewhere = point(px(900.), px(600.));
    for button in [MouseButton::Left, MouseButton::Right] {
        cx.simulate_mouse_move(elsewhere, None, Modifiers::default());
        poll(&view, cx, 0);
        cx.simulate_mouse_down(elsewhere, button, Modifiers::default());
        // Whatever took the press keeps it to itself.
        view.update(cx, |view, _| view.terminal_mouse = None);
        cx.simulate_mouse_move(tab, Some(button), Modifiers::default());
        poll(&view, cx, 0);
        poll(&view, cx, 5_000);
        assert_eq!(shown(&view, cx), None, "{button:?} held");
        cx.simulate_mouse_up(tab, button, Modifiers::default());
        poll(&view, cx, 10_000);
        poll(&view, cx, 20_000);
        assert_eq!(shown(&view, cx), None, "{button:?} released");
    }
    rest_on(&view, cx, tab);
    assert_eq!(shown(&view, cx), herdr("pair"), "a new rest opens it");
}

/// A release outside the window may never arrive, so a move with no button
/// down ends the press as well.
#[gpui::test]
fn a_lost_release_does_not_keep_cards_shut(cx: &mut TestAppContext) {
    let (view, cx) = strip(cx, TabLayoutMode::default());
    let tab = middle(cx, "tab-pair");
    let elsewhere = point(px(900.), px(600.));
    cx.simulate_mouse_down(elsewhere, MouseButton::Left, Modifiers::default());
    view.update(cx, |view, _| view.terminal_mouse = None);
    rest_on(&view, cx, tab);
    assert_eq!(shown(&view, cx), herdr("pair"));
}
