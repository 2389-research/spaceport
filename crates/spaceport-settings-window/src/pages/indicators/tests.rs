//! The Indicators page drawn on its own: every card reports the set it picks
//! and the rail reports its flip, the marks the window draws land under their
//! names in the order the page words them, and every id the page names is a
//! message.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// A page that records every report its controls make.
struct Harness {
    reports: Rc<RefCell<Vec<Report>>>,
    icons: StatusIcons,
    edge_rail: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let reports = self.reports.clone();
        div().size_full().child(indicators(
            look,
            Values {
                edge_rail: self.edge_rail,
                icons: self.icons,
            },
            marks,
            move |report, _, _| reports.borrow_mut().push(report.clone()),
        ))
    }
}

/// The five marks a card is handed, each naming its set and its place.
fn marks(set: StatusIcons) -> [AnyElement; 5] {
    std::array::from_fn(|index| {
        let selector: &'static str =
            Box::leak(format!("mark-{}-{index}", set.as_str()).into_boxed_str());
        div()
            .size(px(10.))
            .debug_selector(move || selector.into())
            .into_any_element()
    })
}

/// The page showing `icons` with the rail `edge_rail`, and every report it makes.
fn harness(
    cx: &mut TestAppContext,
    icons: StatusIcons,
    edge_rail: bool,
) -> (Rc<RefCell<Vec<Report>>>, &mut VisualTestContext) {
    let reports = Rc::new(RefCell::new(Vec::new()));
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        icons,
        edge_rail,
    });
    cx.simulate_resize(size(px(960.), px(720.)));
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
fn reported(reports: &Rc<RefCell<Vec<Report>>>) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// Every set is a card that reports the set it picks, the one in use reports
/// nothing, and the rows search scrolls to are the catalog's.
#[gpui::test]
fn a_card_reports_the_set_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, StatusIcons::Dots, false);
    for entry in [&catalog::INDICATORS_EDGE_RAIL, &catalog::INDICATORS_SETS] {
        assert!(cx.debug_bounds(entry.id).is_some(), "{}", entry.id);
    }
    for &set in StatusIcons::ALL {
        click_named(cx, format!("indicator-set-{}", set.as_str()));
        let made = reported(&reports);
        if set == StatusIcons::Dots {
            assert!(made.is_none(), "{set:?} saved the set already in use");
        } else {
            assert!(
                matches!(made, Some(Report::Set(picked)) if picked == set),
                "{set:?} reported {made:?}"
            );
        }
    }
}

/// The edge rail switch reports the flip it asks for.
#[gpui::test]
fn the_edge_rail_switch_reports_its_flip(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, StatusIcons::Dots, true);
    click(cx, "indicators-edge-rail-toggle");
    assert!(
        matches!(reported(&reports), Some(Report::EdgeRail(false))),
        "{:?}",
        reported(&reports)
    );
}

/// Each card draws the five marks it is handed, in the order it words them, so
/// a mark the sidebar moves is the one under that status's name.
#[gpui::test]
fn a_card_draws_the_marks_it_is_handed_in_order(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, StatusIcons::Dots, false);
    for &set in StatusIcons::ALL {
        let mut previous = None;
        for index in 0..PREVIEW.len() {
            let bounds = bounds_named(cx, format!("mark-{}-{index}", set.as_str()));
            if let Some(previous) = previous {
                assert!(
                    bounds.left() > previous,
                    "{set:?} mark {index} is out of order"
                );
            }
            previous = Some(bounds.left());
        }
    }
}

/// The three 2389 sets are cards of their own, each wearing its own name and
/// its own line, so a set cannot show another's words on the page.
#[test]
fn each_2389_card_names_its_own_set() {
    for (set, name) in [
        (StatusIcons::Warp, "2389 Warp"),
        (StatusIcons::Radar, "2389 Radar"),
        (StatusIcons::Saucer, "2389 Saucer"),
    ] {
        let (name_id, description_id) = set_messages(set);
        assert_eq!(spaceport_i18n::english(name_id, &[]), name);
        let line = spaceport_i18n::english(description_id, &[]);
        assert!(line.ends_with("when blocked."), "{name}: {line}");
    }
}

/// Every id the page names is a message in English, so none can go missing
/// from a language: each set's two, and each status a card previews.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    for &set in StatusIcons::ALL {
        let (name, description) = set_messages(set);
        assert_eq!(spaceport_i18n::takes(name), Some(none), "{name}");
        assert_eq!(
            spaceport_i18n::takes(description),
            Some(none),
            "{description}"
        );
    }
    for (_, id) in PREVIEW {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
}
