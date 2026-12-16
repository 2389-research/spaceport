use super::*;
use crate::{
    sidebar::layout_tests::{fixture_window, snapshot},
    state::ConnectionStatus,
};
use spaceport_client::protocol::ClientShellSnapshot;

fn label(view: &SpaceportWindow, listing: &ClientShellSnapshot) -> String {
    view.strip_label(listing, &listing.tabs[0])
        .replace(['\u{2068}', '\u{2069}'], "")
}

#[gpui::test]
fn single_agent_age_follows_the_display_title_without_renaming_the_tab(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| {
        let mut listing = snapshot(2);
        listing.tabs[0].agent_status = AgentStatus::Idle;
        listing.agents[0].agent_status = AgentStatus::Idle;
        listing.agents[0].terminal_title_stripped =
            Some("a session title much longer than any tab should be".into());
        view.live.status = ConnectionStatus::Disconnected;
        view.live.idle_tracker.observe(&listing, 1000);
        view.live.last_agent_snapshot_ms = 1000 + 3 * 86_400_000;
        assert_eq!(label(view, &listing), "tab 1 · ≥3d");
        view.config.tab_labels.agent_title = true;
        assert_eq!(label(view, &listing), "a session title much longer… · ≥3d");
        assert_eq!(listing.tabs[0].label, "tab 1");
        listing.tabs[0].custom_label = true;
        listing.tabs[0].label = "Release".into();
        assert_eq!(label(view, &listing), "Release · ≥3d");
        assert_eq!(
            spaceport_client::text::tab_label(&listing, &listing.tabs[0]),
            "Release"
        );
        view.config.show_agent_idle_age = false;
        assert_eq!(label(view, &listing), "Release");
    });
}

#[gpui::test]
fn a_filtered_or_focused_agent_does_not_speak_for_a_split(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| {
        let mut listing = snapshot(2);
        listing.tabs[0].agent_status = AgentStatus::Idle;
        listing.agents[0].agent_status = AgentStatus::Idle;
        listing.agents[0].focused = true;
        listing.agents[1].workspace_id = "w0".into();
        listing.agents[1].tab_id = "t0".into();
        listing.agent_view_label = Some("Team".into());
        listing.agent_order = vec!["p0".into()];
        view.live.status = ConnectionStatus::Disconnected;
        view.live.idle_tracker.observe(&listing, 1000);
        view.live.last_agent_snapshot_ms = 1000 + 2 * 3_600_000;
        assert_eq!(label(view, &listing), "tab 1");
        listing.agents.truncate(1);
        assert_eq!(label(view, &listing), "tab 1 · ≥2h");
        for status in [
            AgentStatus::Working,
            AgentStatus::Blocked,
            AgentStatus::Done,
            AgentStatus::Unknown,
        ] {
            listing.agents[0].agent_status = status;
            assert_eq!(label(view, &listing), "tab 1");
        }
        listing.agents[0].agent_status = AgentStatus::Idle;
        for status in [AgentStatus::Working, AgentStatus::Unknown] {
            listing.tabs[0].agent_status = status;
            assert_eq!(label(view, &listing), "tab 1");
        }
        listing.tabs[0].agent_status = AgentStatus::Idle;
        listing.agents.clear();
        assert_eq!(label(view, &listing), "tab 1");
    });
}

#[gpui::test]
fn the_tab_measures_the_chosen_svg_and_keeps_plain_text_when_it_wont_fit(cx: &mut TestAppContext) {
    use spaceport_settings::AgentIdleIcon;
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, _| {
            let mut listing = snapshot(1);
            listing.tabs[0].label = "A long tab with a custom name".into();
            listing.tabs[0].agent_status = AgentStatus::Idle;
            listing.agents[0].agent_status = AgentStatus::Idle;
            view.live.status = ConnectionStatus::Disconnected;
            view.live.idle_tracker.observe(&listing, 1000);
            view.live.last_agent_snapshot_ms = 1000 + 3 * 86_400_000;
            let shape = TabShape {
                lead: Lead::Status,
                zoomed: false,
                muted: false,
                selected: true,
            };
            let indicators = Indicators::new(None, Default::default(), false, false, &view.theme);
            view.config.agent_idle_icon = AgentIdleIcon::SleepingWizard;
            let label = view.strip_label_at(&listing, &listing.tabs[0], 0);
            let (wide, width) = view.fit_tab_label(label.clone(), shape, indicators, 1000., window);
            assert_eq!(wide.icon_path(), Some("icons/idle-sleeping-wizard.svg"));
            let (initial, _) = view.fit_tab_label(label.clone(), shape, indicators, 0., window);
            assert!(initial.icon_path().is_none());
            assert_eq!(initial.text(), wide.text());
            let (narrow, plain_width) =
                view.fit_tab_label(label, shape, indicators, width - 1., window);
            assert!(narrow.icon_path().is_none());
            assert_eq!(wide.text(), narrow.text());
            assert_eq!(
                wide.text().replace(['\u{2068}', '\u{2069}'], ""),
                "A long tab with a custom name · ≥3d"
            );
            assert_eq!(
                plain_width,
                view.tab_width(&narrow.text(), shape, indicators, window)
            );
            view.config.agent_idle_icon = AgentIdleIcon::None;
            let plain = view.strip_label_at(&listing, &listing.tabs[0], 0);
            assert!(plain.icon_path().is_none());
            assert_eq!(plain.text(), wide.text());
            assert_eq!(listing.tabs[0].label, "A long tab with a custom name");
        });
    });
}

#[gpui::test]
fn the_idle_tab_draws_the_measured_mark_in_each_layout(cx: &mut TestAppContext) {
    use crate::{config::TabLayoutMode, sidebar::layout_tests::full_draw};
    for &mode in TabLayoutMode::ALL {
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut view = fixture_window(window, cx);
            let mut listing = snapshot(2);
            listing.focused_workspace_id = Some("w0".into());
            listing.focused_tab_id = Some("t0".into());
            listing.tabs[0].label = "A title long enough to outgrow the narrowest tab".into();
            listing.tabs[0].agent_status = AgentStatus::Idle;
            listing.agents[0].agent_status = AgentStatus::Idle;
            view.live.status = ConnectionStatus::Connected;
            view.live
                .idle_tracker
                .observe(&listing, spaceport_client::agent_idle::now_ms() - 9_000_000);
            view.live.snapshot = Some(Arc::new(listing));
            view.config.tab_layout = mode;
            view
        });
        cx.simulate_resize(size(px(1600.), px(700.)));
        for _ in 0..2 {
            cx.update(|window, cx| full_draw(window, cx).clear(cx));
            view.update(cx, |view, _| view.settle_tabs());
        }
        let measured = cx.update(|window, cx| {
            let view = view.read(cx);
            let snapshot = view.live.snapshot.as_ref().unwrap();
            let indicators = Indicators::new(None, Default::default(), false, false, &view.theme);
            let shape = TabShape {
                lead: Lead::Status,
                zoomed: false,
                muted: false,
                selected: true,
            };
            let label = view.strip_label_at(
                snapshot,
                &snapshot.tabs[0],
                spaceport_client::agent_idle::now_ms(),
            );
            view.fit_tab_label(label, shape, indicators, 1000., window)
                .1
        });
        let tab = cx.debug_bounds("tab-t0").unwrap();
        let icon = cx.debug_bounds("tab-idle-icon").unwrap();
        assert!(tab.contains(&icon.center()), "{mode:?}");
        assert!(
            (tab.size.width - px(measured)).abs() <= px(0.5),
            "{mode:?}: {tab:?}, measured {measured}"
        );
    }
}

/// One tab alone used to measure itself by its own plain width: the tab list
/// draws no wider than the tabs it holds, and the room that would have held
/// the icon went to the empty room after it instead, so no frame ever had
/// space for the icon, however wide the window. Classic draws one tab at a
/// time here; the narrow row keeps the duration alone.
#[gpui::test]
fn a_lone_idle_tab_draws_its_icon_and_gives_it_up_when_the_row_narrows(cx: &mut TestAppContext) {
    use crate::{config::TabLayoutMode, sidebar::layout_tests::full_draw};
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = snapshot(1);
        listing.focused_workspace_id = Some("w0".into());
        listing.focused_tab_id = Some("t0".into());
        listing.tabs.truncate(1);
        listing.tabs[0].label = "Review integration checks".into();
        // The icon gaps stay fixed while the plain separator shrinks.
        view.config.tabs.size = 8.;
        listing.tabs[0].agent_status = AgentStatus::Idle;
        listing.agents.truncate(1);
        listing.agents[0].agent_status = AgentStatus::Idle;
        view.live.status = ConnectionStatus::Connected;
        view.live
            .idle_tracker
            .observe(&listing, spaceport_client::agent_idle::now_ms() - 9_000_000);
        view.live.snapshot = Some(Arc::new(listing));
        view.config.tab_layout = TabLayoutMode::Classic;
        view
    });
    let (icon_width, plain_width) = cx.update(|window, cx| {
        let view = view.read(cx);
        let snapshot = view.live.snapshot.as_ref().unwrap();
        let indicators = Indicators::new(None, Default::default(), false, false, &view.theme);
        let shape = TabShape {
            lead: Lead::Status,
            zoomed: false,
            muted: false,
            selected: true,
        };
        let label = view.strip_label_at(
            snapshot,
            &snapshot.tabs[0],
            spaceport_client::agent_idle::now_ms(),
        );
        let icon = view
            .fit_tab_label(label.clone(), shape, indicators, 1000., window)
            .1;
        let plain = view.tab_width(&label.text(), shape, indicators, window);
        assert!(label.icon_path().is_some());
        (icon, plain)
    });
    // Font metrics vary by platform. The layout must budget unused row space
    // even where the separator happens to be as wide as the icon.
    let draw = |view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, width: f32| {
        cx.simulate_resize(size(px(width), px(700.)));
        for _ in 0..3 {
            cx.update(|window, cx| full_draw(window, cx).clear(cx));
            view.update(cx, |view, _| view.settle_tabs());
        }
    };
    draw(&view, cx, 1600.);
    view.update(cx, |view, _| {
        let group = view.active_group().unwrap();
        assert!(
            view.strip_room_width(group) > icon_width,
            "the budget includes the empty space after a lone tab"
        );
    });
    let tab = cx.debug_bounds("tab-t0").expect("the lone tab");
    let icon = cx
        .debug_bounds("tab-idle-icon")
        .expect("the icon the row has room for");
    assert!(tab.contains(&icon.center()));
    assert!(
        (tab.size.width - px(icon_width)).abs() <= px(0.5),
        "{tab:?}, measured {icon_width}"
    );
    draw(&view, cx, 420.);
    let narrowed = cx.debug_bounds("tab-t0").expect("the lone tab");
    assert!(cx.debug_bounds("tab-idle-icon").is_none());
    assert!(
        (narrowed.size.width - px(plain_width)).abs() <= px(0.5),
        "{narrowed:?}, measured {plain_width}"
    );
    draw(&view, cx, 1600.);
    assert!(cx.debug_bounds("tab-idle-icon").is_some());
}
