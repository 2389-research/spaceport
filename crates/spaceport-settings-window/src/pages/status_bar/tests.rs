//! The Status bar page drawn on its own: every control reports the preference
//! it changes, and a button the bar hides offers no style to pick.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// A page that records every preference its controls report.
struct Harness {
    edits: Rc<RefCell<Vec<Preference>>>,
    items: StatusBar,
    network_quality: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let edits = self.edits.clone();
        div().size_full().child(status_bar(
            look,
            self.items,
            self.network_quality,
            move |edit, _, _| edits.borrow_mut().push(edit),
        ))
    }
}

/// The page with `items`, and the edits its controls report.
fn harness(
    cx: &mut TestAppContext,
    items: StatusBar,
    network_quality: bool,
) -> (Rc<RefCell<Vec<Preference>>>, &mut VisualTestContext) {
    let edits = Rc::new(RefCell::new(Vec::new()));
    let recorded = edits.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        edits: recorded,
        items,
        network_quality,
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (edits, cx)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    cx.run_until_parked();
}

#[gpui::test]
fn every_control_reports_the_preference_it_changes(cx: &mut TestAppContext) {
    let (edits, cx) = harness(cx, StatusBar::default(), true);
    // The rows search scrolls to are the catalog's, drawn by the page.
    for entry in [
        &catalog::STATUS_NETWORK_QUALITY,
        &catalog::STATUS_KEEP_AWAKE,
        &catalog::STATUS_THEME,
        &catalog::STATUS_SHORTCUTS,
        &catalog::STATUS_REPORT_ISSUE,
    ] {
        assert!(cx.debug_bounds(entry.id).is_some(), "{}", entry.id);
    }
    for (selector, expected) in [
        (
            "status-network-quality-toggle",
            Preference::ShowNetworkQuality(false),
        ),
        (
            "status-keep-awake-toggle",
            Preference::StatusBar(Edit::KeepAwake(false)),
        ),
        (
            "status-keep-awake-scope-1",
            Preference::StatusBar(Edit::KeepAwakeScope(AwakeScope::System)),
        ),
        (
            "status-theme-toggle",
            Preference::StatusBar(Edit::Theme(Button::Hidden)),
        ),
        (
            "status-theme-style-1",
            Preference::StatusBar(Edit::Theme(Button::Icon)),
        ),
        (
            "status-shortcuts-style-1",
            Preference::StatusBar(Edit::Shortcuts(Button::Icon)),
        ),
        (
            "status-report-issue-toggle",
            Preference::StatusBar(Edit::ReportIssue(Button::Hidden)),
        ),
    ] {
        click(cx, selector);
        assert_eq!(edits.borrow_mut().pop(), Some(expected), "{selector}");
    }
}

/// The styles of a hidden button are drawn disabled, so they save nothing;
/// its switch still brings the button back with its name.
#[gpui::test]
fn a_hidden_button_offers_no_style_to_pick(cx: &mut TestAppContext) {
    let hidden = StatusBar {
        theme: Button::Hidden,
        ..StatusBar::default()
    };
    let (edits, cx) = harness(cx, hidden, false);
    click(cx, "status-theme-style-1");
    assert_eq!(edits.borrow_mut().pop(), None);
    click(cx, "status-theme-toggle");
    assert_eq!(
        edits.borrow_mut().pop(),
        Some(Preference::StatusBar(Edit::Theme(Button::Label)))
    );
}

/// Every id the page names is a message in English, so none can go missing
/// from a language.
#[test]
fn every_id_the_page_names_is_a_message() {
    let ids = SCOPES
        .iter()
        .map(|(_, id)| *id)
        .chain(STYLES.iter().map(|(_, id)| *id))
        .chain([NOTE, SECTION]);
    for id in ids {
        // The page's ids are all argument-free messages; a new argument
        // would need a matching call-site change, so pin the empty slice.
        assert_eq!(
            spaceport_i18n::takes(id),
            Some(&[] as &[&str]),
            "{id} is not an argument-free message"
        );
    }
}
