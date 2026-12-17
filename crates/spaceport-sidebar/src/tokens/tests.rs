use super::*;

fn unstyled(kind: TokenKind) -> ResolvedToken {
    ResolvedToken {
        kind,
        style: TokenStyle::default(),
    }
}

/// The glyph budget a compact agent row's second line has at the sidebar's
/// 160 px minimum, in the comfortable-rounded layout at the default font:
/// content width, less the status slot, the app icon and its gap.
fn agent_metadata_glyphs_at_160px() -> usize {
    let width = crate::metrics::sidebar_width(Some(0.), 1000.);
    assert_eq!(width, 160.);
    let look = crate::layout::SidebarLook {
        density: crate::layout::SidebarMetrics::for_mode(spaceport_settings::LayoutMode::new(
            spaceport_settings::Density::Comfortable,
            spaceport_settings::Style::Rounded,
        )),
        group_indent: 0.,
        mark: 1.,
    };
    let font = spaceport_settings::FontConfig {
        family: "Menlo".into(),
        size: 12.,
        fallbacks: None,
        line_height_multiple: None,
        weight: spaceport_settings::Weight::NORMAL,
    };
    let status_slot =
        crate::metrics::scaled(&font, crate::metrics::STATUS_WIDTH) + look.density.gap();
    let (_, agent_icon) = crate::row::agent_icon_size(&font);
    let app_icon_gap = crate::metrics::scaled(&font, 4.);
    let text_width = look.content_width(width) - status_slot - agent_icon - app_icon_gap;
    (text_width / crate::metrics::glyph_width(&font)).floor() as usize
}

#[test]
fn budgets_drop_the_status_word_before_the_tab_number_at_the_160px_clamp() {
    // The app has folded into its icon at the clamp, leaving tab, folder, host,
    // and the status word on row 2.
    let row = [
        unstyled(TokenKind::Text("#2".into(), TextRole::Secondary)),
        unstyled(TokenKind::Text("sidebar".into(), TextRole::Directory)),
        unstyled(TokenKind::Text("Relay".into(), TextRole::Secondary)),
        unstyled(TokenKind::Text("working".into(), TextRole::Status)),
    ];
    let available = agent_metadata_glyphs_at_160px();
    assert_eq!(available, 11);
    assert_eq!(
        budgets(&row, |_| 0, available),
        [Some(2), Some(2), Some(1), None]
    );
    // With room for one glyph each, the status word stays.
    assert_eq!(
        budgets(&row, |_| 0, 13),
        [Some(1), Some(1), Some(1), Some(1)]
    );
    // Once the status word is gone, the remaining tokens still drop from the
    // left.
    assert_eq!(budgets(&row, |_| 0, 8), [None, Some(3), Some(2), None]);
}

#[test]
fn configured_agent_rows_drop_the_status_word_before_the_tab() -> anyhow::Result<()> {
    use spaceport_settings::sidebar::ConfiguredToken;

    let snapshot: ClientShellSnapshot = serde_json::from_value(serde_json::json!({
        "boot_id": "tokens-test",
        "revision": 1,
        "update_install_command": "",
        "latest_release_notes_available": false,
        "integration_updates_available": false,
        "worktree_directory": "",
        "tab_bar_right": [],
        "tab_bar_right_separator": "",
        "agent_order": [],
        "workspaces": [{
            "workspace_id": "w0",
            "active_tab_id": "t0",
            "new_workspace_cwd": "/tmp",
            "number": 1,
            "label": "herdr",
            "custom_label": false,
            "tokens": [],
            "focused": true,
            "agent_status": "working"
        }],
        "tabs": [
            {
                "tab_id": "t0", "workspace_id": "w0", "number": 2,
                "label": "#2", "custom_label": true,
                "zoomed": false, "focused": true, "agent_status": "working"
            },
            {
                "tab_id": "t1", "workspace_id": "w0", "number": 3,
                "label": "logs", "custom_label": false,
                "zoomed": false, "focused": false, "agent_status": "idle"
            }
        ],
        "panes": [{
            "pane_id": "p0", "workspace_id": "w0", "tab_id": "t0",
            "label": "spaceport", "focused": true, "right_click_passthrough": false
        }],
        "agents": [{
            "pane_id": "p0", "workspace_id": "w0", "tab_id": "t0",
            "display_agent": "Claude Code", "agent": "claude",
            "agent_status": "working", "state_change_seq": 0,
            "state_labels": [], "tokens": [], "focused": true
        }],
        "commands": []
    }))?;
    let layout = AgentLayout {
        rows: vec![vec![
            ConfiguredToken::plain(AgentToken::Tab),
            ConfiguredToken::plain(AgentToken::Workspace),
            ConfiguredToken::plain(AgentToken::Pane),
            ConfiguredToken::plain(AgentToken::StateText),
        ]],
        rows_by_agent: Default::default(),
        row_gap: 0,
    };
    let rows = agent_rows(&layout, &snapshot.agents[0], &snapshot, None, |_| {
        "working".to_owned()
    })
    .ok_or_else(|| anyhow::anyhow!("agent rows must resolve"))?;
    let labels: Vec<_> = rows[0]
        .iter()
        .map(|token| token.kind.text().map(ToString::to_string))
        .collect();
    assert_eq!(
        labels,
        [
            Some("#2".into()),
            Some("herdr".into()),
            Some("spaceport".into()),
            Some("working".into())
        ]
    );
    assert_eq!(
        budgets(&rows[0], |_| 0, 11),
        [Some(2), Some(2), Some(1), None]
    );
    Ok(())
}

#[test]
fn budgets_drop_leftmost_text_first_then_share_the_rest() {
    let fixed = |kind: &TokenKind| match kind {
        TokenKind::StateIcon => 1,
        _ => 0,
    };
    let row = [
        unstyled(TokenKind::StateIcon),
        unstyled(TokenKind::Text("remote".into(), TextRole::Secondary)),
        unstyled(TokenKind::Text("herdr-gpui".into(), TextRole::Workspace)),
    ];
    // The icon stays fixed while the two text tokens share remaining room.
    assert_eq!(budgets(&row, fixed, 30), [Some(1), Some(6), Some(10)]);
    assert_eq!(budgets(&row, fixed, 20), [Some(1), Some(6), Some(9)]);
    assert_eq!(budgets(&row, fixed, 8), [Some(1), Some(2), Some(1)]);
    assert_eq!(budgets(&row, fixed, 6), [Some(1), None, Some(4)]);
    assert_eq!(budgets(&row, fixed, 4), [Some(1), None, Some(2)]);
    assert_eq!(budgets(&row, fixed, 0), [Some(1), None, None]);
    assert_eq!(budgets(&[], fixed, 5), Vec::<Option<usize>>::new());
}

#[test]
fn budgets_give_wide_state_labels_their_display_width() {
    // An emoji state label occupies two cells; a one-cell budget clips it to "…".
    let row = [
        unstyled(TokenKind::Text("🟡".into(), TextRole::Status)),
        unstyled(TokenKind::Text("~".into(), TextRole::Workspace)),
    ];
    assert_eq!(budgets(&row, |_| 0, 30), [Some(2), Some(1)]);
}
