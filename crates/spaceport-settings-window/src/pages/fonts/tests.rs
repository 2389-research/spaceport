//! The Fonts page drawn on its own: every face's row draws the family and size
//! it is handed, each control reports the picker or size it asks for, and the
//! window's specimen follows the faces.
#![allow(clippy::unwrap_used)]
use super::*;
use core::prelude::v1::test;
use std::{cell::RefCell, rc::Rc};

/// Each face's family and the size the page is handed for it, in [`FACES`]
/// order.
const SHOWN: [(&str, f32); 4] = [
    ("Terminal family", 13.),
    ("Sidebar family", 12.),
    ("Tabs family", 11.),
    ("Interface family", 15.),
];

/// Every report the page made, in the order its controls made them.
type Reports = Rc<RefCell<Vec<Report>>>;

struct Harness {
    reports: Reports,
    editing: Option<NumberField>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let reports = self.reports.clone();
        let editing = self.editing;
        let faces = std::array::from_fn(|index| Face {
            family: SHOWN[index].0.to_owned(),
            size: SHOWN[index].1,
        });
        div().size_full().p(px(20.)).child(fonts(
            &theme,
            Values {
                active: FontFace::Terminal,
                faces,
            },
            div()
                .debug_selector(|| "specimen".into())
                .h(px(20.))
                .into_any_element(),
            move |field| {
                (editing == Some(field)).then(|| Editing {
                    input: div().child("8").into_any_element(),
                    invalid: false,
                })
            },
            move |report, _, _| reports.borrow_mut().push(report.clone()),
        ))
    }
}

/// The page with `editing` typed into, if any, and every report it makes.
fn harness(
    cx: &mut TestAppContext,
    editing: Option<NumberField>,
) -> (Reports, &mut VisualTestContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        editing,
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

/// A click on a selector built from a table, which gpui can only look up by a
/// `'static` name.
fn click_named(cx: &mut VisualTestContext, selector: String) {
    click(cx, Box::leak(selector.into_boxed_str()));
}

/// The last report, taken off the list.
fn reported(reports: &Reports) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// The bounds of a selector built from a table.
fn bounds_named(cx: &mut VisualTestContext, selector: String) -> Bounds<Pixels> {
    let selector = Box::leak(selector.into_boxed_str());
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
}

/// Each face's family button opens the picker for that face, the button under
/// the rows opens it for every face, and each row is the catalog's, so search
/// finds it.
#[gpui::test]
fn every_family_button_opens_the_picker_for_what_it_sets(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, None);
    for (face, _) in FACES {
        assert!(
            cx.debug_bounds(face_entry(face).id).is_some(),
            "{}",
            face.name()
        );
    }
    assert!(cx.debug_bounds("specimen").is_some());
    for (face, _) in FACES {
        click_named(cx, format!("fonts-{}-family", face.name()));
        assert!(
            matches!(reported(&reports), Some(Report::Family(Some(opened))) if opened == face),
            "{}",
            face.name()
        );
    }
    click(cx, "fonts-all");
    assert!(matches!(reported(&reports), Some(Report::Family(None))));
}

/// Each size field steps from the size it draws, and its value opens the text
/// field at that same size.
#[gpui::test]
fn a_size_field_steps_from_the_size_it_shows(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, None);
    for ((face, _), (_, size)) in FACES.into_iter().zip(SHOWN) {
        let field = NumberField::FontSize(face);
        click_named(cx, format!("{}-plus", field.selector()));
        assert!(
            matches!(
                reported(&reports),
                Some(Report::Size(stepped, NumberChange::Commit(value)))
                    if stepped == field && value == size + 1.
            ),
            "{}",
            face.name()
        );
        // The value is the first thing in the field's frame, ahead of its unit.
        let bounds = bounds_named(cx, format!("{}-field", field.selector()));
        cx.simulate_click(
            point(bounds.left() + px(10.), bounds.center().y),
            Default::default(),
        );
        draw(cx);
        assert!(
            matches!(
                reported(&reports),
                Some(Report::TypeSize(opened, value)) if opened == field && value == size
            ),
            "{}",
            face.name()
        );
    }
}

/// A field the window is typing into draws that text in its value's place, and
/// opening it again is the window's business, not the page's.
#[gpui::test]
fn a_typed_field_draws_the_text_it_is_typed_into(cx: &mut TestAppContext) {
    let typed = NumberField::FontSize(FontFace::Sidebar);
    let (reports, cx) = harness(cx, Some(typed));
    let bounds = bounds_named(cx, format!("{}-field", typed.selector()));
    cx.simulate_click(
        point(bounds.left() + px(10.), bounds.center().y),
        Default::default(),
    );
    draw(cx);
    assert!(
        reported(&reports).is_none(),
        "the typed text owns the click"
    );
    // The field still steps from the size it shows.
    click(cx, "fonts-sidebar-size-control-plus");
    assert!(matches!(
        reported(&reports),
        Some(Report::Size(stepped, NumberChange::Commit(13.))) if stepped == typed
    ));
}

/// The interface font a family of the platform's own is shown as names a
/// message; an installed family's name is data and shows as it is.
#[test]
fn only_the_platform_font_is_named_by_a_message() {
    assert_eq!(family_label(".SystemUIFont"), message(SYSTEM_FONT, &[]));
    assert_eq!(family_label("Berkeley Mono"), "Berkeley Mono");
}

/// Every id the page names is a message in English, so none can go missing
/// from a language: the page's own, and each face's catalogued title.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    for id in MESSAGE_IDS {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
    for (face, id) in FACES {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{}", face.name());
        assert_eq!(face_message(face), id);
    }
}
