use super::*;
use crate::{preferences::AgentSort, state::ConnectionStatus};
use spaceport_client::agent_idle::IdleObservation;
use spaceport_settings::AgentIdleIcon;

const HOUR: u64 = 3_600_000;
const DAY: u64 = 24 * HOUR;

#[test]
fn compact_age_marks_unwitnessed_starts_as_lower_bounds() {
    for (elapsed, exact, lower_bound) in [
        (0, "0m", Some("≥0m")),
        (59_999, "0m", Some("≥0m")),
        (60_000, "1m", Some("≥1m")),
        (HOUR - 1, "59m", Some("≥59m")),
        (HOUR, "1h", Some("≥1h")),
        (DAY - 1, "23h", Some("≥23h")),
        (DAY, "1d", Some("≥1d")),
        (4 * DAY - 1, "3d", Some("≥3d")),
    ] {
        for (onset_observed, expected) in [(true, Some(exact)), (false, lower_bound)] {
            let idle = IdleObservation {
                first_observed_ms: 1000,
                onset_observed,
            };
            let label = super::super::agents::sections::age_label(idle, 1000 + elapsed)
                .map(|text| text.replace(['\u{2068}', '\u{2069}'], ""));
            assert_eq!(label.as_deref(), expected, "{elapsed}ms, {idle:?}");
        }
    }
}

#[test]
fn restored_idle_rows_use_the_minimum_observed_duration() {
    use super::super::{AgentSection, agents::sections::age_label};
    use spaceport_client::agent_idle::IdleAgeGroup;

    let now = 1_798_139_914_106;
    let mut listing = snapshot(1);
    let agent = &mut listing.agents[0];
    agent.agent_status = AgentStatus::Idle;
    agent.state_change_seq = 5539;
    let mut live = LiveState {
        status: ConnectionStatus::Connected,
        ..LiveState::default()
    };
    let agent = &listing.agents[0];
    let group = |live: &LiveState, time| AgentSection::of(live, agent, time, Default::default());
    let undated = AgentSection::Idle(IdleAgeGroup::Unplaced);
    assert_eq!(group(&live, now), undated);
    live.idle_tracker.observe(&listing, 1_798_139_262_181);
    let saved = IdleObservation {
        first_observed_ms: 1_798_137_706_128,
        onset_observed: false,
    };
    live.idle_tracker.restore(&agent.pane_id, saved, now);
    let idle = live.agent_idle(&agent.pane_id).unwrap();
    assert_eq!(idle, saved);
    assert_eq!(group(&live, now), AgentSection::Idle(IdleAgeGroup::Recent));
    assert_eq!(
        age_label(idle, now)
            .unwrap()
            .replace(['\u{2068}', '\u{2069}'], ""),
        "≥36m"
    );
    assert_eq!(
        group(&live, idle.first_observed_ms + HOUR),
        AgentSection::Idle(IdleAgeGroup::OneToFiveHours)
    );
    assert_eq!(group(&live, idle.first_observed_ms - 1), undated);
    assert!(age_label(idle, idle.first_observed_ms - 1).is_none());
}

#[gpui::test]
fn cached_ages_stop_at_the_endpoint_observation(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| {
        let mut listing = snapshot(1);
        let mut live = LiveState::default();
        let agent = &listing.agents[0];
        assert!(view.agent_idle_age(&live, agent, DAY).is_none());
        listing.agents[0].agent_status = AgentStatus::Idle;
        live.idle_tracker.observe(&listing, HOUR);
        live.last_agent_snapshot_ms = 3 * HOUR;
        live.status = ConnectionStatus::Disconnected;
        let agent = &listing.agents[0];
        assert!(view.agent_idle_age(&view.live, agent, DAY).is_none());
        let frozen = view.agent_idle_age(&live, agent, 4 * DAY).unwrap();
        assert_eq!(frozen.replace(['\u{2068}', '\u{2069}'], ""), "≥2h");
        live.status = ConnectionStatus::Connected;
        let current = view.agent_idle_age(&live, agent, 4 * DAY).unwrap();
        assert_eq!(current.replace(['\u{2068}', '\u{2069}'], ""), "≥3d");
        view.config.show_agent_idle_age = false;
        assert!(view.agent_idle_age(&live, agent, 4 * DAY).is_none());
    });
}

#[gpui::test]
fn unheaded_rows_show_compact_ages_unless_hidden(cx: &mut gpui::TestAppContext) {
    use crate::config::{AgentsPlacement, LayoutMode};
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = snapshot(2);
        listing.agents[0].agent_status = AgentStatus::Idle;
        let start = spaceport_client::agent_idle::now_ms() - 5 * HOUR / 2;
        view.live.idle_tracker.observe(&listing, start);
        view.live.snapshot = Some(Arc::new(listing));
        view.live.status = ConnectionStatus::Connected;
        view.agent_sort = AgentSort::Grouped;
        view
    });
    cx.simulate_resize(size(px(800.), px(850.)));
    for (mode, placement) in [
        (LayoutMode::default(), AgentsPlacement::Panel),
        (LayoutMode::default(), AgentsPlacement::Nested),
        (LayoutMode::Devices, AgentsPlacement::Panel),
    ] {
        for enabled in [true, false] {
            view.update(cx, |view, cx| {
                view.config.layout.mode = mode;
                view.config.agents_placement = placement;
                view.sidebar_width = Some(320.);
                view.config.show_agent_idle_age = enabled;
                assert_eq!(view.has_live_idle_rows(), enabled);
                cx.notify();
            });
            cx.update(|window, cx| {
                cx.default_global::<TextProbes>().0.clear();
                full_draw(window, cx).clear(cx);
                let text = &cx.global::<TextProbes>().0;
                assert_eq!(
                    text.keys()
                        .any(|word| word.replace(['\u{2068}', '\u{2069}'], "") == "≥2h"),
                    enabled,
                    "{mode:?} {placement:?}: {:?}",
                    text.keys()
                );
            });
            assert_eq!(cx.debug_bounds("idle-moon-p0").is_some(), enabled);
        }
    }
}

#[gpui::test]
fn minute_refresh_keeps_priority_groups_and_single_agent_tabs_current(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| {
        let mut listing = snapshot(1);
        listing.agents[0].agent_status = AgentStatus::Idle;
        view.live.status = ConnectionStatus::Connected;
        view.live.idle_tracker.observe(&listing, 1000);
        view.live.snapshot = Some(Arc::new(listing));
        view.config.show_agent_idle_age = false;
        view.agent_sort = AgentSort::Priority;
        assert!(view.has_live_idle_rows());
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        snapshot.agent_view_label = Some("Team".into());
        snapshot.agent_order = vec!["p0".into()];
        assert!(!view.has_live_idle_rows());
        view.config.show_agent_idle_age = true;
        assert!(view.has_live_idle_rows());
        view.config.show_agents = false;
        assert!(view.has_live_idle_rows());
        view.live.status = ConnectionStatus::Disconnected;
        assert!(!view.has_live_idle_rows());
    });
}

#[gpui::test]
fn a_custom_template_keeps_its_own_state_word_and_can_omit_the_age(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = snapshot(1);
        listing.agents.truncate(1);
        listing.agents[0].agent_status = AgentStatus::Idle;
        listing.agents[0].state_labels = vec![("idle".into(), "Ready".into())];
        listing.agent_view_label = Some("Team".into());
        listing.agent_order = vec!["p0".into()];
        view.live.idle_tracker.observe(&listing, 1000);
        view.live.last_agent_snapshot_ms = 1000 + 3 * DAY;
        view.live.status = ConnectionStatus::Disconnected;
        view.live.snapshot = Some(Arc::new(listing));
        view.config.usage.inline = true;
        view
    });
    cx.simulate_resize(size(px(800.), px(850.)));
    for (template, enabled, expected) in [
        (r#"rows = [["state_text"]]"#, true, &["Ready", "≥3d"][..]),
        (r#"rows = [["state_text"]]"#, false, &["Ready"][..]),
        (r#"rows = [["workspace"]]"#, true, &[][..]),
    ] {
        view.update(cx, |view, cx| {
            view.config.sidebar_layout.agents = toml::from_str(template).unwrap();
            view.config.show_agent_idle_age = enabled;
            cx.notify();
        });
        cx.update(|window, cx| {
            cx.default_global::<TextProbes>().0.clear();
            full_draw(window, cx).clear(cx);
            let mut words = cx
                .global::<TextProbes>()
                .0
                .keys()
                .map(|text| text.replace(['\u{2068}', '\u{2069}'], ""))
                .filter(|word| word.contains("Ready") || word.contains("3d"))
                .collect::<Vec<_>>();
            words.sort();
            assert_eq!(words, expected);
        });
    }
}

#[gpui::test]
fn idle_badge_reserves_room_in_every_layout_and_respects_the_icon_setting(
    cx: &mut gpui::TestAppContext,
) {
    const TITLE: &str = "A very long title to truncate before the age";
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = snapshot(2);
        listing.agents[0].agent_status = AgentStatus::Idle;
        listing.agents[0].terminal_title_stripped = Some(TITLE.into());
        view.live.idle_tracker.observe(
            &listing,
            spaceport_client::agent_idle::now_ms() - 5 * HOUR / 2,
        );
        view.live.snapshot = Some(Arc::new(listing));
        view.live.status = ConnectionStatus::Connected;
        view.agent_sort = AgentSort::Grouped;
        view
    });
    cx.simulate_resize(size(px(900.), px(850.)));
    for mode in crate::config::LayoutMode::ALL {
        for (width, font, icon, enabled, mark, time) in [
            (320., 12., AgentIdleIcon::SleepingWizard, true, true, true),
            (160., 18., AgentIdleIcon::SleepingWizard, true, true, false),
            (160., 18., AgentIdleIcon::None, true, false, true),
            (320., 12., AgentIdleIcon::None, true, false, true),
            (
                320.,
                12.,
                AgentIdleIcon::SleepingWizard,
                false,
                false,
                false,
            ),
        ] {
            view.update(cx, |view, cx| {
                view.config.layout.mode = mode;
                view.sidebar_width = Some(width);
                view.config.sidebar.size = font;
                view.config.agent_idle_icon = icon;
                view.config.show_agent_idle_age = enabled;
                cx.notify();
            });
            cx.update(|window, cx| {
                cx.default_global::<TextProbes>().0.clear();
                full_draw(window, cx).clear(cx);
                let words = &cx.global::<TextProbes>().0;
                assert_eq!(
                    words
                        .keys()
                        .any(|word| word.replace(['\u{2068}', '\u{2069}'], "") == "≥2h"),
                    time,
                    "{mode:?} {width}: {:?}",
                    words.keys()
                );
            });
            assert_eq!(
                cx.debug_bounds("idle-sleeping-wizard-p0").is_some(),
                mark,
                "{mode:?} {width}"
            );
            assert!(cx.debug_bounds("idle-age-p1").is_none());
            let badge = cx.debug_bounds("idle-age-p0");
            assert_eq!(badge.is_some(), enabled);
            if let Some(badge) = badge {
                let row = cx.debug_bounds("row-agent-p0").unwrap();
                assert!(
                    badge.right() <= row.right(),
                    "{mode:?}: {badge:?} in {row:?}"
                );
                let title = cx.update(|_, cx| cx.global::<TextProbes>().0[TITLE].0);
                assert!(
                    title.right() <= badge.left(),
                    "{mode:?} {width}: {title:?} {badge:?}"
                );
                let host = cx.debug_bounds("agent-host-p0").unwrap();
                assert_eq!(badge.right(), host.right(), "{mode:?} {width}");
                assert!(badge.bottom() <= host.top());
            }
        }
    }
}

#[gpui::test]
fn icon_only_row_speaks_its_age_once_but_not_the_icon_name(cx: &mut gpui::TestAppContext) {
    use crate::sidebar::{Indicators, cell::RowContext, layout::for_mode, paint::PAINTERS};
    use gpui::{Element, Role, accesskit::Node};
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, cx| {
        let mut listing = snapshot(1);
        listing.agents[0].agent_status = AgentStatus::Idle;
        view.live.idle_tracker.observe(&listing, HOUR);
        view.live.status = ConnectionStatus::Connected;
        view.config.agent_idle_icon = AgentIdleIcon::SleepingWizard;
        for enabled in [true, false] {
            view.config.show_agent_idle_age = enabled;
            let row = RowContext {
                icon_only_agent: false,
                line_badge: None,
                indicators: Indicators::new(None, Default::default(), false, false, &view.theme),
                font: &view.config.sidebar,
                theme: &view.theme,
                look: for_mode(view.config.layout.mode),
                width: 160.,
                nest: 24.,
                mark: Default::default(),
                host: None,
                right_to_left: false,
                painters: PAINTERS,
            };
            let element = view
                .agent_cell(
                    0,
                    &listing.agents[0],
                    &listing,
                    &row,
                    Vec::new(),
                    0.,
                    true,
                    None,
                    3 * HOUR,
                    cx,
                )
                .into_element();
            let mut node = Node::new(element.a11y_role().unwrap());
            element.write_a11y_info(&mut node);
            assert_eq!(node.role(), Role::ListItem);
            let spoken = node.label().unwrap().replace(['\u{2068}', '\u{2069}'], "");
            assert_eq!(spoken.matches("≥2h").count(), usize::from(enabled));
            assert!(!spoken.contains("wizard"));
        }
    });
}

#[test]
fn idle_badge_thresholds_scale_with_the_sidebar_font() {
    use super::super::render::idle_badge::{Parts, parts};
    let mut font = crate::config::Config::default().sidebar;
    for scale in [1., 1.5, 2.] {
        font.size = 12. * scale;
        for (room, expected) in [
            (168. * scale, Parts::Both),
            (168. * scale - 1., Parts::Duration),
            (136. * scale, Parts::Duration),
            (136. * scale - 1., Parts::Icon),
        ] {
            assert_eq!(parts(room, &font, AgentIdleIcon::Moon), expected);
            assert_eq!(parts(room, &font, AgentIdleIcon::None), Parts::Duration);
        }
    }
}
