// ABOUTME: Checks a Rex tab's card in a window: a lost device, and a tab whose pane changes.
// ABOUTME: Publishes a roster to the window's monitor, and connects to nothing.
use super::*;
use crate::{
    controls::Command,
    rex::{Health, Monitor},
    sidebar::layout_tests::fixture_window,
};
use gpui::TestAppContext;

/// A Rex device that lost its connection says so, and still shows the last
/// panes it knew, as its sidebar rows do.
#[gpui::test]
fn a_lost_rex_device_keeps_its_rows_and_opens_them(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(crate::rex::tests::spaces::workspace_sample());
        monitor.session.set_health(Health::Stale);
        monitor.register(cx);
        fixture_window(window, cx)
    });
    view.update_in(cx, |view, window, cx| {
        let observation = Monitor::current(cx).observation.as_ref().unwrap();
        let tab = &observation.spaces[0].tabs[1];
        let last = tab.panes[1].key.clone();
        let rex = rex::RexTab::new(Some("lab"), tab);
        // With no Herdr workspace the window has no layout, only this slot.
        assert_eq!(view.active_group(), None);
        let group = view.group_slots()[0].id;
        view.tab_cards.open = view.card_for(
            Spot {
                bounds: Bounds::default(),
                group,
                tab: CardTab::Rex(rex),
            },
            cx,
        );
        let open = view.tab_cards.open.as_ref().unwrap();
        assert!(open.contents.lost);
        let target = PaneTarget::Rex(Some("lab".into()), last.clone());
        let row = open
            .contents
            .rows
            .iter()
            .position(|row| row.target == target);
        view.open_card_row(row.unwrap(), window, cx);
        assert_eq!(view.rex_pane_key(cx), Some(last));
        view.command(Command::ShowTabPanes, window, cx);
        assert_eq!(view.menu.page, Some(Page::TabPanes));
    });
}

/// The server moving its focus, or closing the pane a tab showed, is not the
/// pointer reaching another tab.
#[gpui::test]
fn a_rex_card_outlives_the_pane_its_tab_showed(cx: &mut TestAppContext) {
    let sample = crate::rex::tests::spaces::workspace_sample;
    let (view, cx) = cx.add_window_view(|window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(sample());
        monitor.register(cx);
        fixture_window(window, cx)
    });
    view.update_in(cx, |view, window, cx| {
        let observation = Monitor::current(cx).observation.as_ref().unwrap();
        let tab = &observation.spaces[0].tabs[1];
        let (focused, name) = (tab.key().clone(), rex::RexTab::new(Some("lab"), tab));
        let spot = Spot {
            bounds: Bounds::default(),
            group: view.group_slots()[0].id,
            tab: CardTab::Rex(name),
        };
        view.tab_cards.open = view.card_for(spot, cx);
        let rows = |view: &SpaceportWindow| {
            let open = view.tab_cards.open.as_ref().unwrap();
            let rows = open.contents.rows.iter();
            rows.map(|row| (row.target.clone(), row.closed))
                .collect::<Vec<_>>()
        };
        let before = rows(view);
        let observation = Monitor::current_mut(cx).observation.as_mut().unwrap();
        observation.rows.retain(|row| row.key != focused);
        let tab = &mut observation.spaces[0].tabs[1];
        tab.panes.retain(|pane| pane.key != focused);
        assert_ne!(tab.key(), &focused, "the tab shows its other pane now");
        view.refresh_tab_card(window, cx);
        let gone = PaneTarget::Rex(Some("lab".into()), focused);
        let after: Vec<_> = before
            .into_iter()
            .map(|(target, _)| (target.clone(), target == gone))
            .collect();
        assert_eq!(rows(view), after);
    });
}

#[gpui::test]
fn a_window_id_only_names_a_tab_in_its_own_session(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(crate::rex::tests::spaces::workspace_sample());
        monitor.register(cx);
        fixture_window(window, cx)
    });
    view.update_in(cx, |view, window, cx| {
        let observation = Monitor::current(cx).observation.as_ref().unwrap();
        let first = &observation.spaces[0].tabs[0];
        let second = &observation.spaces[1].tabs[0];
        assert_eq!(first.id, second.id);
        let expected = second.key().clone();
        assert!(view.select_rex_device_pane(Some("lab"), &expected, window, cx));
        assert_eq!(view.rex_pane_key(cx), Some(expected.clone()));
        view.command(Command::ShowTabPanes, window, cx);
        assert_eq!(view.menu.page, Some(Page::TabPanes));
        view.open_card_row(0, window, cx);
        assert_eq!(view.rex_pane_key(cx), Some(expected));
    });
}
