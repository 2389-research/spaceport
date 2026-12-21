//! The Sidebar page drawn on its own: each control reports what it asks the
//! window to save, every row the catalog names is where search looks for it,
//! the preset's dropdown offers every layout and leads with the one in use, a
//! spacing field offers its reset only while an override is set, a host row
//! reports the colour it sets and clears, and every id the page names is a
//! message.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::AmbientOrnaments;
use spaceport_settings::Theme;
use spaceport_settings::Weight;
use std::{cell::RefCell, rc::Rc};

/// Every report the page made, in the order its controls made them.
type Reports = Rc<RefCell<Vec<Report>>>;

struct Harness {
    reports: Reports,
    values: Values<'static>,
    /// The dropdown the page's own reports would leave open.
    open: Option<Dropdown>,
    /// Whether the window is typing into the first host's colour.
    typing: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let values = Values {
            open: self.open.as_ref(),
            ..self.values
        };
        let typed = self.typing.then(|| values.hosts[0].label.clone());
        let reports = self.reports.clone();
        let view = cx.entity().downgrade();
        div().size_full().child(sidebar(
            look,
            values,
            |_| None,
            move |host| {
                (typed.as_deref() == Some(host)).then(|| {
                    (
                        div()
                            .debug_selector(|| "hex-field".into())
                            .into_any_element(),
                        false,
                    )
                })
            },
            move |report, window, cx| {
                reports.borrow_mut().push(report.clone());
                // The window's own answer to the three the dropdown asks for.
                let next = match &report {
                    Report::Dropdown(DropdownReport::Open(field, options, selected)) => Some(Some(
                        Dropdown::open(*field, options.clone(), *selected, window, cx),
                    )),
                    Report::Dropdown(..) => Some(None),
                    _ => None,
                };
                let Some(next) = next else {
                    return;
                };
                let _ = view.update(cx, |this, cx| {
                    this.open = next;
                    cx.notify();
                });
            },
        ))
    }
}

/// The face a typed hex colour is drawn in.
fn terminal() -> &'static FontConfig {
    Box::leak(Box::new(FontConfig {
        fallbacks: None,
        family: "monospace".to_owned(),
        line_height_multiple: None,
        size: 14.,
        weight: Weight::NORMAL,
    }))
}

/// Two hosts to colour: one connected with no colour of its own, and one
/// configured but offline.
fn hosts() -> &'static [Host] {
    Box::leak(Box::new([
        Host {
            color: None,
            hint: "settings-sidebar-host-uncoloured",
            label: "local".to_owned(),
        },
        Host {
            color: Some(0x112233),
            hint: "settings-sidebar-host-offline",
            label: "Archive".to_owned(),
        },
    ]))
}

/// The page's values with every control live, nothing overridden, and the
/// layout preset the file ships with.
fn values() -> Values<'static> {
    Values {
        activity_bar: true,
        agent_idle_icon: AgentIdleIcon::default(),
        agents_placement: AgentsPlacement::Panel,
        ambient: Ambient::Off,
        ambient_colours: AmbientColours::default(),
        ambient_colour_studies: &[],
        ambient_ornaments: AmbientOrnaments::default(),
        ambient_open: false,
        device_footer: DeviceFooter::Always,
        hosts: hosts(),
        layout: LayoutMode::default(),
        open: None,
        quiet_after: QuietAfter::OneDay,
        ready: true,
        select: SelectMode::Row,
        show_agent_idle_age: true,
        show_agents: true,
        show_agents_header: false,
        show_core_groups: true,
        show_device_icons: true,
        show_repository_icons: true,
        show_search: true,
        spacing: [SpacingNumber {
            overridden: false,
            value: 12.,
        }; 4],
        terminal: terminal(),
    }
}

/// The four spacing numbers, the one named `overridden` overriding the preset.
fn spacing_over(overridden: Spacing) -> [SpacingNumber; 4] {
    Spacing::ALL.map(|spacing| SpacingNumber {
        overridden: spacing == overridden,
        value: 12.,
    })
}

/// The page showing `values`, and every report it makes.
fn harness<'a>(
    cx: &'a mut TestAppContext,
    values: Values<'static>,
) -> (Reports, &'a mut VisualTestContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        values,
        open: None,
        typing: false,
    });
    cx.simulate_resize(size(px(960.), px(2400.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (reports, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    draw(cx);
}

/// A click on a selector built from a table, which gpui can only look up by a
/// `'static` name.
fn click_named(cx: &mut VisualTestContext, selector: String) {
    click(cx, Box::leak(selector.into_boxed_str()));
}

/// The bounds of a selector built from a table.
fn bounds_named(cx: &mut VisualTestContext, selector: String) -> Bounds<Pixels> {
    let selector = Box::leak(selector.into_boxed_str());
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
}

/// The last report, taken off the list.
fn reported(reports: &Reports) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// Every row the page draws is one the catalog names, so search finds it, and
/// the heading search scrolls the host rows to is the catalog's too.
#[gpui::test]
fn every_row_the_page_draws_is_a_catalogued_row(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, values());
    for entry in [
        &catalog::SIDEBAR_LAYOUT,
        &catalog::SIDEBAR_ACTIVITY_BAR,
        &catalog::SIDEBAR_SELECT,
        &catalog::SIDEBAR_DEVICE_FOOTER,
        &catalog::SIDEBAR_SHOW_AGENTS,
        &catalog::SIDEBAR_SHOW_AGENTS_HEADER,
        &catalog::SIDEBAR_AGENTS_PLACEMENT,
        &catalog::SIDEBAR_QUIET_AFTER,
        &catalog::SIDEBAR_SHOW_AGENT_IDLE_AGE,
        &catalog::SIDEBAR_AGENT_IDLE_ICON,
        &catalog::SIDEBAR_SHOW_SEARCH,
        &catalog::SIDEBAR_REPOSITORY_ICONS,
        &catalog::SIDEBAR_DEVICE_ICONS,
        &catalog::SIDEBAR_SHOW_CORE_GROUPS,
        &catalog::SIDEBAR_AMBIENT,
        &catalog::SIDEBAR_INDENT,
        &catalog::SIDEBAR_ROW_PADDING,
        &catalog::SIDEBAR_ROW_GAP,
        &catalog::SIDEBAR_HOST_GAP,
        &catalog::SIDEBAR_HOST_COLOURS,
    ] {
        assert!(cx.debug_bounds(entry.id).is_some(), "{}", entry.id);
    }
}

/// Each selection mark reports the one it picks, and the one in force reports
/// nothing.
#[gpui::test]
fn each_selection_mark_reports_the_one_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    for (index, (select, _)) in SELECTS.iter().enumerate() {
        click_named(cx, format!("sidebar-select-control-{index}"));
        let made = reported(&reports);
        if *select == values().select {
            assert!(made.is_none(), "{select:?} saved the mark in force");
        } else {
            assert!(
                matches!(made, Some(Report::Select(picked)) if picked == *select),
                "{select:?} reported {made:?}"
            );
        }
    }
}

/// Each footer reports the one it picks, and the one in force reports nothing.
#[gpui::test]
fn each_device_footer_reports_the_one_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    for (index, (footer, _)) in FOOTERS.iter().enumerate() {
        click_named(cx, format!("sidebar-device-footer-control-{index}"));
        let made = reported(&reports);
        if *footer == values().device_footer {
            assert!(made.is_none(), "{footer:?} saved the footer in force");
        } else {
            assert!(
                matches!(made, Some(Report::DeviceFooter(picked)) if picked == *footer),
                "{footer:?} reported {made:?}"
            );
        }
    }
}

/// The ambient row's control reports that it wants the gallery open, and names
/// the scene in force on it. A window that cannot commit leaves it dim.
#[gpui::test]
fn the_ambient_control_asks_for_the_gallery(cx: &mut TestAppContext) {
    let (reports, cx) = harness(
        cx,
        Values {
            ambient: Ambient::Wayfinder,
            ..values()
        },
    );
    assert!(cx.debug_bounds("sidebar-ambient-control").is_some());
    click(cx, "sidebar-ambient-control");
    let made = reported(&reports);
    assert!(matches!(made, Some(Report::AmbientOpen)), "{made:?}");
    let (reports, cx) = harness(
        cx,
        Values {
            ready: false,
            ..values()
        },
    );
    click(cx, "sidebar-ambient-control");
    assert!(reported(&reports).is_none());
}

/// Each pair of scene colours reports the one it picks, and the pair in force
/// reports nothing: the row is on the sidebar page beside the scene's own.
#[gpui::test]
fn each_scene_colour_reports_the_one_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    assert!(
        cx.debug_bounds(catalog::SIDEBAR_AMBIENT_COLOURS.id)
            .is_some(),
        "the scene colours row is drawn"
    );
    for (index, (colours, _)) in COLOURS.iter().enumerate() {
        click_named(cx, format!("sidebar-ambient-colours-control-{index}"));
        let made = reported(&reports);
        if *colours == values().ambient_colours {
            assert!(made.is_none(), "{colours:?} reported a pick it already had");
        } else {
            assert!(
                matches!(made, Some(Report::AmbientColours(picked)) if picked == *colours),
                "{colours:?} reported {made:?}"
            );
        }
    }
}

/// Each pair of ornament settings reports the one it picks, and the pair in
/// force reports nothing: the row is on the sidebar page beside the scene's own
/// colours.
#[gpui::test]
fn each_ornament_choice_reports_the_one_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    assert!(
        cx.debug_bounds(catalog::SIDEBAR_AMBIENT_ORNAMENTS.id)
            .is_some(),
        "the frames and readouts row is drawn"
    );
    for (index, (ornaments, _)) in ORNAMENTS.iter().enumerate() {
        click_named(cx, format!("sidebar-ambient-ornaments-control-{index}"));
        let made = reported(&reports);
        if *ornaments == values().ambient_ornaments {
            assert!(
                made.is_none(),
                "{ornaments:?} reported a pick it already had"
            );
        } else {
            assert!(
                matches!(made, Some(Report::AmbientOrnaments(picked)) if picked == *ornaments),
                "{ornaments:?} reported {made:?}"
            );
        }
    }
}

/// The agents' placement and their idle time each report the preference they
/// save.
#[gpui::test]
fn the_agent_controls_report_the_preference_they_save(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "sidebar-agents-placement-control-1");
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::Preference(Preference::AgentsPlacement(
                AgentsPlacement::Nested
            )))
        ),
        "{made:?}"
    );
    click(cx, "sidebar-quiet-after-control-2");
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::Preference(Preference::QuietAfter(
                QuietAfter::OneWeek
            )))
        ),
        "{made:?}"
    );
}

/// A placement is offered only while the agents it places are shown.
#[gpui::test]
fn a_placement_is_offered_only_while_agents_are(cx: &mut TestAppContext) {
    let (reports, cx) = harness(
        cx,
        Values {
            show_agents: false,
            ..values()
        },
    );
    click(cx, "sidebar-agents-placement-control-1");
    assert!(reported(&reports).is_none(), "{:?}", reported(&reports));
}

/// Each switch reports the preference flipping it saves.
#[gpui::test]
fn a_switch_reports_the_preference_it_saves(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    for (selector, edit) in [
        (
            "sidebar-show-agents-header-toggle",
            Preference::ShowAgentsHeader(true),
        ),
        (
            "sidebar-show-agent-idle-age-toggle",
            Preference::ShowAgentIdleAge(false),
        ),
        (
            "sidebar-show-search-toggle",
            Preference::ShowSidebarSearch(false),
        ),
        (
            "sidebar-repository-icons-toggle",
            Preference::ShowRepositoryIcons(false),
        ),
        (
            "sidebar-device-icons-toggle",
            Preference::ShowDeviceIcons(false),
        ),
        (
            "sidebar-show-core-groups-toggle",
            Preference::ShowCoreGroups(false),
        ),
    ] {
        click(cx, selector);
        let made = reported(&reports);
        assert!(
            matches!(&made, Some(Report::Preference(picked)) if *picked == edit),
            "{selector} reported {made:?}"
        );
    }
}

/// The show-agents switch reports the flip it asks the window to save, and the
/// activity bar switch asks for its own change.
#[gpui::test]
fn the_apps_own_switches_report_their_flips(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "sidebar-show-agents-toggle");
    assert!(
        matches!(reported(&reports), Some(Report::ShowAgents(false))),
        "{:?}",
        reported(&reports)
    );
    click(cx, "sidebar-activity-bar-toggle");
    assert!(
        matches!(reported(&reports), Some(Report::ActivityBar(false))),
        "{:?}",
        reported(&reports)
    );
}

/// The preset's dropdown opens on every named layout, with the one in use
/// selected, and reports the entry picked.
#[gpui::test]
fn the_layout_dropdown_leads_with_the_layout_in_use(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "sidebar-layout-control");
    let Some(Report::Dropdown(DropdownReport::Open(field, options, selected))) = reported(&reports)
    else {
        panic!("the dropdown did not open");
    };
    assert_eq!(field, DropdownField::Layout);
    assert_eq!(selected, 0, "the default preset is the first");
    assert_eq!(options.len(), LayoutMode::ALL.len());
    for (index, mode) in LayoutMode::ALL.iter().enumerate() {
        assert_eq!(
            options[index],
            message(mode.message(), &[]),
            "{} is named by its own message",
            index
        );
    }
    // The pick is asserted on an entry the harness's popover surely shows;
    // the last entries' clickability is proven by the app's controls test,
    // which clicks option 7 against the full settings window.
    click(cx, "sidebar-layout-control-option-1");
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::Dropdown(DropdownReport::Pick(
                DropdownField::Layout,
                1
            )))
        ),
        "{made:?}"
    );
}

#[gpui::test]
fn idle_icon_dropdown_selects_the_saved_icon_and_reports_a_pick(cx: &mut TestAppContext) {
    let (reports, cx) = harness(
        cx,
        Values {
            // Keep the first option visible for the pointer pick below.
            agent_idle_icon: AgentIdleIcon::Clock,
            ..values()
        },
    );
    click(cx, "sidebar-agent-idle-icon-control");
    let Some(Report::Dropdown(DropdownReport::Open(field, options, selected))) = reported(&reports)
    else {
        panic!("the idle icon dropdown did not open");
    };
    assert_eq!(field, DropdownField::AgentIdleIcon);
    assert_eq!(AgentIdleIcon::ALL[selected], AgentIdleIcon::Clock);
    assert_eq!(options.len(), AgentIdleIcon::ALL.len());
    for (option, icon) in options.iter().zip(AgentIdleIcon::ALL) {
        assert_eq!(*option, message(icon.message(), &[]));
    }
    click(cx, "sidebar-agent-idle-icon-control-option-0");
    assert!(matches!(
        reported(&reports),
        Some(Report::Dropdown(DropdownReport::Pick(
            DropdownField::AgentIdleIcon,
            0
        )))
    ));
}

/// A spacing field keeps the catalog entry of the row it fills.
#[gpui::test]
fn each_spacing_field_is_its_own_row(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, values());
    for spacing in Spacing::ALL {
        assert!(
            cx.debug_bounds(spacing.control()).is_some(),
            "{}",
            spacing.control()
        );
    }
}

/// A spacing field steps from the value it shows, and clicking its text asks
/// the window to open its field there.
#[gpui::test]
fn a_spacing_field_steps_from_the_value_it_shows(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    let field = NumberField::Spacing(Spacing::RowGap);
    click_named(cx, format!("{}-plus", field.selector()));
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::Number(
                NumberField::Spacing(Spacing::RowGap),
                NumberChange::Commit(13.)
            ))
        ),
        "{made:?}"
    );
    let bounds = bounds_named(cx, format!("{}-field", field.selector()));
    cx.simulate_click(
        point(bounds.left() + px(10.), bounds.center().y),
        Default::default(),
    );
    draw(cx);
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::TypeNumber(
                NumberField::Spacing(Spacing::RowGap),
                12.
            ))
        ),
        "{made:?}"
    );
}

/// The reset is drawn only while an override is set, and reports the override
/// it drops.
#[gpui::test]
fn the_reset_is_drawn_only_for_an_override(cx: &mut TestAppContext) {
    let (_, plain) = harness(cx, values());
    for spacing in Spacing::ALL {
        assert!(
            plain.debug_bounds(spacing.reset()).is_none(),
            "{} is not overridden",
            spacing.reset()
        );
    }
    let (reports, cx) = harness(
        cx,
        Values {
            spacing: spacing_over(Spacing::Indent),
            ..values()
        },
    );
    assert!(
        cx.debug_bounds(Spacing::Indent.reset()).is_some(),
        "an override offers its reset"
    );
    click(cx, Spacing::Indent.reset());
    let made = reported(&reports);
    assert!(
        matches!(made, Some(Report::ResetSpacing(Spacing::Indent))),
        "{made:?}"
    );
}

/// A host row sets and clears that host's colour.
#[gpui::test]
fn a_host_row_reports_the_colour_it_sets_and_clears(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "host-colour-1-swatch-0");
    let made = reported(&reports);
    assert!(
        matches!(
            &made,
            Some(Report::HostColor(host, HostColorChange::Set(_))) if host == "Archive"
        ),
        "{made:?}"
    );
    click(cx, "host-colour-1-none");
    let made = reported(&reports);
    assert!(
        matches!(
            &made,
            Some(Report::HostColor(host, HostColorChange::Clear)) if host == "Archive"
        ),
        "{made:?}"
    );
}

/// Clicking a host's colour asks the window to open its field there.
#[gpui::test]
fn clicking_a_hosts_colour_asks_to_type_it(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "host-colour-0-hex");
    let made = reported(&reports);
    assert!(
        matches!(&made, Some(Report::TypeColor(host)) if host == "local"),
        "{made:?}"
    );
}

/// A host the window is typing into draws the window's own text field in place
/// of the colour it holds.
#[gpui::test]
fn a_host_being_typed_into_shows_the_windows_field(cx: &mut TestAppContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        typing: true,
        open: None,
        values: values(),
    });
    cx.simulate_resize(size(px(960.), px(2400.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("hex-field").is_some(),
        "the window's field is drawn for the host it types"
    );
}

/// With no host to colour the page says how to get one.
#[gpui::test]
fn no_hosts_says_how_to_get_one(cx: &mut TestAppContext) {
    let (_, cx) = harness(
        cx,
        Values {
            hosts: &[],
            ..values()
        },
    );
    assert!(cx.debug_bounds("sidebar-host-colours-empty").is_some());
    assert!(cx.debug_bounds("host-colour-0").is_none());
}

/// Every id the page names is a message in English, so none can go missing
/// from a language: its sections and hints, the marks and footers it offers,
/// the agent controls, and each layout's own name.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    let ids = MESSAGE_IDS
        .iter()
        .copied()
        .chain(SELECTS.iter().map(|(_, id)| *id))
        .chain(Ambient::ALL.iter().map(|style| style.message()))
        .chain(FOOTERS.iter().map(|(_, id)| *id))
        .chain(PLACEMENTS.iter().map(|(_, id)| *id))
        .chain(QUIET.iter().map(|(_, id)| *id))
        .chain(AgentIdleIcon::ALL.iter().map(|icon| icon.message()))
        .chain(LayoutMode::ALL.iter().map(|mode| mode.message()));
    for id in ids {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
    for spacing in Spacing::ALL {
        let entry = spacing.entry();
        assert_eq!(
            spaceport_i18n::takes(entry.title),
            Some(none),
            "{}",
            entry.title
        );
    }
    for host in hosts() {
        assert_eq!(
            spaceport_i18n::takes(host.hint),
            Some(none),
            "{}",
            host.hint
        );
    }
}
