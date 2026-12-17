// ABOUTME: Checks the app name as a desktop sidebar narrows and widens.
// ABOUTME: Covers native and configured rows while keeping the pane identifiable.
use super::*;
use std::collections::BTreeMap;

#[gpui::test]
fn narrow_rows_replace_the_app_name_with_its_icon(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = snapshot(1);
        listing.agents.truncate(1);
        listing.agents[0].title = Some("review".into());
        view.live.status = crate::state::ConnectionStatus::Connected;
        view.live.snapshot = Some(Arc::new(listing));
        view
    });
    cx.simulate_resize(size(px(800.), px(700.)));
    cx.run_until_parked();
    for mode in crate::config::LayoutMode::ALL {
        for configured in [false, true] {
            for (width, named) in [(320., true), (160., false), (320., true)] {
                view.update(cx, |view, cx| {
                    view.config.layout.mode = mode;
                    view.sidebar_width = Some(width);
                    view.config.sidebar_layout.agents = if configured {
                        toml::from_str("rows = [[\"state_icon\", \"agent\", \"pane\"]]").unwrap()
                    } else {
                        Default::default()
                    };
                    cx.notify();
                });
                cx.update(|window, cx| {
                    cx.default_global::<TextProbes>().0.clear();
                    full_draw(window, cx).clear(cx);
                    let text = &cx.global::<TextProbes>().0;
                    assert!(text.contains_key("review"), "{mode:?} {configured} {width}");
                    assert_eq!(
                        text.contains_key("Claude Code"),
                        named,
                        "{mode:?} {configured} {width}"
                    );
                });
                if matches!(
                    mode,
                    crate::config::LayoutMode::Classic { .. } | crate::config::LayoutMode::Devices
                ) {
                    assert!(cx.debug_bounds("agent-icon-agent-p0").is_some());
                }
            }
        }
    }
}

#[gpui::test]
fn agent_rows_show_the_terminal_directory_and_host_across_sidebar_widths(
    cx: &mut gpui::TestAppContext,
) {
    check_terminal_row(cx, false);
}

#[gpui::test]
fn terminal_row_spacing_mirrors_in_right_to_left_layouts(cx: &mut gpui::TestAppContext) {
    crate::i18n::show(&spaceport_i18n::Pseudo::Bidi.locale());
    check_terminal_row(cx, true);
    crate::i18n::show(&spaceport_i18n::Locale::FALLBACK);
}

/// One terminal row titled `Review queue` in the folder `sidebar`, on a host
/// named `Relay`.
fn terminal_row_view(
    cx: &mut gpui::TestAppContext,
) -> (Entity<SpaceportWindow>, &mut gpui::VisualTestContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = snapshot(1);
        listing.agents.truncate(1);
        listing.agents[0].pane_id = "wAB:pX".into();
        listing.agents[0].tab_id = "t1".into();
        listing.agents[0].terminal_title_stripped = Some("Review queue".into());
        listing.panes.push(ClientShellPane {
            pane_id: "wAB:pX".into(),
            workspace_id: "w0".into(),
            tab_id: "t1".into(),
            label: None,
            cwd: Some("/src/project".into()),
            foreground_cwd: Some("/src/project/sidebar".into()),
            focused: false,
            right_click_passthrough: false,
        });
        view.endpoints[0].label = "Relay".into();
        view.config.show_agents_header = false;
        view.live.status = crate::state::ConnectionStatus::Connected;
        view.live.snapshot = Some(Arc::new(listing));
        view
    });
    cx.simulate_resize(size(px(800.), px(700.)));
    (view, cx)
}

/// Whether a painted text reads as `label`. A right-to-left run carries the
/// marks that keep its glyphs in order, so compare the text they wrap.
fn paints(text: &BTreeMap<String, (Bounds<Pixels>, String, Pixels)>, label: &str) -> bool {
    text.keys().any(|word| {
        word.chars()
            .filter(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
            .eq(label.chars())
    })
}

fn check_terminal_row(cx: &mut gpui::TestAppContext, right_to_left: bool) {
    let gap = |first: Bounds<Pixels>, second: Bounds<Pixels>| {
        if right_to_left {
            first.left() - second.right()
        } else {
            second.left() - first.right()
        }
    };
    let (view, cx) = terminal_row_view(cx);
    for mode in crate::config::LayoutMode::ALL {
        for width in [232., 160., 320.] {
            view.update(cx, |view, cx| {
                view.config.layout.mode = mode;
                view.sidebar_width = Some(width);
                cx.notify();
            });
            cx.update(|window, cx| {
                cx.default_global::<TextProbes>().0.clear();
                full_draw(window, cx).clear(cx);
                let text = &cx.global::<TextProbes>().0;
                // The fixture agent works, so its row names that word beside
                // whatever else the line can still hold; at the narrowest
                // sidebar `tokens::budgets` drops the status word first, so it
                // is only required where the row has room for it.
                for label in ["Review queue", "sidebar", "Relay"] {
                    assert!(
                        paints(text, label),
                        "{mode:?} {width}: missing {label} in {:?}",
                        text.keys()
                    );
                }
                if width > 160. {
                    assert!(
                        paints(text, "working"),
                        "{mode:?} {width}: missing working in {:?}",
                        text.keys()
                    );
                }
                assert!(!text.contains_key("wAB:pX"));
                assert!(!text.contains_key("#X"));
                // The tab number survives the narrowest sidebar: the status
                // word yields before the tokens that name the agent's place.
                assert!(
                    text.contains_key("#2"),
                    "{mode:?} {width}: missing #2 in {:?}",
                    text.keys()
                );
                let directory = text["sidebar"].0;
                let host = text["Relay"].0;
                let title = text["Review queue"].0;
                assert_eq!(directory.top(), host.top(), "{mode:?} {width}");
                assert!(gap(directory, host) >= px(0.), "{mode:?} {width}");
                if let Some(number) = text.get("#2").map(|(bounds, _, _)| *bounds) {
                    assert_eq!(number.top(), directory.top(), "{mode:?} {width}");
                    assert!(gap(number, directory) >= px(0.), "{mode:?} {width}");
                }
                assert!(
                    title.bottom() <= host.top(),
                    "{mode:?} {width}: title above metadata"
                );
                assert!(title.size.width > directory.size.width);
                assert!(!text.contains_key("Claude Code"), "{mode:?} {width}");
            });
            let row = cx.debug_bounds("row-agent-wAB:pX").unwrap();
            let detail = cx.debug_bounds("detail-agent-wAB:pX").unwrap();
            assert!(
                detail.top() >= row.top() && detail.bottom() <= row.bottom(),
                "{mode:?} {width}: {detail:?} outside {row:?}"
            );
            let selector = match mode {
                crate::config::LayoutMode::Superset => "icon-agent-wAB:pX",
                _ => "agent-icon-agent-wAB:pX",
            };
            let icon = cx.debug_bounds(selector).unwrap();
            cx.update(|_, cx| {
                let probes = &cx.global::<TextProbes>().0;
                // The first text after the icon: the tab where the budget keeps
                // it, the folder where it does not.
                let first = probes
                    .get("#2")
                    .or_else(|| probes.get("sidebar"))
                    .map(|(bounds, _, _)| *bounds)
                    .unwrap_or_else(|| panic!("{mode:?} {width}: no metadata beside the icon"));
                assert!(
                    icon.center().y >= first.top() && icon.center().y < first.bottom(),
                    "{mode:?} {width}: app icon beside metadata"
                );
                let gap = gap(icon, first);
                assert!(gap >= px(8.), "{mode:?} at {width}px: icon gap {gap:?}");
            });
        }
    }
}
