use super::*;
use crate::sidebar::row::first_text;

#[test]
fn section_headings_use_the_configured_sidebar_font_size() {
    use gpui::{Styled, px};
    for size in [12., 16., 20.] {
        let font = FontConfig {
            family: "Menlo".into(),
            size,
            fallbacks: None,
            line_height_multiple: None,
            weight: crate::config::Weight::NORMAL,
        };
        for label in ["spaces", "agents"] {
            let mut heading = header(
                label,
                label,
                &font,
                &Theme::default(),
                super::super::layout::for_mode(Default::default()),
            );
            assert_eq!(heading.text_style().font_size, Some(px(size).into()));
        }
    }
}

#[test]
fn agent_rows_name_their_place_then_their_agent() {
    let mut snapshot = layout_tests::snapshot(1);
    let agent = &mut snapshot.agents[0];
    agent.workspace_id = "w0".into();
    agent.tab_id = "t0".into();
    agent.display_agent = Some("Claude Code".into());
    agent.name = Some("review".into());
    agent.agent = Some("claude".into());
    agent.title = Some("Fix sidebar".into());
    let agent = snapshot.agents[0].clone();
    // Host first when there is one, then the workspace, then the tab. Only
    // the workspace is primary; upstream mutes what sits around it.
    fn labels<'a>(
        snapshot: &'a ClientShellSnapshot,
        host: Option<&'a str>,
    ) -> (Vec<(&'a str, bool)>, &'a str) {
        let agent = &snapshot.agents[0];
        agent_labels(agent_name(agent), agent_place(agent, snapshot), host, None)
    }
    assert_eq!(
        labels(&snapshot, None),
        (vec![("herdr", true), ("tab 1", false)], "Claude Code")
    );
    assert_eq!(
        labels(&snapshot, Some("remote")),
        (
            vec![("remote", false), ("herdr", true), ("tab 1", false)],
            "Claude Code"
        )
    );
    // One unnamed tab is noise, so only its workspace shows.
    snapshot.tabs.retain(|tab| tab.tab_id == "t0");
    assert_eq!(labels(&snapshot, None).0, vec![("herdr", true)]);
    snapshot.tabs[0].custom_label = true;
    assert_eq!(
        labels(&snapshot, None).0,
        vec![("herdr", true), ("tab 1", false)]
    );
    // The agent name falls back through the same order as upstream.
    for (display, name, kind, title, expected) in [
        (None, Some("review"), Some("claude"), None, "review"),
        (None, None, Some("claude"), Some("Fix sidebar"), "claude"),
        (None, None, None, Some("Fix sidebar"), "Fix sidebar"),
        (None, None, None, None, "agent"),
    ] {
        snapshot.agents[0] = ClientShellAgent {
            display_agent: display.map(str::to_owned),
            name: name.map(str::to_owned),
            agent: kind.map(str::to_owned),
            title: title.map(str::to_owned),
            ..agent.clone()
        };
        assert_eq!(labels(&snapshot, None).1, expected);
    }
    // Without its workspace the agent names the row itself.
    snapshot.workspaces.clear();
    assert_eq!(labels(&snapshot, None), (vec![("agent", true)], ""));
}

#[test]
fn rows_weight_and_dim_their_text_like_upstream() {
    use gpui::FontWeight;
    use spaceport_sidebar::row::{RowKind, row_text};
    let theme = Theme::default();
    // Agents stay bold whether or not they are the current row; a workspace
    // earns bold only while focused, and hands its branch the accent then.
    for (kind, focused, weight, name, detail) in [
        (
            RowKind::Agent(crate::icons::AgentIcon::Generic),
            false,
            FontWeight::BOLD,
            theme.subtext(),
            theme.muted,
        ),
        (
            RowKind::Agent(crate::icons::AgentIcon::Generic),
            true,
            FontWeight::BOLD,
            theme.foreground,
            theme.muted,
        ),
        (
            RowKind::Workspace,
            false,
            FontWeight::NORMAL,
            theme.subtext(),
            theme.muted,
        ),
        (
            RowKind::Workspace,
            true,
            FontWeight::BOLD,
            theme.foreground,
            theme.primary(),
        ),
    ] {
        assert_eq!(row_text(kind, focused, &theme), (name, weight, detail));
    }
    // Subtext sits between the muted detail and the focused name.
    let brightness = |color: u32| (color >> 16) + ((color >> 8) & 255) + (color & 255);
    assert!(brightness(theme.muted) < brightness(theme.subtext()));
    assert!(brightness(theme.subtext()) < brightness(theme.foreground));
}

#[test]
fn cells_hand_their_state_and_data_to_the_layout() {
    use super::super::{
        cell::{AgentRow, Cell, RowContext, RowData, RowLayout, RowState, WorkspaceRow},
        layout::for_mode,
        row::{RowIcon, RowTree},
    };
    use gpui::{Div, div};
    use std::cell::RefCell;

    /// Records what each call was given instead of drawing it.
    #[derive(Default)]
    struct Recorder(RefCell<Vec<(String, RowState)>>);

    impl RowLayout for Recorder {
        fn workspace(&self, row: WorkspaceRow<'_>, state: RowState, _: &RowContext<'_>) -> Div {
            self.0.borrow_mut().push((row.label.to_owned(), state));
            div()
        }
        fn agent(&self, row: AgentRow<'_>, state: RowState, _: &RowContext<'_>) -> Div {
            self.0.borrow_mut().push((row.key, state));
            div()
        }
    }

    let snapshot = layout_tests::snapshot(1);
    let (font, theme) = (crate::config::Config::default().sidebar, Theme::default());
    let cx = RowContext {
        icon_only_agent: false,
        line_badge: None,
        indicators: Indicators::new(None, StatusIcons::default(), false, false, &theme),
        font: &font,
        theme: &theme,
        look: for_mode(Default::default()),
        width: 232.,
        nest: 0.,
        mark: Default::default(),
        host: None,
        right_to_left: false,
        painters: crate::sidebar::paint::PAINTERS,
    };
    let recorder = Recorder::default();
    let workspace = || {
        RowData::Workspace(WorkspaceRow {
            workspace: &snapshot.workspaces[0],
            label: "herdr",
            tree: RowTree::None,
            icon: RowIcon::None,
            fold: None,
            grouped: false,
            badge: None,
            removing: false,
            status: snapshot.workspaces[0].agent_status,
            lines: vec![],
        })
    };
    let _ = Cell::new(&recorder, workspace(), &cx).row();
    let _ = Cell::new(&recorder, workspace(), &cx).selected(true).row();
    let _ = Cell::new(
        &recorder,
        RowData::Agent(AgentRow {
            key: "agent-p0".into(),
            name: "Claude Code",
            icon: crate::icons::AgentIcon::Generic,
            status: AgentStatus::Working,
            place: None,
            pane: None,
            status_text: None,
            lines: vec![],
        }),
        &cx,
    )
    .highlighted(true)
    .row();
    let state = |selected, highlighted| RowState {
        selected,
        highlighted,
        ..RowState::default()
    };
    assert_eq!(
        recorder.0.into_inner(),
        vec![
            ("herdr".into(), state(false, false)),
            ("herdr".into(), state(true, false)),
            (
                "agent-p0".into(),
                RowState {
                    agent: true,
                    ..state(false, true)
                }
            ),
        ]
    );
}

#[test]
fn text_fallback_skips_missing_and_blank_metadata() {
    assert_eq!(first_text([None, Some(" \t"), Some(" main ")], ""), "main");
    assert_eq!(first_text([None, Some("")], ""), "");
    assert_eq!(first_text([Some(" ")], "workspace"), "workspace");
}
