use super::*;
use crate::{
    sidebar::layout_tests::{fixture_window, snapshot},
    state::ConnectionStatus,
};
use gpui::VisualTestContext;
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
        view.live.last_agent_snapshot_ms = 1000 + 36 * 60_000;
        assert_eq!(label(view, &listing), "tab 1 · ≥36m");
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

/// One idle tab has the room its strip leaves it, the list's width and the
/// spare after it together, so a wide strip keeps its icon frame after frame
/// and only a narrow one takes it away. Before that room was measured, the
/// strip spent its width on the spare and lost the icon for good.
#[gpui::test]
fn a_single_idle_tab_keeps_its_icon_while_the_strip_has_room(cx: &mut TestAppContext) {
    use crate::{config::TabLayoutMode, herdr_settings::Settings};
    for position in ["top", "bottom"] {
        let shared =
            Settings::parse_text(&format!("[ui]\ntab_bar_position = '{position}'")).unwrap();
        let (view, cx) = cx.add_window_view(move |window, cx| {
            let mut view = fixture_window(window, cx);
            let mut listing = snapshot(1);
            listing.tabs.truncate(1);
            listing.agents.truncate(1);
            listing.focused_workspace_id = Some("w0".into());
            listing.focused_tab_id = Some("t0".into());
            listing.tabs[0].label = "a title long enough to outgrow a narrow strip".into();
            listing.tabs[0].agent_status = AgentStatus::Idle;
            listing.agents[0].agent_status = AgentStatus::Idle;
            view.live.status = ConnectionStatus::Connected;
            view.live
                .idle_tracker
                .observe(&listing, spaceport_client::agent_idle::now_ms() - 9_000_000);
            view.live.snapshot = Some(Arc::new(listing));
            view.settings.shared = Some(shared);
            view.config.tab_layout = TabLayoutMode::Classic;
            view
        });
        // A strip records the room it has as it draws, so the first frame
        // here only supplies it; every frame after must keep the same answer.
        let settle = |cx: &mut VisualTestContext, icon: bool| {
            for frame in 0..4 {
                draw(cx);
                view.update(cx, |view, _| view.settle_tabs());
                if frame > 0 {
                    assert_eq!(
                        cx.debug_bounds("tab-idle-icon").is_some(),
                        icon,
                        "a {position} strip, {frame} frames after it measured its room"
                    );
                }
            }
        };
        cx.simulate_resize(size(px(1600.), px(700.)));
        settle(cx, true);
        cx.simulate_resize(size(px(500.), px(700.)));
        settle(cx, false);
        cx.simulate_resize(size(px(1600.), px(700.)));
        settle(cx, true);
    }
}
