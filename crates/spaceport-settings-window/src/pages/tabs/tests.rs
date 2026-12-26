//! The Tabs page drawn on its own: every row the catalog names is where search
//! looks for it, the Core opt-in row follows the build, each control reports
//! what it asks the window to save, an unreadable file disables the rows it
//! holds, each host shows the state its own file holds and offers no switch,
//! and every id the page names is a message.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// A page that records every report its controls make.
struct Harness {
    hosts: Vec<Host<'static>>,
    reports: Rc<RefCell<Vec<Report>>>,
    values: Values<'static>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let reports = self.reports.clone();
        let values = Values {
            hosts: &self.hosts,
            ..self.values
        };
        div()
            .size_full()
            .child(tabs(look, values, move |report, _, _| {
                reports.borrow_mut().push(report.clone())
            }))
    }
}

/// The page's values with Herdr's file read, nothing disabled, and no host
/// connected.
fn values() -> Values<'static> {
    Values {
        agent_title: true,
        confirm_close_pane: ClosePrompt::Always,
        confirm_close_tab: ClosePrompt::WhenBusy,
        core: true,
        focus_follows_mouse: false,
        gate: None,
        herdr: Herdr {
            hide_single: false,
            pane_history: false,
            position: Some(TabBarPosition::Top),
        },
        herdr_2_terminals: false,
        hosts: &[],
        layout: TabLayoutMode::default(),
        open: true,
        ready: true,
    }
}

/// One connected host, as the window prepares it for its row.
fn host(label: &'static str, state: HostState<'static>) -> Host<'static> {
    Host { label, state }
}

/// The page showing `values`, and every report it makes.
fn harness<'a>(
    cx: &'a mut TestAppContext,
    values: Values<'static>,
) -> (Rc<RefCell<Vec<Report>>>, &'a mut VisualTestContext) {
    hosted(cx, values, Vec::new())
}

/// The page showing `values` with `hosts` connected.
fn hosted<'a>(
    cx: &'a mut TestAppContext,
    values: Values<'static>,
    hosts: Vec<Host<'static>>,
) -> (Rc<RefCell<Vec<Report>>>, &'a mut VisualTestContext) {
    let reports = Rc::new(RefCell::new(Vec::new()));
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        hosts,
        reports: recorded,
        values,
    });
    cx.simulate_resize(size(px(960.), px(1400.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (reports, cx)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    cx.run_until_parked();
}

/// Whether a selector built from a table was drawn, and its bounds.
fn drawn(cx: &mut VisualTestContext, selector: String) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(Box::leak(selector.into_boxed_str()))
}

/// A click on a selector built from a table, which gpui can only look up by a
/// `'static` name.
fn click_named(cx: &mut VisualTestContext, selector: String) {
    click(cx, Box::leak(selector.into_boxed_str()));
}

/// The last report, taken off the list.
fn reported(reports: &Rc<RefCell<Vec<Report>>>) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// Every row the page draws is one the catalog names, so search finds it.
#[gpui::test]
fn every_row_the_page_draws_is_a_catalogued_row(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, values());
    for entry in [
        &catalog::TABS_LAYOUT,
        &catalog::TABS_AGENT_TITLE,
        &catalog::TABS_HERDR_2,
        &catalog::TABS_POSITION,
        &catalog::TABS_HIDE_SINGLE,
        &catalog::TABS_CONFIRM_TAB,
        &catalog::TABS_CONFIRM_PANE,
        &catalog::TABS_FOCUS_FOLLOWS_MOUSE,
        &catalog::TABS_PANE_HISTORY,
    ] {
        assert!(cx.debug_bounds(entry.id).is_some(), "{}", entry.id);
    }
}

/// The Core opt-in row is drawn only where this build shows herdr-core.
#[gpui::test]
fn the_core_opt_in_row_follows_the_build(cx: &mut TestAppContext) {
    let (_, cx) = harness(
        cx,
        Values {
            core: false,
            ..values()
        },
    );
    assert!(cx.debug_bounds(catalog::TABS_HERDR_2.id).is_none());
}

/// Each layout reports the one it picks, and the layout in use reports
/// nothing.
#[gpui::test]
fn each_layout_reports_the_one_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    for (index, &layout) in TabLayoutMode::ALL.iter().enumerate() {
        click_named(cx, format!("tabs-layout-control-{index}"));
        let made = reported(&reports);
        if layout == values().layout {
            assert!(made.is_none(), "{layout:?} saved the layout in use");
        } else {
            assert!(
                matches!(made, Some(Report::Layout(picked)) if picked == layout),
                "{layout:?} reported {made:?}"
            );
        }
    }
}

/// Each switch reports the preference flipping it saves.
#[gpui::test]
fn each_switch_reports_the_preference_flipping_it_saves(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    for (selector, expected) in [
        ("tabs-agent-title-toggle", Preference::TabAgentTitle(false)),
        ("tabs-herdr-2-toggle", Preference::Herdr2Terminals(true)),
        (
            "tabs-confirm-tab-control-2",
            Preference::ConfirmCloseTab(ClosePrompt::Never),
        ),
        (
            "tabs-confirm-pane-control-2",
            Preference::ConfirmClosePane(ClosePrompt::Never),
        ),
        (
            "tabs-focus-follows-mouse-toggle",
            Preference::FocusFollowsMouse(true),
        ),
    ] {
        click(cx, selector);
        let made = reported(&reports);
        assert!(
            matches!(&made, Some(Report::Preference(preference)) if *preference == expected),
            "{selector} reported {made:?}"
        );
    }
}

/// Each choice of when closing asks saves that choice, and picking the one in
/// use saves nothing.
#[gpui::test]
fn each_close_choice_saves_itself(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    let prompts = [
        ClosePrompt::WhenBusy,
        ClosePrompt::Always,
        ClosePrompt::Never,
    ];
    for (index, prompt) in prompts.into_iter().enumerate() {
        for (row, expected) in [
            ("tab", Preference::ConfirmCloseTab(prompt)),
            ("pane", Preference::ConfirmClosePane(prompt)),
        ] {
            click_named(cx, format!("tabs-confirm-{row}-control-{index}"));
            let made = reported(&reports);
            let in_use = match row {
                "tab" => values().confirm_close_tab,
                _ => values().confirm_close_pane,
            };
            if prompt == in_use {
                assert!(made.is_none(), "{row} {prompt:?} reported {made:?}");
                continue;
            }
            assert!(
                matches!(&made, Some(Report::Preference(edit)) if *edit == expected),
                "{row} {prompt:?} reported {made:?}"
            );
        }
    }
}

/// The rows that write Herdr's file report that file's own edits.
#[gpui::test]
fn the_herdr_rows_report_herdrs_own_edits(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "tabs-position-control-1");
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::Shared(SharedEdit::TabBarPosition(
                TabBarPosition::Bottom
            )))
        ),
        "{made:?}"
    );
    click(cx, "tabs-hide-single-toggle");
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::Shared(SharedEdit::HideSingleTabBar(true)))
        ),
        "{made:?}"
    );
    click(cx, "tabs-pane-history-toggle");
    let made = reported(&reports);
    assert!(
        matches!(made, Some(Report::Shared(SharedEdit::PaneHistory(true)))),
        "{made:?}"
    );
}

/// The rows that write Herdr's file say why they are disabled, and ask for
/// nothing.
#[gpui::test]
fn a_row_herdr_owns_says_why_it_is_disabled(cx: &mut TestAppContext) {
    let (reports, cx) = harness(
        cx,
        Values {
            gate: Some("read-only"),
            ready: false,
            ..values()
        },
    );
    for (reason, control) in [
        ("tabs-position-reason", "tabs-position-control-1"),
        ("tabs-hide-single-reason", "tabs-hide-single-toggle"),
        ("tabs-pane-history-reason", "tabs-pane-history-toggle"),
    ] {
        assert!(cx.debug_bounds(reason).is_some(), "{reason}");
        click(cx, control);
        assert!(reported(&reports).is_none(), "{control}");
    }
}

/// Each host's row shows the state the window prepared, and none of them
/// offers a switch: the setting is changed on the host itself.
#[gpui::test]
fn a_host_shows_its_read_state_and_reports_nothing(cx: &mut TestAppContext) {
    let hosts = vec![
        host("on", HostState::Ready { enabled: true }),
        host("off", HostState::Ready { enabled: false }),
        host("loading", HostState::Loading),
        host("failed", HostState::Failed("ssh refused")),
    ];
    let (reports, cx) = hosted(cx, values(), hosts);
    for index in 0..4 {
        let note = format!("tabs-pane-history-host-{index}-description");
        assert!(
            drawn(cx, note).is_some(),
            "host {index} says what its file holds or why it cannot"
        );
        // A switch would draw here; the setting belongs to the host.
        let toggle = format!("tabs-pane-history-host-{index}-toggle");
        assert!(drawn(cx, toggle).is_none(), "host {index} draws no switch");
    }
    // The two settled hosts show the value their own file holds, and
    // clicking it asks the window for nothing.
    for index in 0..2 {
        let value = format!("tabs-pane-history-host-{index}-value");
        let value = drawn(cx, value)
            .unwrap_or_else(|| panic!("host {index} shows its read value"))
            .center();
        cx.simulate_click(value, Default::default());
        assert!(reported(&reports).is_none(), "host {index} saved nothing");
    }
}

/// A page that is closing saves nothing from the controls it holds open.
#[gpui::test]
fn a_closing_page_s_open_gated_controls_report_nothing(cx: &mut TestAppContext) {
    let hosts = vec![host("on", HostState::Ready { enabled: true })];
    let (reports, cx) = hosted(
        cx,
        Values {
            open: false,
            ..values()
        },
        hosts,
    );
    click_named(cx, "tabs-layout-control-1".to_owned());
    assert!(reported(&reports).is_none());
    // A host's row reports nothing, whether the page is closing or not.
    let value = drawn(cx, "tabs-pane-history-host-0-value".to_owned())
        .unwrap_or_else(|| panic!("host row shows its read value"))
        .center();
    cx.simulate_click(value, Default::default());
    assert!(reported(&reports).is_none());
}

/// Every id the page names is a message in English, so none can go missing
/// from a language, and the tab layouts and positions are the settings crate's
/// own tables.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    let ids = MESSAGE_IDS
        .iter()
        .copied()
        .filter(|id| *id != HOST_FAILED)
        .chain(POSITIONS.iter().map(|(_, id)| *id))
        .chain(TabLayoutMode::ALL.iter().map(|mode| mode.message()));
    for id in ids {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
    // A failed host's row says what went wrong, in the window's words.
    assert_eq!(
        spaceport_i18n::takes(HOST_FAILED),
        Some(&["error"] as &[&str])
    );
}
