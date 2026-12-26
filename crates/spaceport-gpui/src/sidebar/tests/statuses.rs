use super::*;

#[test]
fn status_colors_keep_upstream_literals_where_they_already_read() {
    // Upstream's default palette (Catppuccin Mocha), which its status dots use
    // whatever terminal colors are loaded.
    for (status, color) in [
        (AgentStatus::Working, 0xf9e2af),
        (AgentStatus::Blocked, 0xf38ba8),
        (AgentStatus::Done, 0x94e2d5),
        (AgentStatus::Idle, 0xa6e3a1),
    ] {
        for name in ["Default", "Nord", "Dracula", "Catppuccin Mocha"] {
            let mut theme = Theme::builtin(name).unwrap();
            assert_eq!(status_style(status, &theme).2, color, "{name}");
            theme.palette.fill(0x123456);
            let indicators = Indicators::new(None, StatusIcons::default(), false, false, &theme);
            assert_eq!(indicators.icons, StatusIcons::Dots);
            assert_eq!(indicators.color(status), color);
        }
    }
    let mocha = Theme::builtin("Catppuccin Mocha").unwrap();
    let unknown = status_style(AgentStatus::Unknown, &mocha).2;
    let channels = |color: u32| [16, 8, 0].map(|shift| ((color >> shift) & 255) as i32);
    for (lifted, upstream) in channels(unknown).into_iter().zip(channels(0x6c7086)) {
        assert!((0..=16).contains(&(lifted - upstream)), "{unknown:06x}");
    }
}

/// Dots take a slot as wide as the dot at that font size; every drawn set
/// takes the same slot at each font size, so switching sets never shifts a
/// row's text.
#[test]
fn status_slots_are_fixed_for_each_set_and_font_size() {
    use gpui::{Styled, px};
    for size in [6., 8., 12., 12.5, 16., 20., 32.] {
        let font = FontConfig {
            family: "Menlo".into(),
            size,
            fallbacks: None,
            line_height_multiple: None,
            weight: crate::config::Weight::NORMAL,
        };
        let drawn =
            Indicators::new(None, StatusIcons::Solid, false, false, &Theme::default()).width(&font);
        for &icons in StatusIcons::ALL {
            let indicators = Indicators::new(None, icons, false, false, &Theme::default());
            let width = indicators.width(&font);
            if icons == StatusIcons::Dots {
                assert_eq!(width, crate::sidebar::scaled(&font, STATUS_WIDTH));
            } else {
                assert_eq!(width, drawn, "{icons:?} at {size}");
            }
            for status in STATUSES {
                let mut slot = status_indicator(
                    status,
                    &font,
                    indicators,
                    crate::sidebar::paint::PAINTERS,
                    crate::direction::is_rtl(),
                );
                assert_eq!(
                    slot.style().size.width,
                    Some(px(width).into()),
                    "{icons:?} {status:?} at {size}"
                );
            }
        }
    }
}

#[test]
fn wide_mark_rows_keep_layout_density_and_expand_child_indent() {
    use super::super::row::{RowIcon, RowTree};
    use crate::config::LayoutMode;
    use gpui::{Styled, px};
    use spaceport_sidebar::row::{RowKind, row};

    let font = FontConfig {
        family: "Menlo".into(),
        size: 20.,
        fallbacks: None,
        line_height_multiple: None,
        weight: crate::config::Weight::NORMAL,
    };
    let theme = Theme::default();
    for mode in [
        LayoutMode::default(),
        LayoutMode::Classic {
            density: crate::config::Density::Compact,
            style: crate::config::Style::Flat,
        },
    ] {
        let layout = super::super::layout::for_mode(mode);
        for icons in [StatusIcons::Dots, StatusIcons::Tiles] {
            let indicators = Indicators::new(None, icons, false, false, &theme);
            for kind in [
                RowKind::Workspace,
                RowKind::Agent(crate::icons::AgentIcon::Generic),
            ] {
                let mut row = row(
                    "density",
                    &[("child", true)],
                    "branch",
                    kind,
                    AgentStatus::Working,
                    indicators,
                    false,
                    super::super::cell::RowState::default(),
                    RowTree::LastChild,
                    true,
                    RowIcon::None,
                    None,
                    None,
                    None,
                    &[],
                    &super::super::cell::RowContext {
                        icon_only_agent: false,
                        line_badge: None,
                        indicators,
                        font: &font,
                        theme: &theme,
                        look: layout,
                        width: 160.,
                        nest: 0.,
                        mark: Default::default(),
                        host: None,
                        right_to_left: false,
                        painters: crate::sidebar::paint::PAINTERS,
                    },
                );
                assert_eq!(
                    row.style().padding.left,
                    Some(
                        px(layout.content_x()
                            + layout.density.child_indent()
                            + indicators.width(&font)
                            - STATUS_WIDTH)
                        .into()
                    )
                );
                let lines = if layout.density.child_details() || matches!(kind, RowKind::Agent(_)) {
                    2.
                } else {
                    1.
                };
                assert_eq!(
                    row.style().size.height,
                    Some(px(layout.row_height(super::super::line_height(&font) * lines)).into())
                );
            }
        }
    }
}

#[test]
fn status_colors_reach_the_contrast_setting_on_every_builtin_theme() {
    for name in Theme::BUILTIN_NAMES {
        for contrast in [Contrast::Standard, Contrast::High] {
            let theme = Theme::builtin(name).unwrap().with_contrast(contrast);
            for status in STATUSES {
                let color = status_style(status, &theme).2;
                for background in [theme.background, theme.surface, theme.active] {
                    let ratio = crate::contrast::ratio(color, background);
                    assert!(
                        ratio >= contrast.mark_ratio(),
                        "{name} {contrast:?} {status:?} on {background:06x}: {ratio}"
                    );
                }
            }
        }
    }
    // Light chrome darkens the pastels rather than keeping upstream's literals.
    let latte = Theme::builtin("Catppuccin Latte").unwrap();
    let mocha = Theme::builtin("Catppuccin Mocha").unwrap();
    for status in STATUSES {
        assert_ne!(
            status_style(status, &latte).2,
            status_style(status, &mocha).2
        );
    }
}

#[test]
fn status_shapes_match_upstream_dots_and_wire_casing() {
    let snapshot = layout_tests::snapshot(1);
    for (wire, status) in [
        ("idle", AgentStatus::Idle),
        ("working", AgentStatus::Working),
        ("blocked", AgentStatus::Blocked),
        ("done", AgentStatus::Done),
        ("unknown", AgentStatus::Unknown),
    ] {
        let mut value = serde_json::to_value(&snapshot.workspaces[0]).unwrap();
        value["agent_status"] = wire.into();
        let workspace: ClientShellWorkspace = serde_json::from_value(value).unwrap();
        assert_eq!(workspace.agent_status, status);
        let mut value = serde_json::to_value(&snapshot.agents[0]).unwrap();
        value["agent_status"] = wire.into();
        let agent: ClientShellAgent = serde_json::from_value(value).unwrap();
        assert_eq!(agent.agent_status, status);
        assert_eq!(serde_json::to_value(status).unwrap(), wire);
        let theme = Theme::default();
        let (diameter, filled, color) = status_style(status, &theme);
        assert_eq!(
            color,
            theme.ink(match status {
                AgentStatus::Working => 0xf9e2af,
                AgentStatus::Blocked => 0xf38ba8,
                AgentStatus::Done => 0x94e2d5,
                AgentStatus::Idle => 0xa6e3a1,
                AgentStatus::Unknown => 0x6c7086,
            })
        );
        assert_eq!(filled, status != AgentStatus::Idle);
        assert_eq!(
            diameter,
            if status == AgentStatus::Unknown {
                STATUS_DOT_UNKNOWN
            } else {
                STATUS_WIDTH
            }
        );
    }
}
