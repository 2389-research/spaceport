//! The Language page drawn on its own: the list leads with System, every
//! language with messages after it, and the page reports the list it opens, the
//! index a pick stands for, and a picker the window cannot use.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// What the page reported, as the window would hear it.
#[derive(Default)]
struct Reports {
    opened: RefCell<Option<(Vec<SharedString>, usize)>>,
    picked: RefCell<Vec<usize>>,
    dismissed: Cell<u32>,
}

struct Harness {
    reports: Rc<Reports>,
    configured: Language,
    enabled: bool,
    dropdown: Option<ui::Dropdown>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let opened = self.reports.clone();
        let picked = self.reports.clone();
        let dismissed = self.reports.clone();
        let view = cx.entity().downgrade();
        let dismisser = view.clone();
        div().size_full().p(px(20.)).child(language(
            look,
            &self.configured,
            self.enabled,
            self.dropdown.as_ref(),
            move |options, selected, window, cx| {
                *opened.opened.borrow_mut() = Some((options.clone(), selected));
                let _ = view.update(cx, |this, cx| {
                    this.dropdown = Some(ui::Dropdown::open(FIELD, options, selected, window, cx));
                    cx.notify();
                });
            },
            move |index, _, _| picked.picked.borrow_mut().push(index),
            move |_, cx| {
                dismissed.dismissed.set(dismissed.dismissed.get() + 1);
                let _ = dismisser.update(cx, |this, cx| {
                    this.dropdown = None;
                    cx.notify();
                });
            },
        ))
    }
}

/// The page with `configured` chosen, and what it reports.
fn harness(
    cx: &mut TestAppContext,
    configured: Language,
    enabled: bool,
) -> (Rc<Reports>, &mut VisualTestContext) {
    let reports = Rc::new(Reports::default());
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        configured,
        enabled,
        dropdown: None,
    });
    draw(cx);
    (reports, cx)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    draw(cx);
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The row search scrolls to and the button that opens it are the catalog's,
/// and the list a reader sees starts at the system and names each language.
#[gpui::test]
fn the_row_opens_a_list_led_by_the_system(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, Language::System, true);
    assert!(cx.debug_bounds(catalog::GENERAL_LANGUAGE.id).is_some());
    click(cx, FIELD.selector());
    let (options, selected) = reports.opened.borrow().clone().expect("no list reported");
    assert_eq!(options.len(), language_choices(&Language::System).len());
    assert!(options[0].starts_with("System ("), "{options:?}");
    assert!(
        options.iter().any(|option| option == "English"),
        "{options:?}"
    );
    assert_eq!(selected, 0, "System is the setting shown");
    // The list that was reported is the one drawn beneath the button.
    assert!(
        cx.debug_bounds("general-language-control-option-0")
            .is_some()
    );
}

/// A configured tag this build has no messages for is still listed last, and
/// the picker opens on it rather than on a choice it is not.
#[gpui::test]
fn a_tag_without_messages_stays_listed_where_it_stands(cx: &mut TestAppContext) {
    let klingon = Language::Locale("tlh".parse().unwrap());
    let (reports, cx) = harness(cx, klingon.clone(), true);
    click(cx, FIELD.selector());
    let (options, selected) = reports.opened.borrow().clone().expect("no list reported");
    let choices = language_choices(&klingon);
    assert_eq!(options.len(), choices.len());
    assert_eq!(choices.last(), Some(&klingon));
    assert_eq!(selected, choices.len() - 1);
    let shown = &options[selected];
    assert!(
        shown.contains("tlh") && shown.contains("shown in"),
        "{shown}"
    );
}

/// The index a pick reports is the index of the list the window was handed, so
/// the window reads the same language the reader clicked; a press outside the
/// list reports the dismissal instead.
#[gpui::test]
fn a_pick_reports_the_index_it_stands_for(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, Language::System, true);
    click(cx, FIELD.selector());
    click(cx, "general-language-control-option-1");
    assert_eq!(*reports.picked.borrow(), vec![1]);
    assert_eq!(reports.dismissed.get(), 0);

    cx.simulate_click(point(px(600.), px(500.)), Default::default());
    draw(cx);
    assert_eq!(reports.dismissed.get(), 1);
    assert!(
        cx.debug_bounds("general-language-control-option-1")
            .is_none()
    );
}

/// A window that is quitting or closing offers no list to open.
#[gpui::test]
fn a_picker_the_window_cannot_use_opens_nothing(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, Language::System, false);
    click(cx, FIELD.selector());
    assert!(reports.opened.borrow().is_none());
    assert!(
        cx.debug_bounds("general-language-control-option-0")
            .is_none()
    );
}

/// Every id the page names is a message in English, so none can go missing
/// from a language. The picker fills one into each, which is why neither takes
/// none.
#[test]
fn every_id_the_page_names_is_a_message() {
    for (id, args) in [
        (SYSTEM, &["language"][..]),
        (UNAVAILABLE, &["language", "tag"][..]),
    ] {
        assert_eq!(spaceport_i18n::takes(id), Some(args), "{id}");
    }
    // The catalogued row the page draws names its own title and description.
    for id in [
        catalog::GENERAL_LANGUAGE.title,
        catalog::GENERAL_LANGUAGE.description,
    ] {
        assert_eq!(
            spaceport_i18n::takes(id),
            Some(&[] as &[&str]),
            "{id} is not an argument-free message"
        );
    }
    let named: &[&str] = MESSAGE_IDS;
    assert_eq!(named, &[SYSTEM, UNAVAILABLE]);
}
