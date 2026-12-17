//! The Configuration page drawn on its own: every button reports the action it
//! asks the window for, a file the window has no path for offers no button,
//! and a gated row shows the window's reason.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// Every report the page made, in the order its buttons made them.
type Reports = Rc<RefCell<Vec<Report>>>;

/// The local settings file the page is handed.
const LOCAL: &str = "/home/someone/.config/spaceport/config.local.toml";
/// Herdr's shared settings file the page is handed.
const SHARED: &str = "/home/someone/.config/herdr/config.toml";

struct Harness {
    reports: Reports,
    values: Values<'static>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let reports = self.reports.clone();
        div()
            .size_full()
            .p(px(20.))
            .child(configuration(look, self.values, move |report, _, _| {
                reports.borrow_mut().push(report)
            }))
    }
}

/// The page with `values`, and every report its buttons make.
fn harness<'a>(
    cx: &'a mut TestAppContext,
    values: Values<'static>,
) -> (Reports, &'a mut VisualTestContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        values,
    });
    cx.simulate_resize(size(px(960.), px(600.)));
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

/// The last report, taken off the list.
fn reported(reports: &Reports) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// The page's values with both files named and nothing gated.
fn values() -> Values<'static> {
    Values {
        gate: None,
        local_file: Some(Path::new(LOCAL)),
        local_path: LOCAL,
        shared: Some(Path::new(SHARED)),
    }
}

/// Each button reports the file and the action it asks the window for, and the
/// reload row asks for a new read of both files.
#[gpui::test]
fn every_button_reports_the_action_it_asks_for(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    // The rows search scrolls to are the catalog's, drawn by the page.
    for id in ["config-local", "config-shared", "config-reload"] {
        assert!(cx.debug_bounds(id).is_some(), "{id}");
    }
    if OPENS_FILES {
        for (selector, file) in [
            ("config-local-reveal", LOCAL),
            ("config-shared-reveal", SHARED),
        ] {
            click(cx, selector);
            assert!(
                matches!(reported(&reports), Some(Report::Reveal(path)) if path == Path::new(file)),
                "{selector}"
            );
        }
        for (selector, file) in [("config-local-open", LOCAL), ("config-shared-open", SHARED)] {
            click(cx, selector);
            assert!(
                matches!(reported(&reports), Some(Report::Open(path)) if path == Path::new(file)),
                "{selector}"
            );
        }
    }
    click(cx, "config-reload-button");
    assert!(matches!(reported(&reports), Some(Report::Reload)));
}

/// A file whose path the window does not hold leaves its buttons dimmed, so
/// they ask for nothing.
#[gpui::test]
fn a_file_without_a_path_offers_no_button(cx: &mut TestAppContext) {
    let values = Values {
        local_file: None,
        ..values()
    };
    let (reports, cx) = harness(cx, values);
    if OPENS_FILES {
        click(cx, "config-local-reveal");
        assert!(reported(&reports).is_none());
        click(cx, "config-local-open");
        assert!(reported(&reports).is_none());
        // The file beside it keeps its own buttons.
        click(cx, "config-shared-open");
        assert!(matches!(
            reported(&reports),
            Some(Report::Open(path)) if path == Path::new(SHARED)
        ));
    }
    assert!(cx.debug_bounds("config-local").is_some());
}

/// A shared file this build cannot edit shows the window's reason in place of
/// the row's description.
#[gpui::test]
fn a_gated_row_shows_the_windows_reason(cx: &mut TestAppContext) {
    let values = Values {
        gate: Some("this build cannot write Herdr's file"),
        ..values()
    };
    let (_, cx) = harness(cx, values);
    assert!(cx.debug_bounds("config-shared-reason").is_some());
    assert!(cx.debug_bounds("config-shared-description").is_none());
    assert!(cx.debug_bounds("config-local-description").is_some());
}

/// Every id the page names is a message in English, so none can go missing
/// from a language.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    for id in MESSAGE_IDS {
        // The page's ids are all argument-free messages; a new argument would
        // need a matching call-site change, so pin the empty slice.
        assert_eq!(
            spaceport_i18n::takes(id),
            Some(none),
            "{id} is not an argument-free message"
        );
    }
}
