// ABOUTME: Checks which status words an Idle heading already supplies.
// ABOUTME: Exercises timed and undated agents in built-in and configured rows.
use super::*;
use crate::preferences::AgentSort;

#[gpui::test]
fn idle_headings_supply_the_status_word_for_their_rows(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let now = spaceport_client::agent_idle::now_ms();
        let mut listing = snapshot(2);
        listing.agents[0].terminal_title_stripped = Some("Timed".into());
        listing.agents[0].agent_status = AgentStatus::Working;
        view.live.idle_tracker.observe(&listing, now - 1_000_000);
        listing.revision += 1;
        listing.agents[0].agent_status = AgentStatus::Idle;
        listing.agents[0].state_change_seq += 1;
        view.live.idle_tracker.observe(&listing, now - 910_000);
        listing.agents[1].agent_status = AgentStatus::Idle;
        listing.revision += 1;
        view.live.snapshot = Some(Arc::new(listing));
        view.live.status = crate::state::ConnectionStatus::Connected;
        view
    });
    cx.simulate_resize(size(px(800.), px(850.)));
    for configured in [false, true] {
        for sort in [AgentSort::Priority, AgentSort::Grouped] {
            view.update(cx, |view, cx| {
                view.agent_sort = sort;
                view.config.usage.inline = configured;
                view.config.sidebar_layout.agents =
                    toml::from_str(r#"rows = [["agent", "state_text"]]"#).unwrap();
                cx.notify();
            });
            cx.update(|window, cx| {
                cx.default_global::<TextProbes>().0.clear();
                full_draw(window, cx).clear(cx);
                let text = &cx.global::<TextProbes>().0;
                let words = text
                    .keys()
                    .map(|t| t.replace(['\u{2068}', '\u{2069}'], ""))
                    .collect::<Vec<_>>();
                assert!(words.iter().any(|t| t == "15m"), "{configured}: {words:?}");
                assert_eq!(text.contains_key("idle"), sort == AgentSort::Grouped);
                assert!(!words.iter().any(|t| t == "idle · 15m"));
            });
        }
    }
}

#[gpui::test]
fn status_only_template_does_not_grow_a_builtin_title_under_an_idle_heading(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = snapshot(1);
        listing.agents.truncate(1);
        listing.agents[0].terminal_title_stripped = Some("Omitted title".into());
        listing.agents[0].agent_status = AgentStatus::Idle;
        view.live
            .idle_tracker
            .observe(&listing, spaceport_client::agent_idle::now_ms() - 9_000_000);
        view.live.snapshot = Some(Arc::new(listing));
        view.live.status = crate::state::ConnectionStatus::Connected;
        view.agent_sort = AgentSort::Priority;
        view.config.usage.inline = true;
        view.config.sidebar_layout.agents = toml::from_str(r#"rows = [["state_text"]]"#).unwrap();
        view
    });
    cx.simulate_resize(size(px(800.), px(850.)));
    for enabled in [true, false] {
        view.update(cx, |view, cx| {
            view.config.show_agent_idle_age = enabled;
            cx.notify();
        });
        cx.update(|window, cx| {
            cx.default_global::<TextProbes>().0.clear();
            full_draw(window, cx).clear(cx);
            let text = &cx.global::<TextProbes>().0;
            assert!(!text.contains_key("Omitted title"));
            assert_eq!(text.contains_key("idle"), !enabled);
        });
        assert_eq!(cx.debug_bounds("idle-age-p0").is_some(), enabled);
    }
}
