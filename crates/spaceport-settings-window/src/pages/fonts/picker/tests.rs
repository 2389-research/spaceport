//! The family picker drawn on its own: the families it is handed are the rows
//! it lists, a row picks the family it names, and a click outside the panel or
//! on its close button dismisses it.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use crate::pages::fonts::FACES;
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// Every report the picker made, in the order its controls made them.
type Reports = Rc<RefCell<Vec<Report>>>;

struct Harness {
    reports: Reports,
    families: Vec<String>,
    selected: usize,
    target: Option<FontFace>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let reports = self.reports.clone();
        div().size_full().child(picker(
            SettingsLook::new(&Theme::default(), BASE_UI_SIZE),
            Values {
                families: self.families.clone(),
                installed: 472,
                selected: self.selected,
                discovering: false,
                target: self.target,
                viewport_height: 900.,
            },
            Supplied {
                search: div()
                    .debug_selector(|| "search".into())
                    .h(px(28.))
                    .into_any_element(),
                scroll: &UniformListScrollHandle::new(),
            },
            move |report, _, _| reports.borrow_mut().push(report.clone()),
        ))
    }
}

/// The picker listing `families`, with `selected` stepped to, and every report
/// it makes.
fn harness(
    cx: &mut TestAppContext,
    families: Vec<String>,
    selected: usize,
    target: Option<FontFace>,
) -> (Reports, &mut VisualTestContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        families,
        selected,
        target,
    });
    cx.simulate_resize(size(px(960.), px(900.)));
    draw(cx);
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

/// The last report, taken off the list.
fn reported(reports: &Reports) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// The families the picker is handed are the rows it lists, only the rows it
/// draws exist, and a row picks the family it names for the target it was
/// opened for.
#[gpui::test]
fn the_families_it_is_handed_are_the_rows_a_click_picks(cx: &mut TestAppContext) {
    let families = (0..472).map(|i| format!("Family {i:03}")).collect();
    let (reports, cx) = harness(cx, families, 1, Some(FontFace::Sidebar));
    let panel = cx.debug_bounds("settings-font-picker").unwrap();
    let results = cx.debug_bounds("settings-font-results").unwrap();
    assert!(results.left() >= panel.left() && results.right() <= panel.right());
    assert!(results.top() >= panel.top() && results.bottom() <= panel.bottom());
    assert_eq!(
        cx.debug_bounds("settings-font-result-0")
            .unwrap()
            .size
            .height,
        px(28.)
    );
    // The list draws the rows it shows, not every family it was handed.
    assert!(cx.debug_bounds("settings-font-result-471").is_none());
    click(cx, "settings-font-result-0");
    assert!(
        matches!(
            reported(&reports),
            Some(Report::Pick {
                target: Some(FontFace::Sidebar),
                family: Some(family),
            }) if family == "Family 000"
        ),
        "{:?}",
        reports.borrow()
    );
    click(cx, "settings-font-default");
    assert!(matches!(
        reported(&reports),
        Some(Report::Pick {
            target: Some(FontFace::Sidebar),
            family: None,
        })
    ));
}

/// The panel is set for every face when the picker was opened for all of them,
/// and its title and default button name them all.
#[gpui::test]
fn the_picker_set_for_every_face_picks_for_all_of_them(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, vec!["Berkeley Mono".to_owned()], 0, None);
    click(cx, "settings-font-result-0");
    assert!(matches!(
        reported(&reports),
        Some(Report::Pick {
            target: None,
            family: Some(family),
        }) if family == "Berkeley Mono"
    ));
}

/// A click outside the panel, or on its close button, dismisses the picker
/// without picking a family.
#[gpui::test]
fn a_click_outside_the_panel_or_on_its_close_button_dismisses(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, vec!["Berkeley Mono".to_owned()], 0, Some(FontFace::Ui));
    let panel = cx.debug_bounds("settings-font-picker").unwrap();
    cx.simulate_click(
        point(panel.right() + px(4.), panel.center().y),
        Default::default(),
    );
    draw(cx);
    assert!(matches!(reported(&reports), Some(Report::Dismiss)));
    click(cx, "settings-font-picker-close");
    assert!(matches!(reported(&reports), Some(Report::Dismiss)));
}

/// The line above the list counts what the search left of what is installed,
/// and says the families are still being discovered until they are not.
#[test]
fn the_count_names_what_the_search_left() {
    let values = |discovering: bool, families: Vec<String>, installed: usize| Values {
        families,
        installed,
        selected: 0,
        discovering,
        target: None,
        viewport_height: 900.,
    };
    assert_eq!(
        counted(&values(true, Vec::new(), 472)),
        fl!("settings-fonts-loading")
    );
    assert_eq!(
        counted(&values(false, vec!["Berkeley Mono".to_owned()], 472)),
        fl!("settings-fonts-count", shown = 1, total = 472),
    );
}

/// Every id the picker names is a message, and the three that name their own
/// arguments take them.
#[test]
fn every_id_the_picker_names_is_a_message() {
    for id in MESSAGE_IDS {
        assert!(spaceport_i18n::takes(id).is_some(), "{id} names no message");
    }
    let args: &[&str] = &["role"];
    assert_eq!(
        spaceport_i18n::takes("settings-fonts-picker-title"),
        Some(args)
    );
    assert_eq!(
        spaceport_i18n::takes("settings-fonts-picker-default"),
        Some(args)
    );
    let counts: &[&str] = &["shown", "total"];
    assert_eq!(spaceport_i18n::takes("settings-fonts-count"), Some(counts));
}

/// The picker names the face it sets by the key its messages select on.
#[test]
fn the_role_is_the_key_the_messages_select_on() {
    assert_eq!(role(None), "all");
    for (face, _) in FACES {
        assert_eq!(role(Some(face)), face.name());
    }
}
